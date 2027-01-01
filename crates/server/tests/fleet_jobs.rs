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
};
use karb_fleet_proto::{JobAccepted, JobState, ProvisionRequest, SiteJobRequest};
use karb_module_fleet::FleetStore;
use karb_server::app::{AppState, build_state};
use karb_server::fleet::ReportStore;
use karb_server::fleet::{Transport, TransportError, spawn_poller};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
    /// How many versions its `provision` verb is behind the newest (3).
    behind: std::sync::atomic::AtomicU32,
    /// Its capabilities cannot be read.
    silent: AtomicBool,
    /// Posts do not reach it.
    down: AtomicBool,
    /// It does not offer `set-host`.
    no_set_host: AtomicBool,
    /// What names resolve to; a name not here has no address.
    dns: Mutex<HashMap<String, Vec<IpAddr>>>,
    certificate: AtomicBool,
    /// DNS does not answer in time.
    dns_down: AtomicBool,
    certificate_asked: Mutex<Vec<(String, Ipv4Addr)>>,
}

impl FakeAgent {
    fn set(&self, job_id: &str, steps: &[&str], failed: Option<&str>) {
        let mut jobs = self.jobs.lock().unwrap();
        let j = jobs.get_mut(job_id).expect("job was posted");
        j.steps = steps.iter().map(|s| (*s).to_owned()).collect();
        j.failed_step = failed.map(str::to_owned);
        j.failed_reason = None;
    }
    /// What a newer agent adds to a failed job.
    fn say(&self, job_id: &str, reason: &str) {
        let mut jobs = self.jobs.lock().unwrap();
        jobs.get_mut(job_id).expect("job was posted").failed_reason = Some(reason.to_owned());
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
        if path == "/v1/capabilities" {
            if self.silent.load(Ordering::SeqCst) {
                return Err(TransportError::Status(502));
            }
            let version = 3 - self.behind.load(Ordering::SeqCst);
            let mut verbs =
                vec![json!({"name": "provision", "version": version, "class": "lifecycle"})];
            if !self.no_set_host.load(Ordering::SeqCst) {
                verbs.push(json!({"name": "set-host", "version": 1, "class": "lifecycle"}));
            }
            return Ok(
                json!({"protocol": "v1", "agent_version": "0.0.0", "host_id": "h1",
                             "verbs": verbs, "transports": ["http"]})
                .to_string()
                .into_bytes(),
            );
        }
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
        if self.down.load(Ordering::SeqCst) {
            return Err(TransportError::Status(503));
        }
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
                failed_reason: None,
                setup_token: None,
            });
        Ok(serde_json::to_vec(&JobAccepted { job_id }).unwrap())
    }

    async fn resolve(&self, name: &str) -> Option<Vec<IpAddr>> {
        if self.dns_down.load(Ordering::SeqCst) {
            return None;
        }
        let found = self.dns.lock().unwrap().get(name).cloned();
        Some(found.unwrap_or_default())
    }

    async fn https_answers(&self, name: &str, ip: Ipv4Addr) -> bool {
        self.certificate_asked
            .lock()
            .unwrap()
            .push((name.to_owned(), ip));
        self.certificate.load(Ordering::SeqCst)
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
    agent: Arc<FakeAgent>,
    sms: Arc<Sms>,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

impl World {
    async fn follow(&self) -> Value {
        let mut actor = Actor::job(&[]);
        actor.perms = vec!["fleet_site_request:write".into()];
        let ctx = Ctx::system(actor);
        let look = self.state.commands.run(&ctx, "fleet.follow", json!({}));
        look.await.unwrap()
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
    let agent = Arc::new(FakeAgent::default());
    modules.extend(karb_server::app::modules_with_transport(
        dir.path(),
        agent.clone(),
        vec![host("h1")],
    ));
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
        agent,
        sms,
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
async fn provision_carries_the_details_and_the_look_but_never_the_owners_mobile() {
    let w = world().await;
    let id = w
        .run(
            "fleet.site.request",
            json!({"site": "demo-one", "pack": "dental",
                   "business_name": "کلینیک نمونه", "city": "شیراز",
                   "public_phone": "021 0000 0000", "public_mobile": "0900 000 0000",
                   "address": "خیابان نمونه، پلاک ۱", "map_link": "https://example.com/map",
                   "instagram": "example_page", "hours": "شنبه تا چهارشنبه ۹ تا ۱۷",
                   "tagline": "", "look": "warm",
                   "phone": "+98 912 123 4567", "consent": true, "host_id": "h1"}),
        )
        .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.run("fleet.site.accept", json!({"id": id})).await;
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.len(), 1, "{posts:?}");
    let sent: ProvisionRequest = serde_json::from_value(posts[0].1.clone()).unwrap();
    assert_eq!(sent.look.as_deref(), Some("warm"));
    assert_eq!(
        sent.details.pairs().collect::<Vec<_>>(),
        [
            ("phone", "021 0000 0000"),
            ("mobile", "0900 000 0000"),
            ("address", "خیابان نمونه، پلاک ۱"),
            ("map_link", "https://example.com/map"),
            ("instagram", "example_page"),
            ("hours", "شنبه تا چهارشنبه ۹ تا ۱۷"),
        ],
        "the public numbers, under the pack's own keys; the blank tagline is not sent"
    );
    // The whole number: the job's random id is hex and can hold "912".
    let body = posts[0].1.to_string();
    for number in ["9121234567", "912 123 4567"] {
        assert!(
            !body.contains(number),
            "the owner's own mobile never goes to the host: {body}"
        );
    }
}

/// The limits a host checks are the pack's own: one list, kept in step.
#[test]
fn the_details_a_host_takes_are_the_packs_vars() {
    use karb_fleet_proto::{DETAIL_KEYS, MAX_FREE_TEXT, MAX_VARS_BYTES};
    use karb_server::pack::{MAX_VARS_FILE, VAR_KEYS};
    let mut expected = vec![("business_name", MAX_FREE_TEXT), ("city", MAX_FREE_TEXT)];
    expected.extend_from_slice(DETAIL_KEYS);
    // Only a details file carries it: a demo request has no practice behind it.
    expected.push(("council_number", 20));
    assert_eq!(VAR_KEYS, expected.as_slice());
    assert_eq!(MAX_VARS_FILE, MAX_VARS_BYTES as u64);

    // A file a host writes from details it accepted is a file the pack reads.
    let details = karb_fleet_proto::ClientDetails {
        phone: Some("۰۲۱ 0000 0000".into()),
        mobile: Some("+98 900 000 0000".into()),
        address: Some("خیابان نمونه، پلاک ۱".into()),
        map_link: Some("https://example.com/map?q=1".into()),
        instagram: Some("@example_page".into()),
        hours: Some("شنبه تا چهارشنبه ۹ تا ۱۷".into()),
        tagline: Some("لبخند شما، کار ما".into()),
    };
    assert_eq!(details.first_invalid(), None);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vars");
    std::fs::write(
        &path,
        karb_fleet_proto::vars_file("کلینیک نمونه", "شیراز", &details).unwrap(),
    )
    .unwrap();
    let vars = karb_server::pack::PackVars::from_file(&path).unwrap();
    assert_eq!(vars.phone.as_deref(), Some("021 0000 0000"));
    assert_eq!(
        vars.instagram.as_deref(),
        Some("https://instagram.com/example_page")
    );
    assert_eq!(vars.tagline.as_deref(), Some("لبخند شما، کار ما"));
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
            details: Default::default(),
            look: None,
            sample_data: false,
            primary_color: None,
            accent_color: None,
        }
    );
    // The job's random id may hold four digits by chance.
    let sent = posts[0].1.to_string().replace(job.as_str(), "");
    assert!(!sent.contains("0912"), "the phone never goes to the host");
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
    // The whole text, byte for byte (brand golden).
    assert_eq!(
        sent[0].1,
        format!(
            "کاربافت: سایت «کلینیک لبخند» ساخته شد. برای گذاشتن رمز ورود این پیوند را باز کنید (یک بار، تا ۷۲ ساعت):\nhttps://demo-one.demo.karbaft.ir/admin/setup?token={TOKEN}"
        )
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

/// A host from before the details would build the site with the pack's sample
/// phone number: the job is not sent to it.
#[tokio::test]
async fn details_are_never_posted_to_a_host_too_old_for_them() {
    let w = world().await;
    w.agent.behind.store(2, Ordering::SeqCst);
    w.agent.silent.store(true, Ordering::SeqCst);
    let id = w
        .run(
            "fleet.site.request",
            json!({"site": "demo-one", "pack": "dental",
                   "business_name": "کلینیک نمونه", "city": "شیراز",
                   "public_phone": "021 0000 0000",
                   "phone": "09120000000", "consent": true, "host_id": "h1"}),
        )
        .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.run("fleet.site.accept", json!({"id": id})).await;
    // Unreadable: it waits, as a failed post does.
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "accepted");
    w.agent.silent.store(false, Ordering::SeqCst);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "failed");
    assert_eq!(row["failed_step"], "host_old");
    assert!(w.agent.posts().is_empty());

    // A request with no details and no look goes to the same host.
    w.accepted().await;
    w.follow().await;
    assert_eq!(w.agent.posts().len(), 1);
}

/// A host that takes details but not yet sample data or colours would drop
/// them without a word.
#[tokio::test]
async fn sample_data_and_colours_wait_for_a_host_that_takes_them() {
    let w = world().await;
    w.agent.behind.store(1, Ordering::SeqCst);
    for (site, phone, extra) in [
        (
            "demo-one",
            "09120000001",
            json!({"purpose": "sample", "sample_data": true}),
        ),
        (
            "demo-two",
            "09120000002",
            json!({"primary_color": "#0E6E6E"}),
        ),
    ] {
        let mut input = json!({"site": site, "pack": "dental",
               "business_name": "کلینیک نمونه", "city": "شیراز",
               "phone": phone, "consent": true, "host_id": "h1"});
        for (k, v) in extra.as_object().unwrap() {
            input[k] = v.clone();
        }
        let id = w.run("fleet.site.request", input).await["id"]
            .as_str()
            .unwrap()
            .to_owned();
        w.run("fleet.site.accept", json!({"id": id})).await;
        w.follow().await;
        assert_eq!(w.row(&id).await["failed_step"], "host_old", "{site}");
    }
    assert!(w.agent.posts().is_empty());
}

/// A real client's site never asks the host for sample data; a sample that
/// asked for it does.
#[tokio::test]
async fn only_a_sample_asks_the_host_for_sample_data() {
    let w = world().await;
    for (site, phone, purpose, sample_data) in [
        ("real-one", "09120000001", "client", false),
        ("demo-one", "09120000002", "sample", true),
    ] {
        let input = json!({"site": site, "pack": "dental", "purpose": purpose,
            "sample_data": sample_data, "business_name": "کلینیک نمونه", "city": "شیراز",
            "phone": phone, "consent": true, "host_id": "h1"});
        let id = w.run("fleet.site.request", input).await["id"]
            .as_str()
            .unwrap()
            .to_owned();
        w.run("fleet.site.accept", json!({"id": id})).await;
    }
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.len(), 2, "{posts:?}");
    for (_, body) in &posts {
        let wanted = body["site"] == "demo-one";
        assert_eq!(body["sample_data"] == true, wanted, "{body}");
    }
}

/// A job the host had already taken is refused on the repeat: the step says
/// so, and the request is not offered for retry.
#[tokio::test]
async fn a_refusal_after_the_host_took_the_job_is_not_retryable() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.jobs.lock().unwrap().remove(&job);
    w.agent.refuse_posts.store(true, Ordering::SeqCst);
    w.follow().await;
    assert_eq!(w.row(&id).await["failed_step"], "refused_later");
}

/// A retry posts the same job number again.
#[tokio::test]
async fn a_retried_request_keeps_its_job_number() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.agent.refuse_posts.store(true, Ordering::SeqCst);
    w.follow().await;
    assert_eq!(w.row(&id).await["failed_step"], "refused");
    w.agent.refuse_posts.store(false, Ordering::SeqCst);
    let again = w.run("fleet.site.retry", json!({"id": id})).await;
    assert_eq!(again["job_id"], job.as_str());
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.len(), 1, "{posts:?}");
    assert_eq!(posts[0].1["job_id"], job.as_str());
    assert_eq!(w.row(&id).await["state"], "provisioning");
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

/// Two rounds meeting on one accepted request send one job: the same number,
/// which the host takes once.
#[tokio::test]
async fn two_rounds_at_once_make_one_job() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    let _ = tokio::join!(w.follow(), w.follow());
    let posts = w.agent.posts();
    assert!(!posts.is_empty());
    assert!(
        posts.iter().all(|(_, b)| b["job_id"] == job.as_str()),
        "{posts:?}"
    );
    assert_eq!(w.agent.jobs.lock().unwrap().len(), 1);
    assert_eq!(w.row(&id).await["state"], "provisioning");
}

/// The program stops right after the send, before the state is saved: the
/// next start sends the same job number again.
#[tokio::test]
async fn a_stop_right_after_the_send_repeats_the_same_job() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    // What was not saved: the request is still `accepted`.
    let def = w.state.modules.entity("fleet_site_request").unwrap();
    let row = w.state.entities.get(&def, &id).await.unwrap().unwrap();
    let mut data = row["data"].clone();
    data["state"] = json!("accepted");
    w.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await;
    w.follow().await;
    let posts = w.agent.posts();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[1].1["job_id"], job.as_str());
    assert_eq!(w.agent.jobs.lock().unwrap().len(), 1);
    assert_eq!(w.row(&id).await["state"], "provisioning");
}

/// The watch's job that waits, by key.
async fn waiting_job(w: &World) -> Vec<String> {
    let sql = "SELECT key FROM job_once WHERE command = 'fleet.follow' AND status = 'pending'";
    let keys = sqlx::query_scalar(sql).fetch_all(&w.state.pool);
    keys.await.unwrap()
}

/// Runs the waiting steps of the watch, their five seconds taken as past.
async fn step(w: &World) {
    sqlx::query("UPDATE job_once SET run_at = '2026-01-01T00:00:00.000Z' WHERE status = 'pending'")
        .execute(&w.state.pool)
        .await
        .unwrap();
    let lane = karb_core::jobs::Lane::Heavy;
    w.state.jobs.run_due_in(lane).await.unwrap();
}

/// An accepted request reaches the host at once, by the server's listener,
/// and its steps are stored by the watch.
#[tokio::test]
async fn an_accepted_request_is_sent_at_once_and_its_steps_arrive() {
    let w = world().await;
    let agent = w.agent.clone();
    let wake: Arc<tokio::sync::Notify> = Default::default();
    spawn_poller(&w.state, wake.clone());
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (id, job) = w.accepted().await;
    let until = async |state: &str| {
        for _ in 0..100 {
            if w.row(&id).await["state"] == state {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("never {state}: {}", w.row(&id).await["state"]);
    };
    until("provisioning").await;
    // The slow lane is told, so the watch's first look is not left waiting.
    let told = tokio::time::timeout(Duration::from_secs(5), wake.notified());
    told.await.expect("the slow lane is told");
    assert_eq!(agent.posts().len(), 1);
    assert_eq!(waiting_job(&w).await, [format!("follow:{id}:1")]);
    // Three steps in a row, each asking for the next under its own key.
    for (n, seen) in [(1, "allocated"), (2, "provisioned"), (3, "pack_applied")] {
        agent.jobs.lock().unwrap().get_mut(&job).unwrap().steps = vec![seen.into()];
        step(&w).await;
        assert_eq!(w.row(&id).await["job_step"], seen);
        assert_eq!(waiting_job(&w).await, [format!("follow:{id}:{}", n + 1)]);
    }
    assert_eq!(agent.posts().len(), 1);
    // Finished: no new job.
    agent.jobs.lock().unwrap().get_mut(&job).unwrap().steps = vec!["ready".into()];
    step(&w).await;
    assert!(waiting_job(&w).await.is_empty());
}

/// Job rows and log rows, all of them.
async fn written(w: &World) -> (i64, i64) {
    let sql = "SELECT (SELECT COUNT(*) FROM job_once), (SELECT COUNT(*) FROM event_log)";
    let both = sqlx::query_as(sql).fetch_one(&w.state.pool);
    both.await.unwrap()
}

/// A job held back by the control room itself is not watched: nothing is
/// written while it waits, and the round finishes it once the zone is there.
#[tokio::test]
async fn a_held_request_is_not_watched_and_the_round_finishes_it() {
    let w = world_with_zone(None).await;
    let (id, job) = w.accepted().await;
    step(&w).await;
    assert!(waiting_job(&w).await.is_empty());
    let before = written(&w).await;
    step(&w).await;
    w.follow().await;
    assert_eq!(written(&w).await, before);
    w.run(
        "settings.update",
        json!({"group": "control_room", "version": 0,
               "value": {"provision_zone": "example.ir"}}),
    )
    .await;
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "provisioning");
    w.agent.set(&job, &["ready"], None);
    w.agent.give_token(&job);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");
}

/// A suspend the host never ends: the watch stops at its cap, and the round
/// finishes the request when the host does.
#[tokio::test]
async fn a_watch_ends_at_its_cap() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(&job, &["ready"], None);
    w.agent.give_token(&job);
    step(&w).await;
    assert_eq!(w.row(&id).await["state"], "ready");
    let job = w.run("fleet.site.suspend", json!({"id": id})).await["job_id"]
        .as_str()
        .unwrap()
        .to_owned();
    w.follow().await;
    for n in 1..240 {
        step(&w).await;
        assert_eq!(waiting_job(&w).await, [format!("follow:{id}:{}", n + 1)]);
    }
    step(&w).await;
    assert!(waiting_job(&w).await.is_empty());
    let before = written(&w).await;
    step(&w).await;
    w.follow().await;
    assert_eq!(written(&w).await, before);
    w.agent.set(&job, &["suspended"], None);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "suspended");
}

/// A host whose capabilities cannot be read gets one look of the watch, as a
/// silent one does: the round every `poll_secs` asks it again.
#[tokio::test]
async fn a_mute_host_is_not_watched() {
    let w = world().await;
    w.agent.silent.store(true, Ordering::SeqCst);
    let input = json!({"site": "demo-one", "pack": "dental",
        "business_name": "کلینیک نمونه", "city": "شیراز", "phone": "09120000000",
        "purpose": "sample", "sample_data": true, "consent": true, "host_id": "h1"});
    let id = w.run("fleet.site.request", input).await["id"].clone();
    let id = id.as_str().unwrap();
    w.run("fleet.site.accept", json!({"id": id})).await;
    assert_eq!(waiting_job(&w).await, [format!("follow:{id}:1")]);
    let mut looks = 0;
    while !waiting_job(&w).await.is_empty() && looks < 5 {
        step(&w).await;
        looks += 1;
    }
    assert_eq!(looks, 1);
    assert!(w.agent.posts().is_empty());
}

/// F's law (`core/tests/timed_jobs.rs`): the first request of the round holds
/// what the record no longer takes, so its new state can't be saved; the next
/// one is followed all the same. Not counted, and the job doesn't fail when
/// none was saved.
#[tokio::test]
async fn one_request_that_cannot_be_saved_holds_no_other_back() {
    let w = world().await;
    let (odd, _) = w.accepted().await;
    let input = json!({"site": "demo-two", "pack": "professional",
        "business_name": "کلینیک نمونه", "city": "شیراز", "phone": "09120000002",
        "consent": true, "host_id": "h1"});
    let sound = w.run("fleet.site.request", input).await["id"].clone();
    let sound = sound.as_str().unwrap();
    w.run("fleet.site.accept", json!({"id": sound})).await;
    sqlx::query(
        "UPDATE fleet_fleet_site_request SET data = json_set(data, '$.city', ?) WHERE id = ?",
    )
    .bind("x".repeat(101))
    .bind(&odd)
    .execute(&w.state.pool)
    .await
    .unwrap();
    w.follow().await;
    assert_eq!(w.row(&odd).await["state"], "accepted");
    assert_eq!(w.row(sound).await["state"], "provisioning");
}

/// Two that wake the watch at one moment make one chain.
#[tokio::test]
async fn two_wakers_at_one_moment_make_one_watch() {
    let w = world().await;
    let (id, _) = w.accepted().await;
    let (one, two) = tokio::join!(
        w.run("fleet.site.accept", json!({"id": id})),
        w.run("fleet.site.accept", json!({"id": id}))
    );
    assert_eq!(one["job_id"], two["job_id"]);
    assert_eq!(waiting_job(&w).await, [format!("follow:{id}:1")]);
}

/// Puts the request's `since` back, as if it had waited that long.
async fn waited(w: &World, id: &str, minutes: i64) {
    let def = w.state.modules.entity("fleet_site_request").unwrap();
    let row = w.state.entities.get(&def, id).await.unwrap().unwrap();
    let mut data = row["data"].clone();
    data["since"] = json!((w.state.clock.now() - chrono::Duration::minutes(minutes)).to_rfc3339());
    w.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await;
}

const ALL_STEPS: &[&str] = &[
    "queued",
    "allocated",
    "provisioned",
    "pack_applied",
    "owner_created",
    "ready",
];

/// A second request for `site` is refused while this one holds the name.
async fn assert_name_held(w: &World, id: &str) {
    let def = w.state.modules.entity("fleet_site_request").unwrap();
    let row = w.state.entities.get(&def, id).await.unwrap().unwrap();
    let data = json!({"site": row["data"]["site"], "pack": "professional",
                      "business_name": "نمونه", "city": "شیراز",
                      "phone": "09129999999", "consent": true, "host_id": "h1"});
    let again = w
        .state
        .commands
        .run(&w.owner, "fleet.site.request", data)
        .await;
    assert!(again.is_err(), "the name was given away");
}

#[tokio::test]
async fn a_job_the_host_has_not_begun_is_waited_for_and_keeps_its_name() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    waited(&w, &id, 4).await;
    w.follow().await;
    assert!(w.row(&id).await["waiting"].is_null());
    waited(&w, &id, 6).await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "provisioning", "silence is not failure");
    assert_eq!(row["waiting"], "no_answer");
    assert_name_held(&w, &id).await;

    // The host comes back after all: the site is built and the link goes out.
    w.agent.set(&job, ALL_STEPS, None);
    w.agent.give_token(&job);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["link_sent"], true);
    assert!(row["waiting"].is_null());
    assert_eq!(w.agent.jobs.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_long_build_is_waited_for_until_the_host_ends_it() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent
        .set(&job, &["queued", "allocated", "provisioned"], None);
    waited(&w, &id, 6).await;
    w.follow().await;
    assert!(
        w.row(&id).await["waiting"].is_null(),
        "building may take longer"
    );
    waited(&w, &id, 21).await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "provisioning");
    assert_eq!(row["waiting"], "too_long");
    w.agent.set(
        &job,
        &["queued", "allocated", "provisioned"],
        Some("pack_applied"),
    );
    w.agent
        .say(&job, &format!("Error: \u{1}vars line 2{}", "y".repeat(400)));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["failed_step"], "pack_applied");
    let reason = row["failed_reason"].as_str().unwrap();
    assert!(reason.starts_with("Error: vars line 2"), "{reason}");
    assert_eq!(reason.len(), 300);
    assert!(row["waiting"].is_null());
    // A half-built site is there: the name stays this request's, through a
    // refused try too, and only its own retry can reach it.
    assert_name_held(&w, &id).await;
    let again = w.run("fleet.site.retry", json!({"id": id})).await;
    let job = again["job_id"].as_str().unwrap().to_owned();
    w.follow().await;
    // Sent again: the last failure's words are gone.
    assert!(w.row(&id).await["failed_reason"].is_null());
    w.agent.set(&job, &["queued"], Some("preflight"));
    w.follow().await;
    assert_eq!(w.row(&id).await["failed_step"], "preflight");
    // An agent from before the reason says none.
    assert!(w.row(&id).await["failed_reason"].is_null());
    assert_name_held(&w, &id).await;
}

#[tokio::test]
async fn after_an_hour_of_silence_a_person_may_stop_waiting() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    waited(&w, &id, 59).await;
    w.follow().await;
    let input = json!({"id": id});
    let early = w
        .state
        .commands
        .run(&w.owner, "fleet.site.stop_waiting", input)
        .await;
    assert!(early.is_err(), "not before the hour");
    waited(&w, &id, 61).await;
    w.run("fleet.site.stop_waiting", json!({"id": id})).await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "failed");
    assert_eq!(row["failed_step"], "stopped_waiting");
    assert_name_held(&w, &id).await;

    // The host built it meanwhile. Sending again asks about the same job.
    w.agent.set(&job, ALL_STEPS, None);
    w.agent.give_token(&job);
    let again = w.run("fleet.site.retry", json!({"id": id})).await;
    assert_eq!(again["job_id"], job.as_str());
    w.follow().await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["link_sent"], true);
    assert_eq!(w.agent.jobs.lock().unwrap().len(), 1);
}

/// A host taken out of the config part way through still has the name.
#[tokio::test]
async fn a_host_no_longer_listed_mid_build_keeps_the_name() {
    let w = world().await;
    let (id, _) = w.accepted().await;
    w.follow().await;
    let def = w.state.modules.entity("fleet_site_request").unwrap();
    let row = w.state.entities.get(&def, &id).await.unwrap().unwrap();
    let mut data = row["data"].clone();
    data["host_id"] = json!("gone");
    w.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await;
    w.follow().await;
    assert_eq!(w.row(&id).await["failed_step"], "host_later");
    assert_name_held(&w, &id).await;

    // The host is listed again: sending again asks about the same job.
    let job = w.row(&id).await["job_id"].clone();
    let row = w.state.entities.get(&def, &id).await.unwrap().unwrap();
    let mut data = row["data"].clone();
    data["host_id"] = json!("h1");
    w.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await;
    let again = w.run("fleet.site.retry", json!({"id": id})).await;
    assert_eq!(again["job_id"], job);
    w.agent.set(job.as_str().unwrap(), ALL_STEPS, None);
    w.agent.give_token(job.as_str().unwrap());
    w.follow().await;
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");
    assert_eq!(w.agent.jobs.lock().unwrap().len(), 1);
}

/// A refusal before anything was made gives the name back.
#[tokio::test]
async fn a_build_that_made_nothing_does_not_hold_the_name() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("preflight"));
    w.follow().await;
    assert_eq!(w.row(&id).await["holds_name"], false);
}

#[tokio::test]
async fn a_host_that_is_not_reached_is_waited_for_and_then_sent_the_job() {
    let w = world().await;
    w.agent.down.store(true, Ordering::SeqCst);
    let (id, job) = w.accepted().await;
    w.follow().await;
    waited(&w, &id, 6).await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "accepted");
    assert_eq!(row["waiting"], "unreachable");
    w.agent.down.store(false, Ordering::SeqCst);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "provisioning");
    assert_eq!(w.agent.posts().last().unwrap().1["job_id"], job.as_str());
}

#[tokio::test]
async fn a_runner_that_refuses_its_settings_is_said_and_tried_again_as_a_new_job() {
    let w = world().await;
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("host_config"));
    w.follow().await;
    assert_eq!(w.row(&id).await["failed_step"], "host_config");
    let again = w.run("fleet.site.retry", json!({"id": id})).await;
    assert_ne!(again["job_id"], json!(job));
}

const ADDRESS: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 7);

/// A built site on a host that has said its address.
async fn built() -> (World, String) {
    let w = world().await;
    let report = karb_fleet_proto::StatusReport {
        protocol: "v1".into(),
        agent_version: "0.0.0".into(),
        host_id: "h1".into(),
        generated_at: "2026-12-23T00:00:00Z".into(),
        disk_free_bytes: None,
        disk_total_bytes: None,
        public_ipv4: Some(ADDRESS.to_string()),
        sites: Vec::new(),
        offsite: None,
    };
    ReportStore::new(w.state.pool.clone(), w.state.commands.clone())
        .record_ok("h1", "2026-12-23T00:00:00Z", &report)
        .await
        .unwrap();
    let (id, job) = w.accepted().await;
    w.follow().await;
    w.agent.set(&job, &["queued", "ready"], None);
    w.agent.give_token(&job);
    w.follow().await;
    assert_eq!(w.row(&id).await["state"], "ready");
    (w, id)
}

fn point(w: &World, names: &[&str], at: Ipv4Addr) {
    let mut dns = w.agent.dns.lock().unwrap();
    for name in names {
        dns.insert((*name).to_owned(), vec![IpAddr::V4(at)]);
    }
}

async fn set_host(w: &World, id: &str, host: Value) -> String {
    w.run("fleet.site.set_host", json!({"id": id, "host": host}))
        .await["job_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn domain_posts(w: &World) -> Vec<Value> {
    w.agent
        .posts()
        .into_iter()
        .filter(|(path, _)| path == "/v1/set-host")
        .map(|(_, body)| body)
        .collect()
}

#[tokio::test]
async fn a_domain_is_connected_when_the_records_point_to_the_host_and_taken_back() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    let job = set_host(&w, &id, json!("Example.ir")).await;
    w.follow().await;
    assert_eq!(
        domain_posts(&w),
        [json!({"job_id": job, "site": "demo-one", "host": "example.ir"})]
    );
    assert_eq!(
        w.row(&id).await["domain"],
        Value::Null,
        "not before the host says"
    );
    w.agent.set(&job, &["queued", "connected"], None);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain"], "example.ir");
    assert_eq!(row["certificate"], "waiting");

    w.agent.certificate.store(true, Ordering::SeqCst);
    w.follow().await;
    assert_eq!(w.row(&id).await["certificate"], "ok");
    assert_eq!(
        *w.agent.certificate_asked.lock().unwrap(),
        [("example.ir".to_owned(), ADDRESS)]
    );

    // With the certificate there, the old address is sent on: a second job
    // for the same name.
    w.follow().await;
    let posts = domain_posts(&w);
    let redirect = posts[1]["job_id"].as_str().unwrap().to_owned();
    assert_ne!(redirect, job);
    assert_eq!(
        posts[1],
        json!({"job_id": redirect, "site": "demo-one", "host": "example.ir", "redirect": true})
    );
    w.agent.set(&redirect, &["queued", "connected"], None);
    w.follow().await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain"], "example.ir");
    assert_eq!(row["certificate"], "ok");
    assert_eq!(domain_posts(&w).len(), 2);

    // Back, with the domain's records already gone.
    w.agent.dns.lock().unwrap().clear();
    let back = set_host(&w, &id, Value::Null).await;
    w.follow().await;
    assert_eq!(
        domain_posts(&w)[2],
        json!({"job_id": back, "site": "demo-one", "host": "demo-one.demo.karbaft.ir"})
    );
    w.agent.set(&back, &["queued", "connected"], None);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["domain"], Value::Null);
    assert_eq!(row["certificate"], Value::Null);
}

#[tokio::test]
async fn no_job_goes_while_a_name_does_not_point_to_the_host() {
    let (w, id) = built().await;
    point(&w, &["example.ir"], ADDRESS);
    point(&w, &["www.example.ir"], Ipv4Addr::new(192, 0, 2, 8));
    set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain_error"], "dns_not_ready");
    assert!(domain_posts(&w).is_empty());
}

#[tokio::test]
async fn an_older_host_and_a_failed_job_leave_the_site_as_it_was() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    w.agent.no_set_host.store(true, Ordering::SeqCst);
    set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    assert_eq!(w.row(&id).await["domain_error"], "host_old");
    assert!(domain_posts(&w).is_empty());

    w.agent.no_set_host.store(false, Ordering::SeqCst);
    let job = set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("connected"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain"], Value::Null);
    assert_eq!(row["domain_error"], "connected");
}

#[tokio::test]
async fn certificate_checks_wait_between_tries() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    let job = set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    w.agent.set(&job, &["queued", "connected"], None);
    w.follow().await;
    w.follow().await;
    w.follow().await;
    assert_eq!(w.agent.certificate_asked.lock().unwrap().len(), 1);
    assert_eq!(w.row(&id).await["certificate_tries"], 1);
}

/// A domain connected and its certificate found: the redirect job is out.
async fn redirecting() -> (World, String, String) {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    let job = set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    w.agent.set(&job, &["queued", "connected"], None);
    w.agent.certificate.store(true, Ordering::SeqCst);
    w.follow().await;
    w.follow().await;
    w.follow().await;
    let job = domain_posts(&w)[1]["job_id"].as_str().unwrap().to_owned();
    (w, id, job)
}

#[tokio::test]
async fn a_redirect_that_fails_keeps_the_domain_and_can_be_asked_again() {
    let (w, id, job) = redirecting().await;
    w.agent.set(&job, &["queued"], Some("connected"));
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain"], "example.ir");
    assert_eq!(row["domain_error"], "redirect");
    assert_eq!(row["certificate"], "failed");
    w.run("fleet.site.check_certificate", json!({"id": id}))
        .await;
    w.follow().await;
    w.follow().await;
    assert_eq!(domain_posts(&w).len(), 3);
    assert_eq!(domain_posts(&w)[2]["redirect"], true);
}

#[tokio::test]
async fn after_a_failed_connect_the_site_can_be_sent_back_to_its_own_address() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    let job = set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    w.agent.set(&job, &["queued"], Some("unrestored"));
    w.follow().await;
    assert_eq!(w.row(&id).await["domain_error"], "unrestored");
    let back = set_host(&w, &id, Value::Null).await;
    w.follow().await;
    assert_eq!(
        domain_posts(&w)[1],
        json!({"job_id": back, "site": "demo-one", "host": "demo-one.demo.karbaft.ir"})
    );
}

#[tokio::test]
async fn a_change_no_host_answers_about_can_be_stopped() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    set_host(&w, &id, json!("example.ir")).await;
    w.agent.down.store(true, Ordering::SeqCst);
    w.follow().await;
    waited(&w, &id, 61).await;
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "connecting");
    assert_eq!(row["waiting"], "unreachable");
    w.run("fleet.site.stop_waiting", json!({"id": id})).await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "ready");
    assert_eq!(row["domain_error"], "stopped_waiting");
    assert_eq!(row["waiting"], Value::Null);
    // Whether the host moved is not known, so the way back is open.
    set_host(&w, &id, Value::Null).await;
}

#[tokio::test]
async fn a_name_at_or_under_our_own_zone_is_not_a_business_domain() {
    let (w, id) = built().await;
    for host in [
        "demo.karbaft.ir",
        "other.demo.karbaft.ir",
        "a.demo-one.demo.karbaft.ir",
    ] {
        let e = w
            .state
            .commands
            .run(
                &w.owner,
                "fleet.site.set_host",
                json!({"id": id, "host": host}),
            )
            .await
            .unwrap_err();
        assert!(format!("{e:?}").contains("own_zone"), "{host}: {e:?}");
    }
}

#[tokio::test]
async fn a_dns_that_does_not_answer_is_waited_for() {
    let (w, id) = built().await;
    set_host(&w, &id, json!("example.ir")).await;
    w.agent.dns_down.store(true, Ordering::SeqCst);
    w.follow().await;
    let row = w.row(&id).await;
    assert_eq!(row["state"], "connecting");
    assert_eq!(row["domain_error"], Value::Null);
    assert!(domain_posts(&w).is_empty());
    w.agent.dns_down.store(false, Ordering::SeqCst);
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    w.follow().await;
    assert_eq!(domain_posts(&w).len(), 1);
}

#[tokio::test]
async fn the_redirect_is_asked_even_when_the_name_is_back_behind_a_cdn() {
    let (w, id) = built().await;
    point(&w, &["example.ir", "www.example.ir"], ADDRESS);
    let job = set_host(&w, &id, json!("example.ir")).await;
    w.follow().await;
    w.agent.set(&job, &["queued", "connected"], None);
    w.agent.certificate.store(true, Ordering::SeqCst);
    w.follow().await;
    // The owner switches the cloud on again, as the panel said they could.
    point(
        &w,
        &["example.ir", "www.example.ir"],
        Ipv4Addr::new(104, 21, 3, 4),
    );
    w.follow().await;
    w.follow().await;
    let posts = domain_posts(&w);
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[1]["redirect"], true);
}

async fn followed(w: &World) -> Vec<String> {
    let looked = w.follow().await["looked"].take();
    serde_json::from_value(looked).unwrap()
}

/// Which requests the follower reads, and in what order: oldest change first,
/// then id, whatever their states.
#[tokio::test]
async fn the_followed_requests_and_their_order() {
    let w = world().await;
    let good = |state: &str, certificate: Option<&str>| {
        json!({"site": "s", "pack": "professional", "business_name": "n", "city": "c",
               "phone": "09120000000", "host_id": "h", "state": state,
               "certificate": certificate})
        .to_string()
    };
    let at = |day: u32| format!("2026-12-0{day}T00:00:00.000Z");
    let rows = [
        ("j", good("connecting", None), at(1)),
        ("b", good("accepted", None), at(3)),
        ("a", good("resuming", Some("waiting")), at(3)),
        ("c", good("provisioning", None), at(2)),
        ("d", good("suspending", None), at(4)),
        ("e", good("ready", Some("waiting")), at(2)),
        ("f", good("ready", Some("ok")), at(1)),
        ("g", good("requested", Some("waiting")), at(1)),
        ("h", good("failed", None), at(1)),
        // Listed by its state, but not a request: left out.
        ("i", r#"{"state": "accepted"}"#.to_owned(), at(1)),
    ];
    for (id, data, at) in &rows {
        sqlx::query(
            "INSERT INTO fleet_fleet_site_request
                 (id, version, data, search_key, created_at, updated_at)
             VALUES (?1, 1, ?2, '', ?3, ?3)",
        )
        .bind(id)
        .bind(data)
        .bind(at)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
    assert_eq!(followed(&w).await, ["j", "c", "e", "a", "b", "d"]);
    // A row that is not JSON at all fails the whole read.
    sqlx::query("UPDATE fleet_fleet_site_request SET data = '{bad' WHERE id = 'h'")
        .execute(&w.state.pool)
        .await
        .unwrap();
    let look = w.follow().await;
    assert_eq!(look, json!({"looked": [], "reached": false}));
}

/// Rows as a hand could leave them: which of them still hold a site's name.
#[tokio::test]
async fn which_rows_hold_a_name() {
    let w = world().await;
    let ask = async |site: &str| {
        let input = json!({"site": site, "pack": "professional", "business_name": "n",
                           "city": "c", "phone": "09121234567", "consent": true, "host_id": "h1"});
        w.state
            .commands
            .run(&w.owner, "fleet.site.request", input)
            .await
    };
    let first = ask("demo-one").await.unwrap();
    let cases = [
        ("json_set(data, '$.state', 'requested')", true),
        ("json_set(data, '$.state', 'ready')", true),
        ("json_set(data, '$.state', 7)", true),
        ("json_set(data, '$.state', 'failed')", false),
        (
            "json_set(data, '$.state', 'failed', '$.holds_name', json('true'))",
            true,
        ),
        (
            "json_set(data, '$.state', 'failed', '$.holds_name', 1)",
            true,
        ),
        (
            "json_set(data, '$.state', 'failed', '$.holds_name', 'true')",
            false,
        ),
        ("json_remove(data, '$.state')", false),
        (
            "json_set(json_remove(data, '$.state'), '$.holds_name', json('true'))",
            true,
        ),
    ];
    for (change, holds) in cases {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE fleet_fleet_site_request SET data = {change} WHERE id = ?"
        )))
        .bind(first["id"].as_str().unwrap())
        .execute(&w.state.pool)
        .await
        .unwrap();
        let again = ask("demo-one").await;
        assert_eq!(again.is_err(), holds, "{change}: {again:?}");
        if let Ok(out) = again {
            sqlx::query("DELETE FROM fleet_fleet_site_request WHERE id = ?")
                .bind(out["id"].as_str().unwrap())
                .execute(&w.state.pool)
                .await
                .unwrap();
        }
    }
    // A row that is not JSON at all fails the command, it is not passed over.
    sqlx::query("UPDATE fleet_fleet_site_request SET data = '{bad'")
        .execute(&w.state.pool)
        .await
        .unwrap();
    let e = ask("demo-two").await.unwrap_err();
    assert!(
        !matches!(e, karb_core::command::CommandError::Invalid(_)),
        "{e:?}"
    );
}
