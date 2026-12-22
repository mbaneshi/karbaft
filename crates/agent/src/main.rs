use clap::{Parser, Subcommand};
use karb_agent::{
    AgentState, CommandOps, Config, config, outbound, router, self_test, system_clock,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "karb-agent",
    version = env!("KARB_VERSION"),
    about = "Host agent for karb sites: answers signed status requests over the tunnel"
)]
struct Cli {
    /// Path of the agent config file (TOML).
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Check the config, keys, ops command and listen address; serve nothing.
    SelfTest,
    /// Make this host's key for outbound mode (refuses to overwrite) and print
    /// its public key once, for the control room's settings.
    OutboundKeygen,
    /// Outbound mode: check in with the control room and run the commands it signs.
    Outbound,
}

/// Small runtime: requests are rare (one poll a minute or so).
fn main() -> ExitCode {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(4)
        .enable_all()
        .build();
    match rt {
        Ok(rt) => rt.block_on(run_cli()),
        Err(e) => {
            eprintln!("karb-agent: cannot start the runtime: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run_cli() -> ExitCode {
    let cli = Cli::parse();
    let Some(config) = cli.config else {
        eprintln!("karb-agent: --config <path> is required");
        return ExitCode::from(2);
    };
    match cli.command {
        Some(Cmd::SelfTest) => match self_test(&config, &mut std::io::stdout()) {
            Ok(_) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(2),
        },
        Some(Cmd::OutboundKeygen) => match Config::load(&config).and_then(outbound_keygen) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("karb-agent: {e}");
                ExitCode::FAILURE
            }
        },
        Some(Cmd::Outbound) => {
            init_logging();
            match run_outbound(&config).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    tracing::error!(error = %e, "outbound agent failed");
                    ExitCode::FAILURE
                }
            }
        }
        None => {
            init_logging();
            match serve(&config).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    tracing::error!(error = %e, "agent failed");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn init_logging() {
    let base = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    let filter = EnvFilter::try_new(base)
        .unwrap_or_else(|_| EnvFilter::new("info"))
        .add_directive("hyper=warn".parse().expect("static directive"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
}

async fn serve(config_path: &Path) -> anyhow::Result<()> {
    let cfg = Config::load(config_path)?;
    let listen = cfg
        .listen
        .ok_or_else(|| anyhow::anyhow!("no `listen` address in the config; use `outbound`"))?;
    // Same refusal as self-test: never bind every interface.
    config::check_listen(&listen)?;
    let ops = Arc::new(CommandOps::new(cfg.ops_command.clone()));
    let state = AgentState::new(cfg, ops, system_clock())?;
    let listener = tokio::net::TcpListener::bind(listen).await?;
    tracing::info!(
        %listen,
        host_id = %state.config().host_id,
        verbs = ?state.config().allowed_verbs,
        "agent starting"
    );
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

fn outbound_keygen(cfg: Config) -> anyhow::Result<()> {
    let o = cfg
        .outbound
        .ok_or_else(|| anyhow::anyhow!("the config has no [outbound] section"))?;
    let public = outbound::keygen(&o.host_key_path)?;
    println!("host key written (private part stays on this host)");
    println!("public key : {}", public.to_base64());
    println!("key id     : {}", public.key_id());
    println!(
        "Register the public key for host `{}` in the control room.",
        cfg.host_id
    );
    Ok(())
}

async fn run_outbound(config_path: &Path) -> anyhow::Result<()> {
    let cfg = Config::load(config_path)?;
    let o = cfg
        .outbound
        .clone()
        .ok_or_else(|| anyhow::anyhow!("the config has no [outbound] section"))?;
    let key = outbound::load_host_key(&o.host_key_path)?;
    let ops = Arc::new(CommandOps::new(cfg.ops_command.clone()));
    let state = AgentState::new(cfg, ops, system_clock())?;
    tracing::info!(
        host_id = %state.config().host_id,
        verbs = ?state.config().allowed_verbs,
        interval_secs = o.interval_secs,
        "outbound agent starting"
    );
    let agent = outbound::Outbound::new(state, o, key)?;
    agent.run(shutdown()).await;
    Ok(())
}

async fn shutdown() {
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term => {}
    }
}
