//! The `ground` binary: one site per process, everything from `--config`.

use anyhow::{Context, bail};
use clap::{Parser, Subcommand};
use ground_core::{auth, config::Config, db, eventlog};
use std::io::BufRead;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "ground", version, about = "A Persian-first CMS in one binary")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the site: public pages, the dashboard at /admin and the API at /v1.
    Serve {
        #[arg(long)]
        config: PathBuf,
    },
    /// Create the database if needed and apply pending migrations.
    Migrate {
        #[arg(long)]
        config: PathBuf,
    },
    /// Inspect the event log.
    Audit {
        #[command(subcommand)]
        command: AuditCommand,
    },
    /// Probe the running server's /healthz on the configured port; exits 1 if unhealthy.
    /// Meant for container health checks (the image has no shell or curl).
    Health {
        #[arg(long)]
        config: PathBuf,
    },
    /// Manage users.
    User {
        #[command(subcommand)]
        command: UserCommand,
    },
}

#[derive(Subcommand)]
enum AuditCommand {
    /// Recompute the hash chain; exits 1 if it was tampered with.
    Verify {
        #[arg(long)]
        config: PathBuf,
    },
}

#[derive(Subcommand)]
enum UserCommand {
    /// Add a user. The password is read from stdin, never from arguments.
    Add {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        username: String,
        #[arg(long, default_value = "admin")]
        role: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    match Cli::parse().command {
        Command::Serve { config } => serve(Config::load(&config)?).await,
        Command::Migrate { config } => {
            let config = Config::load(&config)?;
            db::open(&config.data_dir).await?;
            eprintln!("migrations applied in {}", config.data_dir.display());
            Ok(())
        }
        Command::Audit {
            command: AuditCommand::Verify { config },
        } => {
            let config = Config::load(&config)?;
            let pool = db::open(&config.data_dir).await?;
            let v = eventlog::verify(&pool).await?;
            match v.first_bad_seq {
                None => {
                    let (seq, hash) = v.head.unwrap_or_else(|| (0, eventlog::GENESIS.to_owned()));
                    println!("ok: {} events, head seq {seq} hash {hash}", v.rows);
                    Ok(())
                }
                Some(seq) => {
                    println!("chain broken at seq {seq}");
                    std::process::exit(1);
                }
            }
        }
        Command::Health { config } => {
            let config = Config::load(&config)?;
            match ground_server::health::probe(config.bind, std::time::Duration::from_secs(3)) {
                Ok(()) => {
                    println!("ok");
                    Ok(())
                }
                Err(err) => {
                    println!("{err}");
                    std::process::exit(1);
                }
            }
        }
        Command::User {
            command:
                UserCommand::Add {
                    config,
                    username,
                    role,
                },
        } => {
            let config = Config::load(&config)?;
            let password = read_password()?;
            let pool = db::open(&config.data_dir).await?;
            let user = auth::create_user(&pool, &username, &password, &role).await?;
            eprintln!("created user {} ({})", user.username, user.sub);
            Ok(())
        }
    }
}

fn read_password() -> anyhow::Result<String> {
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .context("reading password from stdin")?;
    let password = line.trim_end_matches(['\r', '\n']).to_owned();
    if password.is_empty() {
        bail!("empty password on stdin");
    }
    Ok(password)
}

async fn serve(config: Config) -> anyhow::Result<()> {
    let bind = config.bind;
    if let Some(w) = ground_server::app::proxy_warning(&config) {
        tracing::warn!("{w}");
    }
    let (app, _state) = ground_server::app::build_app(config).await?;
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("binding {bind}"))?;
    tracing::info!("listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    tracing::info!("shutting down");
}
