//! `karb-agent`: the host agent. It runs unprivileged on a host of customer
//! sites, listens only on a tunnel address, answers signed requests from
//! the control room, and reaches root only through
//! `sudo -n /usr/local/sbin/karb-agent-ops status` (reads) and through job
//! files in the spool, which a root job runner takes (lifecycle verbs; it
//! gains no sudo right for them).

pub mod config;
pub mod outbound;
pub mod spool;
pub mod verbs;
pub mod verify;

pub use config::{Config, OutboundConfig};

use anyhow::Context;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{MethodFilter, on};
use karb_fleet_proto::PublicKey;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use verify::NonceCache;

/// The version this agent reports (set by build.rs).
pub const AGENT_VERSION: &str = env!("KARB_VERSION");

/// Unix seconds; injected so tests can pin time.
pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

pub fn system_clock() -> Clock {
    Arc::new(|| chrono::Utc::now().timestamp())
}

/// The agent's only privileged path.
#[async_trait::async_trait]
pub trait Ops: Send + Sync {
    /// The output of `karb-ctl status --json`, unparsed.
    async fn status_json(&self) -> anyhow::Result<Vec<u8>>;
}

/// Runs `ops_command` + `status` (by default `sudo -n
/// /usr/local/sbin/karb-agent-ops status`).
pub struct CommandOps {
    argv: Vec<String>,
    timeout: Duration,
}

impl CommandOps {
    pub const TIMEOUT: Duration = Duration::from_secs(20);

    pub fn new(argv: Vec<String>) -> CommandOps {
        CommandOps {
            argv,
            timeout: Self::TIMEOUT,
        }
    }
}

#[async_trait::async_trait]
impl Ops for CommandOps {
    async fn status_json(&self) -> anyhow::Result<Vec<u8>> {
        let (program, args) = self.argv.split_first().context("ops_command is empty")?;
        let mut cmd = tokio::process::Command::new(program);
        cmd.args(args)
            .arg("status")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            // The wrapper's stderr is dropped: no ops detail can reach a
            // response or a log line.
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let out = tokio::time::timeout(self.timeout, cmd.output())
            .await
            .map_err(|_| anyhow::anyhow!("ops command timed out"))?
            .context("cannot run the ops command")?;
        if !out.status.success() {
            anyhow::bail!("ops command exited with {}", out.status);
        }
        Ok(out.stdout)
    }
}

#[derive(Clone)]
pub struct AgentState {
    pub(crate) cfg: Arc<Config>,
    pub(crate) keys: Vec<PublicKey>,
    pub(crate) nonces: Arc<Mutex<NonceCache>>,
    pub(crate) ops: Arc<dyn Ops>,
    pub(crate) spool: Arc<spool::Spool>,
    pub(crate) clock: Clock,
}

impl AgentState {
    pub fn new(cfg: Config, ops: Arc<dyn Ops>, clock: Clock) -> anyhow::Result<AgentState> {
        let keys = cfg.public_keys()?;
        let spool = Arc::new(spool::Spool::new(
            &cfg.spool_dir,
            &cfg.state_dir,
            &cfg.result_dir,
        ));
        Ok(AgentState {
            cfg: Arc::new(cfg),
            keys,
            nonces: Arc::new(Mutex::new(NonceCache::default())),
            ops,
            spool,
            clock,
        })
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }
}

/// Routes exist only for allowed verbs; everything else (unknown verb,
/// disallowed verb, wrong method) is the same 404, and only after the
/// request has verified.
pub fn router(state: AgentState) -> Router {
    verb_routes(&state)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            verify::layer,
        ))
        .layer(DefaultBodyLimit::max(verify::BODY_LIMIT))
        .with_state(state)
}

/// The verb routes without the signature layer. Only the outbound executor
/// uses it, and only for a command whose signature, host id, expiry and id it
/// has just checked; it is not public so nothing can mount it unauthenticated.
pub(crate) fn inner_router(state: AgentState) -> Router {
    verb_routes(&state).with_state(state)
}

fn verb_routes(state: &AgentState) -> Router<AgentState> {
    let mut r = Router::new();
    for v in verbs::VERBS
        .iter()
        .filter(|v| state.cfg.allowed_verbs.iter().any(|a| a == v.name))
    {
        let filter =
            MethodFilter::try_from(v.method.clone()).expect("registry methods are standard");
        let route = match v.name {
            "ping" => on(filter, verbs::ping),
            "status" => on(filter, verbs::status),
            "capabilities" => on(filter, verbs::capabilities),
            "provision" => on(filter, verbs::provision),
            "suspend" => on(filter, verbs::suspend),
            "resume" => on(filter, verbs::resume),
            "relink" => on(filter, verbs::relink),
            "set-host" => on(filter, verbs::set_host),
            "job" => on(filter, verbs::job),
            _ => continue,
        };
        r = r.route(v.path, route);
    }
    r.fallback(verbs::not_found)
        .method_not_allowed_fallback(verbs::not_found)
}

/// `karb-agent --config <path> self-test`: one line per check, stopping at
/// the first failure. Returns the config when every check passes.
pub fn self_test(path: &Path, out: &mut dyn Write) -> anyhow::Result<Config> {
    fn step<T>(out: &mut dyn Write, name: &str, r: anyhow::Result<T>) -> anyhow::Result<T> {
        match &r {
            Ok(_) => writeln!(out, "ok    {name}")?,
            Err(e) => writeln!(out, "FAIL  {name}: {e}")?,
        }
        r
    }
    let cfg = step(out, "config parses", Config::load(path))?;
    step(out, "trusted keys decode", cfg.public_keys())?;
    step(
        out,
        "ops command exists",
        config::check_program(&cfg.ops_command[0]),
    )?;
    if let Some(listen) = &cfg.listen {
        step(
            out,
            "listen is a tunnel address",
            config::check_listen(listen),
        )?;
    }
    if let Some(o) = &cfg.outbound {
        step(
            out,
            "outbound host key is readable and private",
            outbound::load_host_key(&o.host_key_path).map(|_| ()),
        )?;
    }
    step(
        out,
        "ops command runs status",
        run_ops_status(&cfg.ops_command, CommandOps::TIMEOUT),
    )?;
    Ok(cfg)
}

/// Run `ops_command` + `status` (read-only) once, with the same timeout as
/// the `status` verb, and require the karb-ctl JSON array. Errors are one
/// short line each; the command's output and stderr are never echoed.
fn run_ops_status(argv: &[String], timeout: Duration) -> anyhow::Result<()> {
    use std::io::Read;
    let (program, args) = argv.split_first().context("ops_command is empty")?;
    let mut child = std::process::Command::new(program)
        .args(args)
        .arg("status")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow::anyhow!("cannot run the ops command"))?;
    let mut stdout = child.stdout.take().context("no stdout")?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let deadline = std::time::Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                anyhow::bail!("ops command timed out");
            }
            Err(_) => anyhow::bail!("cannot wait for the ops command"),
        }
    };
    let raw = reader.join().unwrap_or_default();
    if !status.success() {
        anyhow::bail!("ops command exited with {status}");
    }
    serde_json::from_slice::<Vec<verbs::CtlSite>>(&raw)
        .map(|_| ())
        .map_err(|_| anyhow::anyhow!("ops command output is not the expected JSON"))
}
