use clap::{Parser, Subcommand};
use ground_core::capability::MessengerSender;
use ground_hub::check;
use ground_hub::poll::{PollCfg, run};
use ground_hub::site::HttpSite;
use ground_hub::store::Store;
use ground_provider_bale::Bale;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "ground-hub",
    version = env!("GROUND_VERSION"),
    about = "Bale hub for ground sites"
)]
struct Cli {
    /// Path of the hub config file (TOML, mode 0600).
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Validate the config and file modes; no network call.
    Check,
}

/// Thread budget: the unit caps the service at `TasksMax=64`. Turns are
/// sequential, so two workers are plenty; blocking work (DNS lookups, file
/// reads) gets at most 8 threads, and sqlx adds one per pooled SQLite
/// connection (4). Total stays near 16, far below the cap.
fn main() -> ExitCode {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(8)
        .enable_all()
        .build();
    match rt {
        Ok(rt) => rt.block_on(run_cli()),
        Err(e) => {
            eprintln!("ground-hub: cannot start the runtime: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run_cli() -> ExitCode {
    let cli = Cli::parse();
    let Some(config) = cli.config else {
        eprintln!("ground-hub: --config <path> is required");
        return ExitCode::from(2);
    };
    match cli.command {
        Some(Cmd::Check) => match check::run(&config) {
            Ok(_) => {
                println!("ok");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ground-hub check: {e}");
                ExitCode::from(2)
            }
        },
        None => {
            init_logging();
            match serve(&config).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    // Startup and store errors only; Bale error text never reaches this far.
                    tracing::error!(error = %e, "hub failed");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn init_logging() {
    // The Bale API URL contains the bot token: keep the default at info and
    // pin the HTTP stack to warn so no request URL can reach a debug log.
    let base = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    let filter = EnvFilter::try_new(base)
        .unwrap_or_else(|_| EnvFilter::new("info"))
        .add_directive("hyper=warn".parse().expect("static directive"))
        .add_directive("reqwest=warn".parse().expect("static directive"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn serve(config_path: &std::path::Path) -> anyhow::Result<()> {
    let cfg = check::run(config_path)?;
    let token = check::read_token(&cfg)?;
    let api_base = cfg
        .bale_api_base
        .clone()
        .unwrap_or_else(Bale::default_api_base);
    let bale = MessengerSender::new(vec![Arc::new(Bale::new(token, api_base)?)]);
    let store = Store::open(&cfg.db_path).await?;
    let site = Arc::new(HttpSite::new(&cfg.sites, Duration::from_secs(120)));
    let ids = cfg.sites.iter().map(|s| s.id.clone()).collect();
    // Whether an allowlist is set, never its contents.
    tracing::info!(
        sites = cfg.sites.len(),
        allowlist = !cfg.allowed_users.is_empty(),
        "hub starting"
    );
    let mut poll = PollCfg::new(ids);
    poll.allowed_users = cfg.allowed_users.clone();
    run(store, site, bale, poll).await
}
