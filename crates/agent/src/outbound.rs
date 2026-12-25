//! Outbound mode: the host calls the control room.
//!
//! Every `interval_secs` the agent sends a signed check-in (its status, plus
//! the results of commands it ran since the last one) and reads the reply, which
//! may carry commands signed by the control room. A command runs only if
//! `karb_fleet_proto::verify_command` accepts it (its shape, the control room's
//! signature, this host's id, its expiry) and its id has not been seen before.
//! The id is written to disk *before* the command runs, so a crash or a restart
//! can never run it twice.
//!
//! A verified command goes through the same verb handlers an inbound request
//! reaches, and the same `allowed_verbs` list decides: this mode adds no verb
//! and no privilege. The host keeps serving its sites whatever happens here.

use crate::{AGENT_VERSION, AgentState, config::OutboundConfig, inner_router, verbs};
use anyhow::{Context, bail};
use axum::body::Body;
use axum::http::{Method, Request};
use karb_fleet_proto::{
    CLOCK_SKEW_SECS, CheckIn, CheckInReply, Command, CommandOutcome, CommandResult, JobState,
    MAX_CHECKIN_BODY, MAX_RESULTS, PROTOCOL, PublicKey, SigningKey, new_nonce, valid_command_id,
    verify_command,
};
use ring::signature::Ed25519KeyPair;
use std::collections::HashMap;
use std::future::Future;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tower::ServiceExt;

/// Largest reply the agent will read.
const REPLY_LIMIT: usize = 1024 * 1024;
/// Most command ids remembered at once. When full, new commands are refused
/// (fail closed) until old ones expire.
const SEEN_CAP: usize = 4096;
/// Longest wait after repeated failures.
pub const MAX_BACKOFF_SECS: u64 = 300;

// ---- the host's key ------------------------------------------------------

/// Reads this host's private key. The file must not be readable by group or others.
pub fn load_host_key(path: &Path) -> anyhow::Result<SigningKey> {
    let meta = std::fs::metadata(path).context("cannot read the host key file")?;
    if meta.mode() & 0o077 != 0 {
        bail!("the host key file must not be readable by group or others (use mode 0600)");
    }
    let bytes = std::fs::read(path).context("cannot read the host key file")?;
    SigningKey::from_pkcs8(&bytes)
        .map_err(|_| anyhow::anyhow!("the host key file is not a valid key"))
}

/// Makes a new host key at `path` (mode 0600) and returns its public half.
/// Refuses to overwrite: replacing a registered key needs the control room's say-so.
pub fn keygen(path: &Path) -> anyhow::Result<PublicKey> {
    let rng = ring::rand::SystemRandom::new();
    let doc =
        Ed25519KeyPair::generate_pkcs8(&rng).map_err(|_| anyhow::anyhow!("no random source"))?;
    let key = SigningKey::from_pkcs8(doc.as_ref())
        .map_err(|_| anyhow::anyhow!("key generation failed"))?;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .context("cannot create the host key file (does it already exist?)")?;
    f.write_all(doc.as_ref())?;
    f.sync_all()?;
    Ok(key.public_key())
}

// ---- command ids already seen --------------------------------------------

#[derive(Debug)]
pub enum SeenError {
    /// The remembered set is full: refuse rather than risk a repeat.
    Full,
    Io(std::io::Error),
}

/// Command ids already accepted, on disk (`<id> <expires_at>` per line).
pub struct SeenIds {
    path: PathBuf,
    ids: HashMap<String, i64>,
}

impl SeenIds {
    /// Loads the file (absent is fine), dropping entries that can no longer be replayed.
    pub fn load(path: &Path, now: i64) -> std::io::Result<SeenIds> {
        let mut ids = HashMap::new();
        let mut dropped = false;
        match std::fs::read_to_string(path) {
            Ok(text) => {
                for line in text.lines() {
                    let mut it = line.split_whitespace();
                    if let (Some(id), Some(exp)) = (it.next(), it.next()) {
                        match exp.parse::<i64>() {
                            Ok(e)
                                if valid_command_id(id)
                                    && e.saturating_add(CLOCK_SKEW_SECS) > now =>
                            {
                                ids.insert(id.to_string(), e);
                            }
                            _ => dropped = true,
                        }
                    } else if !line.trim().is_empty() {
                        dropped = true;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let this = SeenIds {
            path: path.to_path_buf(),
            ids,
        };
        if dropped {
            this.rewrite()?;
        }
        Ok(this)
    }

    fn rewrite(&self) -> std::io::Result<()> {
        let tmp = self.path.with_extension("tmp");
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        for (id, exp) in &self.ids {
            writeln!(f, "{id} {exp}")?;
        }
        f.sync_all()?;
        std::fs::rename(&tmp, &self.path)
    }

    /// `Ok(true)` when the id is new (and now remembered, on disk), `Ok(false)`
    /// when it was seen before.
    pub fn insert_if_new(
        &mut self,
        id: &str,
        expires_at: i64,
        now: i64,
    ) -> Result<bool, SeenError> {
        self.ids
            .retain(|_, e| e.saturating_add(CLOCK_SKEW_SECS) > now);
        if self.ids.contains_key(id) {
            return Ok(false);
        }
        if self.ids.len() >= SEEN_CAP {
            return Err(SeenError::Full);
        }
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(&self.path)
            .map_err(SeenError::Io)?;
        writeln!(f, "{id} {expires_at}").map_err(SeenError::Io)?;
        f.sync_all().map_err(SeenError::Io)?;
        self.ids.insert(id.to_string(), expires_at);
        Ok(true)
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

// ---- running a verified command ------------------------------------------

fn result(id: &str, outcome: CommandOutcome, job: Option<JobState>) -> CommandResult {
    CommandResult {
        id: id.to_string(),
        outcome,
        job,
    }
}

/// Runs a command that has already been verified, through the same handler an
/// inbound request would reach. Anything the allow-list or the verb table does
/// not permit is `Refused`.
pub async fn execute(state: &AgentState, c: &Command) -> CommandResult {
    let Some(verb) = verbs::find(&c.verb) else {
        return result(&c.id, CommandOutcome::Refused, None);
    };
    if !state.cfg.allowed_verbs.iter().any(|a| a == verb.name) {
        return result(&c.id, CommandOutcome::Refused, None);
    }
    let (uri, body) = match verb.name {
        // `job` can carry the owner's one-time setup token, and the `job` handler
        // deletes that token once it has answered. A result held for the next
        // check-in could be re-sent, or dropped by the control room, and the token
        // would be lost or exposed twice. Until the lifecycle slice designs how a
        // token travels over this channel, `job` is not carried here.
        "job" => return result(&c.id, CommandOutcome::Refused, None),
        _ if verb.method == Method::GET => (verb.path.to_string(), Body::empty()),
        _ => (verb.path.to_string(), Body::from(c.body.clone())),
    };
    let mut req = Request::builder().method(verb.method.clone()).uri(uri);
    if verb.method != Method::GET {
        req = req.header("content-type", "application/json");
    }
    let Ok(req) = req.body(body) else {
        return result(&c.id, CommandOutcome::Refused, None);
    };
    let Ok(resp) = inner_router(state.clone()).oneshot(req).await;
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), REPLY_LIMIT)
        .await
        .unwrap_or_default();
    if !status.is_success() {
        return result(&c.id, CommandOutcome::Failed, None);
    }
    let job = (verb.name == "job")
        .then(|| serde_json::from_slice::<JobState>(&bytes).ok())
        .flatten();
    result(&c.id, CommandOutcome::Done, job)
}

// ---- the check-in loop ---------------------------------------------------

pub struct Outbound {
    state: AgentState,
    cfg: OutboundConfig,
    key: SigningKey,
    client: reqwest::Client,
    control_keys: Vec<PublicKey>,
    seen: SeenIds,
    pending: Vec<CommandResult>,
}

/// The check-in as it is sent. A host with so many sites that their numbers no
/// longer fit leaves out usage, then care, so that the room still hears from
/// it. Care goes last: it is what says a person must act.
fn check_in_bytes(mut body: CheckIn) -> serde_json::Result<Vec<u8>> {
    let bytes = serde_json::to_vec(&body)?;
    if bytes.len() <= MAX_CHECKIN_BODY {
        return Ok(bytes);
    }
    for site in &mut body.status.sites {
        site.usage = None;
    }
    let bytes = serde_json::to_vec(&body)?;
    if bytes.len() <= MAX_CHECKIN_BODY {
        return Ok(bytes);
    }
    for site in &mut body.status.sites {
        site.care = None;
    }
    serde_json::to_vec(&body)
}

/// Wait after `failures` failed check-ins in a row: double each time, capped.
pub fn backoff(base: Duration, failures: u32) -> Duration {
    if failures == 0 {
        return base;
    }
    base.saturating_mul(1u32 << failures.min(6))
        .min(Duration::from_secs(MAX_BACKOFF_SECS))
        .max(base)
}

/// +/- 10 percent, so a fleet of hosts does not arrive in step.
pub fn jitter(d: Duration) -> Duration {
    let r = u64::from_str_radix(&new_nonce()[..4], 16).unwrap_or(0) as f64 / 65535.0;
    d.mul_f64(0.9 + 0.2 * r)
}

impl Outbound {
    pub fn new(
        state: AgentState,
        cfg: OutboundConfig,
        key: SigningKey,
    ) -> anyhow::Result<Outbound> {
        let now = (state.clock)();
        let seen =
            SeenIds::load(&cfg.seen_ids_path, now).context("cannot read the seen-ids file")?;
        let client = reqwest::Client::builder()
            .https_only(!cfg.allow_plain_http)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .user_agent(format!("karb-agent/{AGENT_VERSION}"))
            .build()
            .map_err(|e| anyhow::anyhow!("cannot build the HTTP client: {}", e.without_url()))?;
        let control_keys = state.keys.clone();
        Ok(Outbound {
            state,
            cfg,
            key,
            client,
            control_keys,
            seen,
            pending: Vec::new(),
        })
    }

    /// Results waiting for the next check-in (for tests and logs).
    pub fn pending_results(&self) -> &[CommandResult] {
        &self.pending
    }

    /// One check-in: send status and results, read the reply, run what verifies.
    /// Returns how many commands the reply carried.
    pub async fn checkin_once(&mut self) -> anyhow::Result<usize> {
        let now = (self.state.clock)();
        let status = verbs::build_status(&self.state)
            .await
            .context("status is unavailable (the ops path failed)")?;
        let body = CheckIn {
            protocol: PROTOCOL.to_string(),
            agent_version: AGENT_VERSION.to_string(),
            host_id: self.state.cfg.host_id.clone(),
            clock_unix: now,
            status,
            results: self.pending.clone(),
        };
        body.validate()
            .map_err(|_| anyhow::anyhow!("the check-in is malformed"))?;
        let bytes = check_in_bytes(body)?;
        if bytes.len() > MAX_CHECKIN_BODY {
            bail!("the check-in is larger than the limit");
        }
        let mut headers = reqwest::header::HeaderMap::new();
        self.key
            .sign_checkin(&bytes, now, &new_nonce())
            .apply(&mut headers);
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            reqwest::header::HeaderValue::from_static("application/json"),
        );
        let resp = self
            .client
            .post(&self.cfg.checkin_url)
            .headers(headers)
            .body(bytes)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("the check-in request failed: {}", e.without_url()))?;
        if !resp.status().is_success() {
            bail!("the control room answered {}", resp.status().as_u16());
        }
        if resp
            .content_length()
            .is_some_and(|l| l as usize > REPLY_LIMIT)
        {
            bail!("the reply is larger than the limit");
        }
        let raw = resp
            .bytes()
            .await
            .map_err(|e| anyhow::anyhow!("cannot read the reply: {}", e.without_url()))?;
        if raw.len() > REPLY_LIMIT {
            bail!("the reply is larger than the limit");
        }
        let reply: CheckInReply =
            serde_json::from_slice(&raw).map_err(|_| anyhow::anyhow!("the reply is not valid"))?;
        reply
            .validate()
            .map_err(|_| anyhow::anyhow!("the reply has too many commands"))?;
        // Delivered: those results will not be sent again.
        self.pending.clear();
        let skew = (reply.server_time - now).abs();
        if skew > CLOCK_SKEW_SECS {
            tracing::warn!(
                skew_secs = skew,
                "this host's clock differs from the control room's"
            );
        }
        let n = reply.commands.len();
        for sc in &reply.commands {
            let r = self.handle(sc).await;
            if let Some(r) = r {
                self.pending.push(r);
            }
        }
        if self.pending.len() > MAX_RESULTS {
            let extra = self.pending.len() - MAX_RESULTS;
            self.pending.drain(..extra);
        }
        Ok(n)
    }

    /// Verify, remember, run. `None` only when the command is too malformed to name.
    async fn handle(&mut self, sc: &karb_fleet_proto::SignedCommand) -> Option<CommandResult> {
        // Read the clock here, per command: earlier commands in the batch, the status
        // build and the round trip can all take tens of seconds.
        let now = (self.state.clock)();
        let id = sc.command.id.as_str();
        let named = valid_command_id(id);
        let refuse = |named: bool| named.then(|| result(id, CommandOutcome::Refused, None));
        let host = self.state.cfg.host_id.clone();
        let cmd = match verify_command(&self.control_keys, sc, &host, now) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(reason = %e, "command refused");
                return refuse(named);
            }
        };
        match self.seen.insert_if_new(&cmd.id, cmd.expires_at, now) {
            Ok(true) => {}
            Ok(false) => {
                tracing::warn!("command refused: its id was already seen");
                return refuse(named);
            }
            Err(e) => {
                tracing::warn!(error = ?e, "command refused: cannot record its id");
                return refuse(named);
            }
        }
        let r = execute(&self.state, cmd).await;
        tracing::info!(verb = %cmd.verb, outcome = ?r.outcome, "command handled");
        Some(r)
    }

    /// Check in forever (until `shutdown` completes), backing off on failure.
    pub async fn run(mut self, shutdown: impl Future<Output = ()>) {
        tokio::pin!(shutdown);
        let base = Duration::from_secs(self.cfg.interval_secs);
        let mut failures = 0u32;
        let mut delay = Duration::ZERO;
        loop {
            tokio::select! {
                () = &mut shutdown => return,
                () = tokio::time::sleep(delay) => {}
            }
            match self.checkin_once().await {
                Ok(n) => {
                    failures = 0;
                    if n > 0 {
                        tracing::info!(commands = n, "checked in");
                    }
                }
                Err(e) => {
                    failures = failures.saturating_add(1);
                    tracing::warn!(error = %e, failures, "check-in failed");
                }
            }
            delay = jitter(backoff(base, failures));
        }
    }
}

#[cfg(test)]
mod size_tests {
    use super::*;
    use karb_fleet_proto::{SiteCare, SiteStatus, SiteUsage, StatusReport};

    fn check_in(sites: usize) -> CheckIn {
        let site = SiteStatus {
            site: "a-site-name".into(),
            domain: "a-site-name.example.ir".into(),
            unit: "active".into(),
            version: Some("karb-v0.18.26".into()),
            ready: true,
            newest_backup_at: None,
            care: Some(SiteCare {
                backup_bytes: Some(u64::MAX),
                backup_timer: Some(true),
                checked_at: Some("2026-12-18T05:40:00Z".into()),
                ..Default::default()
            }),
            usage: Some(SiteUsage {
                memory_bytes: Some(u64::MAX),
                memory_peak_bytes: Some(u64::MAX),
                run: Some("0".repeat(32)),
                cpu_nsec: Some(u64::MAX),
                data_bytes: Some(u64::MAX),
                ..Default::default()
            }),
        };
        CheckIn {
            protocol: PROTOCOL.into(),
            agent_version: AGENT_VERSION.into(),
            host_id: "h".into(),
            clock_unix: 0,
            status: StatusReport {
                protocol: PROTOCOL.into(),
                agent_version: AGENT_VERSION.into(),
                host_id: "h".into(),
                generated_at: "t".into(),
                disk_free_bytes: None,
                disk_total_bytes: None,
                public_ipv4: None,
                sites: vec![site; sites],
                offsite: None,
            },
            results: Vec::new(),
        }
    }

    #[test]
    fn usage_is_dropped_only_when_the_check_in_would_not_fit() {
        let small = check_in_bytes(check_in(3)).unwrap();
        assert!(String::from_utf8(small).unwrap().contains("\"usage\""));
        let large = check_in_bytes(check_in(200)).unwrap();
        assert!(large.len() <= MAX_CHECKIN_BODY);
        assert!(!String::from_utf8(large).unwrap().contains("\"usage\""));
    }

    #[test]
    fn care_outlasts_usage_and_goes_only_when_it_must() {
        let first_without_usage = (1..400)
            .map(|n| String::from_utf8(check_in_bytes(check_in(n)).unwrap()).unwrap())
            .find(|body| !body.contains("\"usage\""))
            .expect("some host is too large for usage");
        assert!(first_without_usage.contains("\"care\""));
        let huge = check_in_bytes(check_in(300)).unwrap();
        assert!(huge.len() <= MAX_CHECKIN_BODY);
        assert!(!String::from_utf8(huge).unwrap().contains("\"care\""));
    }
}
