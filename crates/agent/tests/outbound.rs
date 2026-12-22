//! Outbound mode against a fake control room: signed check-ins out, signed
//! commands in, and everything that must be refused.

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_agent::outbound::{Outbound, SeenError, SeenIds, backoff, jitter, keygen, load_host_key};
use karb_agent::{AgentState, Config, Ops, OutboundConfig};
use karb_fleet_proto::*;
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const NOW: i64 = 1_765_400_000;
const HOST: &str = "ger";
const CTL_JSON: &str = r#"[{"site":"alpha","domain":"alpha.example","unit":"active","version":"0.12.0","ready":true,"newest_backup":"karb-20261211T033000Z.db"}]"#;

fn key() -> SigningKey {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    SigningKey::from_pkcs8(pkcs8.as_ref()).unwrap()
}

struct CountingOps(Arc<AtomicUsize>);

#[async_trait::async_trait]
impl Ops for CountingOps {
    async fn status_json(&self) -> anyhow::Result<Vec<u8>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(CTL_JSON.as_bytes().to_vec())
    }
}

/// A fake control room: verifies every check-in, records it, and answers with
/// whatever commands the test queued.
struct Room {
    host_key: PublicKey,
    /// Raw check-in bodies that passed signature verification (parsed by `received()`).
    raw: Mutex<Vec<Vec<u8>>>,
    queue: Mutex<Vec<SignedCommand>>,
    rejected: AtomicUsize,
    fail_next: AtomicUsize,
}

impl Room {
    /// The check-ins received so far, parsed and shape-checked.
    fn received(&self) -> Vec<CheckIn> {
        self.raw
            .lock()
            .unwrap()
            .iter()
            .map(|b| {
                let ci: CheckIn = serde_json::from_slice(b).unwrap();
                ci.validate().unwrap();
                ci
            })
            .collect()
    }
}

async fn handle_checkin(State(r): State<Arc<Room>>, headers: HeaderMap, body: Bytes) -> Response {
    if r.fail_next.load(Ordering::SeqCst) > 0 {
        r.fail_next.fetch_sub(1, Ordering::SeqCst);
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    let ok = SignedHeaders::from_headers(&headers)
        .ok()
        .is_some_and(|h| verify_checkin(&[r.host_key], &body, &h).is_ok());
    if !ok {
        r.rejected.fetch_add(1, Ordering::SeqCst);
        return StatusCode::UNAUTHORIZED.into_response();
    }
    r.raw.lock().unwrap().push(body.to_vec());
    let commands = std::mem::take(&mut *r.queue.lock().unwrap());
    Json(CheckInReply {
        server_time: NOW,
        commands,
    })
    .into_response()
}

struct Rig {
    room: Arc<Room>,
    control: SigningKey,
    ops_calls: Arc<AtomicUsize>,
    dir: tempfile::TempDir,
    url: String,
    host_key_pkcs8: Vec<u8>,
}

async fn rig() -> Rig {
    let host = key();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    let host = SigningKey::from_pkcs8(pkcs8.as_ref()).unwrap_or(host);
    let room = Arc::new(Room {
        host_key: host.public_key(),
        raw: Mutex::new(vec![]),
        queue: Mutex::new(vec![]),
        rejected: AtomicUsize::new(0),
        fail_next: AtomicUsize::new(0),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}{}", listener.local_addr().unwrap(), CHECKIN_PATH);
    let app = Router::new()
        .route(CHECKIN_PATH, post(handle_checkin))
        .with_state(room.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    Rig {
        room,
        control: key(),
        ops_calls: Arc::new(AtomicUsize::new(0)),
        dir: tempfile::tempdir().unwrap(),
        url,
        host_key_pkcs8: pkcs8.as_ref().to_vec(),
    }
}

impl Rig {
    fn agent(&self, allowed: &str) -> Outbound {
        self.agent_with_clock(allowed, Arc::new(|| NOW))
    }

    fn agent_with_clock(&self, allowed: &str, clock: karb_agent::Clock) -> Outbound {
        let d = self.dir.path();
        for sub in ["spool", "state", "results"] {
            let p = d.join(sub);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let key = self.control.public_key().to_base64();
        let dd = d.display();
        let text = format!(
            "host_id = \"{HOST}\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{key}\"]\nallowed_verbs = [{allowed}]\nspool_dir = \"{dd}/spool\"\nstate_dir = \"{dd}/state\"\nresult_dir = \"{dd}/results\"\n"
        );
        let mut cfg = Config::parse(&text).unwrap();
        cfg.outbound = Some(OutboundConfig {
            checkin_url: self.url.clone(),
            host_key_path: d.join("host.key"),
            interval_secs: 45,
            seen_ids_path: d.join("seen"),
            allow_plain_http: true,
        });
        let o = cfg.outbound.clone().unwrap();
        let state =
            AgentState::new(cfg, Arc::new(CountingOps(self.ops_calls.clone())), clock).unwrap();
        let signing = SigningKey::from_pkcs8(&self.host_key_pkcs8).unwrap();
        Outbound::new(state, o, signing).unwrap()
    }

    fn command(&self, id: &str, verb: &str, body: &str) -> Command {
        Command {
            id: id.into(),
            host_id: HOST.into(),
            verb: verb.into(),
            body: body.into(),
            issued_at: NOW - 5,
            expires_at: NOW + 295,
        }
    }

    fn queue(&self, sc: SignedCommand) {
        self.room.queue.lock().unwrap().push(sc);
    }

    /// Job files waiting for the root runner (the spool also holds a vars file per job).
    fn spool_files(&self) -> usize {
        std::fs::read_dir(self.dir.path().join("spool")).map_or(0, |d| {
            d.filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().ends_with(".job"))
                .count()
        })
    }
}

fn id(n: u8) -> String {
    format!("{:032x}", u128::from(n))
}

#[tokio::test]
async fn a_checkin_carries_status_and_a_valid_read_command_runs() {
    let r = rig().await;
    let mut a = r.agent(r#""ping", "status", "capabilities""#);
    r.queue(r.control.sign_command(r.command(&id(1), "ping", "{}")));
    let n = a.checkin_once().await.unwrap();
    assert_eq!(n, 1);
    {
        let got = r.room.received();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].host_id, HOST);
        assert_eq!(got[0].status.sites.len(), 1);
        assert_eq!(got[0].status.sites[0].site, "alpha");
        assert!(got[0].results.is_empty());
    }
    assert_eq!(a.pending_results().len(), 1);
    assert_eq!(a.pending_results()[0].outcome, CommandOutcome::Done);
    // the next check-in delivers the result, once
    a.checkin_once().await.unwrap();
    {
        let got = r.room.received();
        assert_eq!(got[1].results.len(), 1);
        assert_eq!(got[1].results[0].id, id(1));
    }
    a.checkin_once().await.unwrap();
    assert!(r.room.received()[2].results.is_empty());
}

#[tokio::test]
async fn the_status_verb_runs_through_the_ops_path() {
    let r = rig().await;
    let mut a = r.agent(r#""ping", "status""#);
    r.queue(r.control.sign_command(r.command(&id(2), "status", "{}")));
    a.checkin_once().await.unwrap();
    // one call to build the check-in, one for the command
    assert_eq!(r.ops_calls.load(Ordering::SeqCst), 2);
    assert_eq!(a.pending_results()[0].outcome, CommandOutcome::Done);
}

#[tokio::test]
async fn everything_unsafe_is_refused_and_nothing_runs() {
    let r = rig().await;
    let mut a = r.agent(r#""ping", "status", "capabilities""#);
    let ok = r.command(&id(10), "status", "{}");
    // 1 expired
    let mut expired = r.command(&id(11), "status", "{}");
    expired.issued_at = NOW - 500;
    expired.expires_at = NOW - 200;
    // 2 another host
    let mut other = r.command(&id(12), "status", "{}");
    other.host_id = "arvan-box".into();
    // 3 tampered after signing
    let mut tampered = r.control.sign_command(r.command(&id(13), "status", "{}"));
    tampered.command.verb = "ping".into();
    // 4 signed by a key the agent does not trust
    let stranger = key().sign_command(r.command(&id(14), "status", "{}"));
    // 5 a lifecycle verb that is not on the allow-list
    let provision = r.command(&id(15), "provision", r#"{"x":1}"#);
    // 6 a verb that does not exist
    let nonsense = r.command(&id(16), "format-disk", "{}");
    for sc in [
        r.control.sign_command(expired),
        r.control.sign_command(other),
        tampered,
        stranger,
        r.control.sign_command(provision),
        r.control.sign_command(nonsense),
    ] {
        r.queue(sc);
    }
    a.checkin_once().await.unwrap();
    assert_eq!(a.pending_results().len(), 6);
    assert!(
        a.pending_results()
            .iter()
            .all(|x| x.outcome == CommandOutcome::Refused)
    );
    // nothing ran: only the check-in's own status call, and no job file
    assert_eq!(r.ops_calls.load(Ordering::SeqCst), 1);
    assert_eq!(r.spool_files(), 0);
    // a repeat of a command that did run is refused the second time
    r.queue(r.control.sign_command(ok.clone()));
    a.checkin_once().await.unwrap();
    let before = r.ops_calls.load(Ordering::SeqCst);
    r.queue(r.control.sign_command(ok));
    a.checkin_once().await.unwrap();
    let last = a.pending_results().last().unwrap();
    assert_eq!(last.outcome, CommandOutcome::Refused);
    assert_eq!(
        r.ops_calls.load(Ordering::SeqCst),
        before + 1,
        "only the check-in's own status call"
    );
}

#[tokio::test]
async fn a_restart_cannot_reopen_a_replay() {
    let r = rig().await;
    let cmd = r.control.sign_command(r.command(&id(20), "status", "{}"));
    let mut a = r.agent(r#""status""#);
    r.queue(cmd.clone());
    a.checkin_once().await.unwrap();
    assert_eq!(a.pending_results()[0].outcome, CommandOutcome::Done);
    drop(a);
    // a new agent process reading the same seen-ids file
    let mut b = r.agent(r#""status""#);
    let before = r.ops_calls.load(Ordering::SeqCst);
    r.queue(cmd);
    b.checkin_once().await.unwrap();
    assert_eq!(b.pending_results()[0].outcome, CommandOutcome::Refused);
    assert_eq!(r.ops_calls.load(Ordering::SeqCst), before + 1);
}

#[tokio::test]
async fn a_lifecycle_verb_writes_a_job_only_when_allowed_and_job_is_not_carried() {
    let r = rig().await;
    let mut a = r.agent(r#""ping", "provision", "job""#);
    let body = serde_json::to_string(&ProvisionRequest {
        job_id: id(30),
        site: "demo-one".into(),
        pack: "professional".into(),
        release: None,
        business_name: "Demo".into(),
        city: "Dubai".into(),
        details: Default::default(),
        look: None,
        sample_data: false,
        primary_color: None,
        accent_color: None,
    })
    .unwrap();
    r.queue(
        r.control
            .sign_command(r.command(&id(31), "provision", &body)),
    );
    a.checkin_once().await.unwrap();
    assert_eq!(a.pending_results()[0].outcome, CommandOutcome::Done);
    assert_eq!(r.spool_files(), 1);
    // `job` is not carried over this channel yet (its result can hold a one-time
    // setup token): refused even though the host lists it as allowed
    r.queue(r.control.sign_command(r.command(
        &id(32),
        "job",
        &format!(r#"{{"id":"{}"}}"#, id(30)),
    )));
    a.checkin_once().await.unwrap();
    let res = a.pending_results().last().unwrap();
    assert_eq!(res.outcome, CommandOutcome::Refused);
    assert!(res.job.is_none());
    // a job command with a bad id is refused, not run
    r.queue(
        r.control
            .sign_command(r.command(&id(33), "job", r#"{"id":"../x"}"#)),
    );
    a.checkin_once().await.unwrap();
    assert_eq!(
        a.pending_results().last().unwrap().outcome,
        CommandOutcome::Refused
    );
}

#[tokio::test]
async fn a_failed_checkin_keeps_the_results_for_the_next_one() {
    let r = rig().await;
    let mut a = r.agent(r#""ping""#);
    r.queue(r.control.sign_command(r.command(&id(40), "ping", "{}")));
    a.checkin_once().await.unwrap();
    assert_eq!(a.pending_results().len(), 1);
    r.room.fail_next.store(1, Ordering::SeqCst);
    assert!(a.checkin_once().await.is_err());
    assert_eq!(
        a.pending_results().len(),
        1,
        "results survive a failed check-in"
    );
    a.checkin_once().await.unwrap();
    let got = r.room.received();
    assert_eq!(got.last().unwrap().results[0].id, id(40));
}

#[tokio::test]
async fn the_control_room_can_refuse_an_unknown_host_and_the_agent_just_errors() {
    let r = rig().await;
    // an agent whose key is not the registered one
    let d = r.dir.path();
    let text = format!(
        "host_id = \"{HOST}\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\n",
        r.control.public_key().to_base64()
    );
    let mut cfg = Config::parse(&text).unwrap();
    cfg.outbound = Some(OutboundConfig {
        checkin_url: r.url.clone(),
        host_key_path: d.join("other.key"),
        interval_secs: 45,
        seen_ids_path: d.join("seen2"),
        allow_plain_http: true,
    });
    let o = cfg.outbound.clone().unwrap();
    let state = AgentState::new(
        cfg,
        Arc::new(CountingOps(r.ops_calls.clone())),
        Arc::new(|| NOW),
    )
    .unwrap();
    let mut a = Outbound::new(state, o, key()).unwrap();
    let err = a.checkin_once().await.unwrap_err().to_string();
    assert!(err.contains("401"), "{err}");
    assert_eq!(r.room.rejected.load(Ordering::SeqCst), 1);
}

#[test]
fn backoff_doubles_and_is_capped() {
    let b = Duration::from_secs(45);
    assert_eq!(backoff(b, 0), b);
    assert_eq!(backoff(b, 1), Duration::from_secs(90));
    assert_eq!(backoff(b, 2), Duration::from_secs(180));
    assert_eq!(backoff(b, 3), Duration::from_secs(300));
    assert_eq!(backoff(b, 40), Duration::from_secs(300));
    for _ in 0..200 {
        let j = jitter(b);
        assert!(j >= b.mul_f64(0.9) && j <= b.mul_f64(1.1), "{j:?}");
    }
}

#[test]
fn seen_ids_persist_expire_and_fail_closed_when_full() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("seen");
    let mut s = SeenIds::load(&p, NOW).unwrap();
    assert!(s.is_empty());
    assert!(s.insert_if_new(&id(1), NOW + 300, NOW).unwrap());
    assert!(!s.insert_if_new(&id(1), NOW + 300, NOW).unwrap());
    // a fresh load sees it; an old entry is dropped and the file compacted
    std::fs::write(
        &p,
        format!("{} {}\n{} {}\njunk\n", id(1), NOW + 300, id(2), NOW - 1000),
    )
    .unwrap();
    let mut s = SeenIds::load(&p, NOW).unwrap();
    assert_eq!(s.len(), 1);
    assert!(!s.insert_if_new(&id(1), NOW + 300, NOW).unwrap());
    assert!(
        s.insert_if_new(&id(2), NOW + 300, NOW).unwrap(),
        "an expired id is forgotten"
    );
    assert_eq!(std::fs::read_to_string(&p).unwrap().lines().count(), 2);
    // full
    let full: String = (0..4096u32)
        .map(|n| format!("{n:032x} {}\n", NOW + 300))
        .collect();
    std::fs::write(dir.path().join("full"), full).unwrap();
    let mut s = SeenIds::load(&dir.path().join("full"), NOW).unwrap();
    assert_eq!(s.len(), 4096);
    assert!(matches!(
        s.insert_if_new(&format!("{:032x}", 9999u32), NOW + 300, NOW),
        Err(SeenError::Full)
    ));
}

#[test]
fn host_key_is_private_and_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("host.key");
    let public = keygen(&p).unwrap();
    assert_eq!(
        std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(load_host_key(&p).unwrap().public_key(), public);
    assert!(keygen(&p).is_err(), "must not overwrite an existing key");
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        load_host_key(&p).is_err(),
        "a group- or world-readable key is refused"
    );
    assert!(load_host_key(&dir.path().join("missing")).is_err());
}

#[test]
fn config_rules_for_outbound() {
    let base = |extra: &str| {
        format!(
            "host_id = \"ger\"\ntrusted_keys = [\"{}\"]\n{extra}",
            key().public_key().to_base64()
        )
    };
    let ok = "[outbound]\ncheckin_url = \"https://control.example/v1/fleet/checkin\"\nhost_key_path = \"/k\"\n";
    // outbound alone is a complete config (no listen needed)
    assert!(Config::parse(&base(ok)).is_ok());
    // neither listen nor outbound
    assert!(Config::parse(&base("")).is_err());
    for bad in [
        "checkin_url = \"http://control.example/v1/fleet/checkin\"",
        "checkin_url = \"https://control.example/v1/status\"",
        "checkin_url = \"https://control.example/v1/fleet/checkin?x=1\"",
        "checkin_url = \"https://u:p@control.example/v1/fleet/checkin\"",
        "checkin_url = \"not a url\"",
    ] {
        let t = base(&format!("[outbound]\n{bad}\nhost_key_path = \"/k\"\n"));
        assert!(Config::parse(&t).is_err(), "{bad}");
    }
    for secs in [14, 601] {
        let t = base(&format!("{ok}interval_secs = {secs}\n"));
        assert!(Config::parse(&t).is_err(), "interval {secs}");
    }
    // host ids the control room would reject are refused up front
    let t = format!(
        "host_id = \"control-room\"\ntrusted_keys = [\"{}\"]\n{ok}",
        key().public_key().to_base64()
    );
    assert!(Config::parse(&t).is_err());
}

#[tokio::test]
async fn the_clock_is_read_for_each_command_not_once_per_checkin() {
    let r = rig().await;
    // every reading of the clock is 150 s later than the one before
    let ticks = Arc::new(AtomicUsize::new(0));
    let t = ticks.clone();
    let mut a = r.agent_with_clock(
        r#""status""#,
        Arc::new(move || NOW + 150 * t.fetch_add(1, Ordering::SeqCst) as i64),
    );
    // valid at the first reading (NOW), expired by the time it is handled
    r.queue(r.control.sign_command(r.command(&id(50), "status", "{}")));
    a.checkin_once().await.unwrap();
    assert_eq!(a.pending_results()[0].outcome, CommandOutcome::Refused);
    // only the check-in's own status call ran
    assert_eq!(r.ops_calls.load(Ordering::SeqCst), 1);
}
