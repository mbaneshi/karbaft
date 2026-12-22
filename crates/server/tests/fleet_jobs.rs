//! The control room's job follower (#191, #201): after the founder's accept
//! it posts the job to the host, follows it, and texts the owner the
//! one-time setup link without ever storing it.

use async_trait::async_trait;
use karb_core::{
    auth::Actor,
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::{Config, ControlRoomConfig, FleetHost},
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_fleet_proto::{JobAccepted, JobState, ProvisionRequest, SiteJobRequest};
use karb_server::app::{AppState, build_state};
use karb_server::fleet::{Transport, TransportError, follow_jobs};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "Zq8tokenVALUEthatMUSTneverBEstored4321xyz";

fn host(id: &str) -> FleetHost {
    FleetHost {
        id: id.to_owned(),
        base_url: url::Url::parse(&format!("http://{id}.tunnel:7700/")).unwrap(),
        transport: "http".to_owned(),
    }
}

/// A host agent in memory: a post queues a job (once per id, like the
/// spool); `job` answers its state and hands out the token once.
#[derive(Default)]
struct FakeAgent {
    posts: Mutex<Vec<(String, Value)>>,
    jobs: Mutex<HashMap<String, JobState>>,
    tokens: Mutex<HashMap<String, String>>,
    refuse_posts: AtomicBool,
}

impl FakeAgent {
    fn set(&self, job_id: &str, steps: &[&str], failed: Option<&str>) {
        let mut jobs = self.jobs.lock().unwrap();
        let j = jobs.get_mut(job_id).expect("job was posted");
        j.steps = steps.iter().map(|s| (*s).to_owned()).collect();
        j.failed_step = failed.map(str::to_owned);
    }
    fn give_token(&self, job_id: &str) {
        self.tokens
            .lock()
            .unwrap()
            .insert(job_id.to_owned(), TOKEN.to_owned());
    }
    fn posts(&self) -> Vec<(String, Value)> {
        self.posts.lock().unwrap().clone()
    }
}

#[async_trait]
impl Transport for FakeAgent {
    async fn get(&self, _: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError> {
        let id = path
            .strip_prefix("/v1/job?id=")
            .ok_or(TransportError::Status(404))?;
        let mut state = self
            .jobs
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or(TransportError::Status(404))?;
        state.setup_token = self.tokens.lock().unwrap().remove(id);
        Ok(serde_json::to_vec(&state).unwrap())
    }

    async fn post(
        &self,
        _: &FleetHost,
        path: &str,
        body: &[u8],
    ) -> Result<Vec<u8>, TransportError> {
        if self.refuse_posts.load(Ordering::SeqCst) {
            return Err(TransportError::Status(422));
        }
        let body: Value = serde_json::from_slice(body).unwrap();
        let job_id = body["job_id"].as_str().unwrap().to_owned();
        self.posts.lock().unwrap().push((path.to_owned(), body));
        let verb = path.trim_start_matches("/v1/").to_owned();
        self.jobs
            .lock()
            .unwrap()
            .entry(job_id.clone())
            .or_insert(JobState {
                job_id: job_id.clone(),
                verb,
                steps: vec!["queued".into()],
                failed_step: None,
                setup_token: None,
            });
        Ok(serde_json::to_vec(&JobAccepted { job_id }).unwrap())
    }
}

#[derive(Default)]
struct Sms {
    sent: Mutex<Vec<(String, String)>>,
    down: AtomicBool,
}

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(CapabilityError::Unavailable("down".into()));
        }
        self.sent
            .lock()
            .unwrap()
            .push((to.to_owned(), text.to_owned()));
        Ok("m1".into())
    }
}

struct World {
    state: AppState,
    agent: FakeAgent,
    sms: Arc<Sms>,
    caps: Capabilities,
    hosts: Vec<FleetHost>,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

impl World {
    async fn follow(&self) {
        follow_jobs(&self.state, &self.agent, &self.hosts, &self.caps.sms()).await;
    }

    async fn run(&self, name: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.owner, name, input)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    }

    async fn row(&self, id: &str) -> Value {
        let def = self.state.modules.entity("fleet_site_request").unwrap();
        self.state.entities.get(&def, id).await.unwrap().unwrap()["data"].clone()
    }

    /// A request for `demo-one` from 0912 123 4567, accepted.
    async fn accepted(&self) -> (String, String) {
        let id = self
            .run(
                "fleet.site.request",
                json!({"site": "demo-one", "pack": "professional",
                       "business_name": "کلینیک لبخند", "city": "شیراز",
                       "phone": "+98 912 123 4567", "consent": true, "host_id": "h1"}),
            )
            .await["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let job = self.run("fleet.site.accept", json!({"id": id})).await["job_id"]
            .as_str()
            .unwrap()
            .to_owned();
        (id, job)
    }
}

fn owner() -> Actor {
    let mut a = Actor::system();
    a.kind = karb_core::auth::ActorKind::Human;
    a.sub = "owner".into();
    a.perms = vec!["*:*".into()];
    a
}

async fn world_with_zone(zone: Option<&str>) -> World {
    let dir = tempfile::tempdir().unwrap();
    let sms = Arc::new(Sms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let config = Config {
        control_room: Some(ControlRoomConfig {
            signing_key_file: dir.path().join("unused.key"),
            poll_secs: 300,
            stale_after_secs: 900,
            hosts: vec![host("h1")],
        }),
        ..Config::minimal(dir.path())
    };
    let state = build_state(config, modules, caps.clone()).await.unwrap();
    let owner = Ctx::system(owner());
    state
        .commands
        .run(
            &owner,
            "modules.set_enabled",
            json!({"module": "fleet", "enabled": true}),
        )
        .await
        .unwrap();
    if let Some(zone) = zone {
        state
            .commands
            .run(
                &owner,
                "settings.update",
                json!({"group": "control_room", "version": 0,
                       "value": {"provision_zone": zone}}),
            )
            .await
            .unwrap();
    }
    World {
        state,
        agent: FakeAgent::default(),
        sms,
        caps,
        hosts: vec![host("h1")],
        owner,
        _dir: dir,
    }
}

async fn world() -> World {
    world_with_zone(Some("demo.karbaft.ir")).await
}

/// Every text cell of every table, as one string per table.
async fn dump(state: &AppState) -> Vec<(String, String)> {
    let tables: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    let mut out = Vec::new();
    for t in tables {
        let cols: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT name FROM pragma_table_info('{t}')"
        )))
        .fetch_all(&state.pool)
        .await
        .unwrap();
        if cols.is_empty() {
            continue;
        }
        let concat = cols
            .iter()
            .map(|c| format!("COALESCE(CAST(\"{c}\" AS TEXT), '')"))
            .collect::<Vec<_>>()
            .join(" || '|' || ");
        let rows: Vec<String> =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {concat} FROM \"{t}\"")))
                .fetch_all(&state.pool)
                .await
                .unwrap_or_default();
        out.push((t, rows.join("\n")));
    }
    out
}

async fn assert_token_nowhere(state: &AppState) {
    let tables = dump(state).await;
    assert!(
        tables.len() > 10,
        "the scan saw the tables: {}",
        tables.len()
    );
    for (t, text) in tables {
        assert!(!text.contains(TOKEN), "the setup token is stored in {t}");
    }
}

#[tokio::test]
async fn accept_posts_provision_once() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    // A double tap on accept is the same job.
    let again = w.run("fleet.site.accept", json!({"id": id})).await;
    assert_eq!(again["job_id"], job.as_str());
    w.follow().await;
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.len(), 1, "{posts:?}");
    assert_eq!(posts[0].0, "/v1/provision");
    let sent: ProvisionRequest = serde_json::from_value(posts[0].1.clone()).unwrap();
    assert_eq!(
        sent,
        ProvisionRequest {
            job_id: job.clone(),
            site: "demo-one".into(),
            pack: "professional".into(),
            release: None,
            business_name: "کلینیک لبخند".into(),
            city: "شیراز".into(),
        }
    );
    assert!(
        !posts[0].1.to_string().contains("0912"),
        "the phone never goes to the host"
    );
    assert_eq!(w.row(&id).await["state"], "provisioning");
}

#[tokio::test]
async fn ready_sends_link_and_stores_no_token() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(
        &job,
        &[
            "queued",
            "allocated",
            "provisioned",
            "pack_applied",
            "owner_created",
            "ready",
        ],
        None,
    );
    w.agent.give_token(&job);
    w.follow().await;
    let sent = w.sms.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "09121234567");
    assert!(
        sent[0].1.contains(&format!(
            "https://demo-one.demo.karbaft.ir/admin/setup?token={TOKEN}"
        )),
        "{}",
        sent[0].1
    );
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["link_sent"], true);
    assert_token_nowhere(&w.state).await;
    // Done: the host is not asked again.
    w.follow().await;
    assert_eq!(w.sms.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn token_before_ready_is_sent_at_once() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(
        &job,
        &[
            "queued",
            "allocated",
            "provisioned",
            "pack_applied",
            "owner_created",
        ],
        None,
    );
    w.agent.give_token(&job);
    w.follow().await;
    assert_eq!(w.sms.sent.lock().unwrap().len(), 1);
    let row = w.row(&id).await;
    assert_eq!(row["state"], "provisioning");
    assert_eq!(row["link_sent"], true);
    w.agent.set(
        &job,
        &[
            "queued",
            "allocated",
            "provisioned",
            "pack_applied",
            "owner_created",
            "ready",
        ],
        None,
    );
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");
    assert_token_nowhere(&w.state).await;
}

#[tokio::test]
async fn sms_failure_sets_link_failed() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.sms.down.store(true, Ordering::SeqCst);
    w.agent.set(
        &job,
        &[
            "queued",
            "allocated",
            "provisioned",
            "pack_applied",
            "owner_created",
            "ready",
        ],
        None,
    );
    w.agent.give_token(&job);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "link_failed");
    assert_eq!(row["link_sent"], false);
    assert_token_nowhere(&w.state).await;
    let outbox: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM outbox")
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    assert_eq!(outbox, 0, "the link never waits in the outbox");
}

#[tokio::test]
async fn ready_without_a_token_is_link_failed() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent
        .set(&job, &["queued", "owner_created", "ready"], None);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "link_failed");
    assert!(w.sms.sent.lock().unwrap().is_empty());
}

#[tokio::test]
async fn failed_job_records_the_step() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent
        .set(&job, &["queued", "allocated"], Some("provisioned"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "failed");
    assert_eq!(row["failed_step"], "provisioned");
    // Not retried: no second post.
    w.follow().await;
    assert_eq!(w.agent.posts().len(), 1);
}

#[tokio::test]
async fn a_refused_post_fails_the_request() {
    let w = world().await;
    let (id, _) = w.accepted().await;
    w.agent.refuse_posts.store(true, Ordering::SeqCst);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "failed");
    assert_eq!(row["failed_step"], "refused");
}

#[tokio::test]
async fn nothing_is_posted_without_a_zone() {
    let w = world_with_zone(None).await;
    let (id, _) = w.accepted().await;
    w.follow().await;
    assert!(w.agent.posts().is_empty());
    assert_eq!(w.row(&id).await["state"], "accepted");
}

#[tokio::test]
async fn zone_must_be_a_domain() {
    let w = world_with_zone(None).await;
    for bad in ["evil.example/x", "no_dots", "a..b", "-x.ir", "x.ir?y"] {
        let e = w
            .state
            .commands
            .run(
                &w.owner,
                "settings.update",
                json!({"group": "control_room", "version": 0,
                       "value": {"provision_zone": bad}}),
            )
            .await;
        assert!(e.is_err(), "{bad} accepted");
    }
}

#[tokio::test]
async fn an_unknown_host_fails_the_request() {
    let w = world().await;
    let id = w
        .run(
            "fleet.site.request",
            json!({"site": "demo-two", "pack": "professional",
                   "business_name": "کلینیک", "city": "شیراز",
                   "phone": "09121234567", "consent": true, "host_id": "nowhere"}),
        )
        .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.run("fleet.site.accept", json!({"id": id})).await;
    w.follow().await;
    assert!(w.agent.posts().is_empty());
    let row = w.row(&id).await;
    assert_eq!(row["state"], "failed");
    assert_eq!(row["failed_step"], "host");
}

#[tokio::test]
async fn suspend_then_resume() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent
        .set(&job, &["queued", "owner_created", "ready"], None);
    w.agent.give_token(&job);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");

    let s = w.run("fleet.site.suspend", json!({"id": id})).await["job_id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.last().unwrap().0, "/v1/suspend");
    let body: SiteJobRequest = serde_json::from_value(posts.last().unwrap().1.clone()).unwrap();
    assert_eq!(
        body,
        SiteJobRequest {
            job_id: s.clone(),
            site: "demo-one".into()
        }
    );
    assert_eq!(w.row(&id).await["state"], "suspending");
    // The runner's own final steps (deploy/karb-job-runner): not `ready`.
    w.agent.set(&s, &["queued", "suspended"], None);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "suspended");

    let r = w.run("fleet.site.resume", json!({"id": id})).await["job_id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.follow().await;
    assert_eq!(w.agent.posts().last().unwrap().0, "/v1/resume");
    w.agent.set(&r, &["queued", "resumed"], None);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");
    assert_eq!(w.sms.sent.lock().unwrap().len(), 1, "one link, ever");
}

/// A built site whose first link SMS failed: `link_failed`, reason kept.
async fn link_failed(w: &World) -> String {
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.sms.down.store(true, Ordering::SeqCst);
    w.agent
        .set(&job, &["queued", "owner_created", "ready"], None);
    w.agent.give_token(&job);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "link_failed");
    assert_eq!(row["link_error"], "unavailable");
    w.sms.down.store(false, Ordering::SeqCst);
    id
}

async fn relink(w: &World, id: &str) -> String {
    w.run("fleet.site.relink", json!({"id": id})).await["job_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// #355: the person's retry reaches the owner and the request is ready.
#[tokio::test]
async fn relink_sends_a_new_link() {
    let w = world().await;
    let id = link_failed(&w).await;
    let job = relink(&w, &id).await;
    assert_eq!(w.row(&id).await["state"], "relinking");
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.last().unwrap().0, "/v1/relink");
    let body: SiteJobRequest = serde_json::from_value(posts.last().unwrap().1.clone()).unwrap();
    assert_eq!(body.site, "demo-one");
    assert_eq!(body.job_id, job);

    w.agent.set(&job, &["queued", "link_issued"], None);
    w.agent.give_token(&job);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["link_sent"], true);
    assert_eq!(row["link_error"], Value::Null);
    let sent = w.sms.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].1.contains(&format!("/admin/setup?token={TOKEN}")));
    assert_token_nowhere(&w.state).await;
}

#[tokio::test]
async fn relink_can_correct_the_number() {
    let w = world().await;
    let id = link_failed(&w).await;
    let job = w
        .run(
            "fleet.site.relink",
            json!({"id": id, "phone": "0935 111 2233"}),
        )
        .await["job_id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.follow().await;
    w.agent.set(&job, &["queued", "link_issued"], None);
    w.agent.give_token(&job);
    w.follow().await;
    let sent = w.sms.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, w.row(&id).await["phone"].as_str().unwrap());
    assert!(sent[0].0.ends_with("9351112233"), "{}", sent[0].0);
}

/// A resend is not a reset: the host says the owner is in, nothing is sent.
#[tokio::test]
async fn relink_for_an_owner_who_signed_in_is_ready() {
    let w = world().await;
    let id = link_failed(&w).await;
    let job = relink(&w, &id).await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("owner_active"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["failed_step"], Value::Null);
    assert!(w.sms.sent.lock().unwrap().is_empty());
}

/// Whatever goes wrong with a relink, the built site is never `failed`.
#[tokio::test]
async fn a_relink_that_fails_goes_back_to_link_failed_with_a_reason() {
    let w = world().await;
    let id = link_failed(&w).await;

    // The SMS fails again.
    let job = relink(&w, &id).await;
    w.follow().await;
    w.sms.down.store(true, Ordering::SeqCst);
    w.agent.set(&job, &["queued", "link_issued"], None);
    w.agent.give_token(&job);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(
        (row["state"].as_str(), row["link_error"].as_str()),
        (Some("link_failed"), Some("unavailable"))
    );
    w.sms.down.store(false, Ordering::SeqCst);

    // The host's runner refuses the job (its own daily limit, say).
    let job = relink(&w, &id).await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("preflight"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(
        (row["state"].as_str(), row["link_error"].as_str()),
        (Some("link_failed"), Some("refused"))
    );

    // The site's command fails.
    let job = relink(&w, &id).await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("link_issued"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(
        (row["state"].as_str(), row["link_error"].as_str()),
        (Some("link_failed"), Some("host"))
    );
    assert_eq!(row["failed_step"], Value::Null);
    assert!(w.sms.sent.lock().unwrap().is_empty());
    assert_token_nowhere(&w.state).await;
}

#[tokio::test]
async fn a_host_that_refuses_the_relink_post_is_link_failed() {
    let w = world().await;
    let id = link_failed(&w).await;
    relink(&w, &id).await;
    w.agent.refuse_posts.store(true, Ordering::SeqCst);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(
        (row["state"].as_str(), row["link_error"].as_str()),
        (Some("link_failed"), Some("refused"))
    );
}

#[tokio::test]
async fn the_first_link_failure_keeps_its_reason() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent
        .set(&job, &["queued", "owner_created", "ready"], None);
    w.follow().await;
    assert_eq!(w.row(&id).await["link_error"], "no_token");
}

#[tokio::test]
async fn follower_writes_are_audited_with_their_cause() {
    let w = world().await;
    let (id, _) = w.accepted().await;
    w.follow().await;
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE entity_id = ? ORDER BY seq")
            .bind(&id)
            .fetch_all(&w.state.pool)
            .await
            .unwrap();
    assert_eq!(causes.last().unwrap().as_deref(), Some("fleet:job"));
}
