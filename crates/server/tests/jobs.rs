//! The jobs dispatcher at boot: the server holds a `Jobs` value and one
//! supervised task per lane (`jobs-default`, `jobs-network`, `jobs-heavy`)
//! drives it.

use chrono::{DateTime, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use std::sync::Arc;

#[tokio::test]
async fn the_server_boots_with_the_declared_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let jobs = state.jobs.states().await.unwrap();
    #[cfg_attr(not(feature = "appointments"), allow(unused_mut))]
    let mut expected = vec![("crm.pulse", 600)];
    #[cfg(feature = "appointments")]
    expected.push(("appointments.due", 3_600));
    for (name, every_secs) in expected {
        let job = jobs
            .iter()
            .find(|j| j.name == name)
            .unwrap_or_else(|| panic!("job {name} is listed"));
        assert_eq!(job.every_secs, every_secs, "{name}");
    }
}

#[tokio::test]
async fn the_kernel_jobs_are_listed() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let ctx = at(owner(), "2026-12-21T09:00:00Z".parse().unwrap());
    let out = state
        .commands
        .run(&ctx, "job.list", json!({}))
        .await
        .unwrap();
    let items = out["items"].as_array().unwrap();
    for (name, every_secs) in [
        ("proposal.sweep", 600),
        ("inbox.notice", 1800),
        ("brief.send", 600),
    ] {
        let job = items
            .iter()
            .find(|j| j["name"] == name)
            .unwrap_or_else(|| panic!("job {name} is listed"));
        assert_eq!(job["module"], "kernel", "{name}");
        assert_eq!(job["every_secs"], every_secs, "{name}");
    }
}

#[tokio::test]
async fn one_task_per_lane_is_started() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    for name in ["jobs-default", "jobs-network", "jobs-heavy"] {
        assert!(state.tasks.is_started(name), "{name}");
    }
}

/// The dispatcher itself runs a pass at boot: every listed job finishes once
/// without the test calling `run_due`.
#[tokio::test]
async fn the_dispatcher_runs_every_job_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    first_pass_done(&state).await;
    for job in state.jobs.states().await.unwrap() {
        assert_eq!(job.last_outcome.as_deref(), Some("ok"), "{}", job.name);
    }
}

fn at(actor: Actor, now: DateTime<Utc>) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: Arc::new(FixedClock(now)),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    }
}

fn owner() -> Actor {
    Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

async fn create(state: &AppState, ctx: &Ctx, type_: &str, data: Value) -> String {
    let out = state
        .commands
        .run(ctx, &format!("{type_}.create"), json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

#[cfg(feature = "appointments")]
/// A hold taken in the past (SMS code on, so it stays `held`), long lapsed
/// by the server's real clock. Returns the booking id.
async fn lapsed_hold(state: &AppState) -> String {
    let now: DateTime<Utc> = "2026-12-12T08:00:00Z".parse().unwrap();
    let staff = at(owner(), now);
    let loc = create(
        state,
        &staff,
        "location",
        json!({"name": "clinic", "timezone": "Asia/Tehran"}),
    )
    .await;
    let svc = create(
        state,
        &staff,
        "service",
        json!({"name": "visit", "duration_min": 30, "location": loc}),
    )
    .await;
    let p = create(
        state,
        &staff,
        "provider",
        json!({"name": "doc", "location": loc}),
    )
    .await;
    create(
        state,
        &staff,
        "provider_service",
        json!({"provider": p, "service": svc}),
    )
    .await;
    create(
        state,
        &staff,
        "availability_rule",
        json!({"provider": p, "weekday": "wed", "start": "09:00", "end": "12:00"}),
    )
    .await;
    let visitor = at(Actor::visitor(vec!["appointment:visit".into()]), now);
    let slots = state
        .commands
        .run(
            &visitor,
            "appointment.find_slots",
            json!({"service": svc, "provider": p, "day": "2026-12-16"}),
        )
        .await
        .unwrap();
    let token = slots["slots"][0]["token"].clone();
    let held = state
        .commands
        .run(
            &visitor,
            "appointment.hold",
            json!({"token": token, "name": "Test", "mobile": "09120000000"}),
        )
        .await
        .unwrap();
    assert_eq!(held["status"], "held");
    held["booking"].as_str().unwrap().to_owned()
}

#[cfg(feature = "appointments")]
async fn status_of(state: &AppState, id: &str) -> String {
    sqlx::query_scalar(
        "SELECT json_extract(data, '$.status') FROM appointments_booking WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .unwrap()
}

async fn job_state(state: &AppState, name: &str) -> karb_core::jobs::JobState {
    state
        .jobs
        .states()
        .await
        .unwrap()
        .into_iter()
        .find(|j| j.name == name)
        .expect("job is listed")
}

/// The boot pass already ran the job once; make it due again. The server's
/// own dispatcher may take the run first, so callers wait for the outcome.
async fn make_due(state: &AppState, name: &str) {
    sqlx::query("UPDATE job_state SET next_due_at = '2000-01-01T00:00:00.000Z' WHERE name = ?")
        .bind(name)
        .execute(&state.pool)
        .await
        .unwrap();
    state.jobs.run_due().await.unwrap();
}

/// Waits, without calling `run_due`, until the server's own dispatcher has
/// finished every listed job once: proof that its loop runs.
async fn first_pass_done(state: &AppState) {
    wait_until("the dispatcher finishes every job once", || async {
        let jobs = state.jobs.states().await.unwrap();
        !jobs.is_empty() && jobs.iter().all(|j| j.last_finished_at.is_some())
    })
    .await;
}

/// Polls `check` until it holds, for up to 5 seconds; the server's own
/// dispatcher may take a due run before the test does, so callers wait for
/// the effect.
async fn wait_until<F, Fut>(what: &str, check: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    wait_up_to(5, what, check).await;
}

/// Like [`wait_until`], for up to `secs` seconds.
async fn wait_up_to<F, Fut>(secs: u64, what: &str, check: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    for _ in 0..secs * 20 {
        if check().await {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("never happened: {what}");
}

#[cfg(feature = "appointments")]
async fn wait_for_outcome(state: &AppState, name: &str, outcome: &str) {
    wait_until(&format!("job {name} outcome {outcome}"), || async {
        job_state(state, name).await.last_outcome.as_deref() == Some(outcome)
    })
    .await;
}

#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_lapsed_hold_expires_through_the_job() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    first_pass_done(&state).await;
    let id = lapsed_hold(&state).await;
    // The hold's own run-once job would expire it too (cause `once:<id>`);
    // stop it while it waits, so only the hourly pass can expire the hold.
    let job: String =
        sqlx::query_scalar("SELECT id FROM job_once WHERE module = 'appointments' AND key = ?")
            .bind(format!("hold:{id}"))
            .fetch_one(&state.pool)
            .await
            .unwrap();
    let stopped = state
        .commands
        .run(&at(owner(), Utc::now()), "job.stop", json!({"id": job}))
        .await
        .unwrap();
    assert_eq!(stopped["status"], "cancelled");

    make_due(&state, "appointments.due").await;
    // The outcome is already "ok" from the boot pass, so wait on the hold.
    wait_until("the hold expires", || async {
        status_of(&state, &id).await == "expired"
    })
    .await;
    assert_eq!(status_of(&state, &id).await, "expired");
    let job = job_state(&state, "appointments.due").await;
    assert_eq!(job.last_outcome.as_deref(), Some("ok"));
    assert_eq!(job.failures, 0);
    let causes: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT cause FROM event_log WHERE entity_type = 'booking' AND entity_id = ?",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await
    .unwrap();
    assert!(
        causes
            .iter()
            .any(|c| c.as_deref() == Some("job:appointments.due")),
        "causes: {causes:?}"
    );
}

/// The hold's own run-once job, through the kernel's real lane pass: the
/// hold expires with the job's cause and the job ends done.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_lapsed_hold_expires_through_its_run_once_job_in_the_lane_pass() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    first_pass_done(&state).await;
    let id = lapsed_hold(&state).await;
    let (job, command): (String, String) = sqlx::query_as(
        "SELECT id, command FROM job_once
         WHERE module = 'appointments' AND key = ? AND status = 'pending'",
    )
    .bind(format!("hold:{id}"))
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(command, "appointment.hold.expire");

    state
        .jobs
        .run_due_in(karb_core::jobs::Lane::Default)
        .await
        .unwrap();
    wait_until("the hold's job is done", || async {
        let st: String = sqlx::query_scalar("SELECT status FROM job_once WHERE id = ?")
            .bind(&job)
            .fetch_one(&state.pool)
            .await
            .unwrap();
        st == "done"
    })
    .await;
    assert_eq!(status_of(&state, &id).await, "expired");
    let causes: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT cause FROM event_log WHERE entity_type = 'booking' AND entity_id = ?",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await
    .unwrap();
    assert!(
        causes
            .iter()
            .any(|c| c.as_deref() == Some(format!("once:{job}").as_str())),
        "causes: {causes:?}"
    );
}

#[cfg(feature = "appointments")]
#[tokio::test]
async fn with_appointments_switched_off_the_job_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    first_pass_done(&state).await;
    state
        .commands
        .run(
            &Ctx::system(owner()),
            "modules.set_enabled",
            json!({"module": "appointments", "enabled": false}),
        )
        .await
        .unwrap();

    make_due(&state, "appointments.due").await;
    wait_for_outcome(&state, "appointments.due", "skipped").await;

    let job = job_state(&state, "appointments.due").await;
    assert_eq!(job.last_outcome.as_deref(), Some("skipped"));
    assert_eq!(job.failures, 0);
}

/// A business with one opportunity whose manual first message went out long
/// ago, so its follow-up is due by the server's real clock, and the pulse
/// switched on. Returns the opportunity id.
async fn due_follow_up(state: &AppState) -> String {
    let sent: DateTime<Utc> = "2026-12-01T09:00:00Z".parse().unwrap();
    let staff = at(owner(), sent);
    let biz = create(state, &staff, "crm_business", json!({"name": "Clinic A"})).await;
    let opp = create(
        state,
        &staff,
        "crm_opportunity",
        json!({"business": biz, "title": "site"}),
    )
    .await;
    for tag in ["first-1", "followup-1"] {
        create(
            state,
            &staff,
            "crm_growth_asset",
            json!({"kind": "message", "title": tag, "tag": tag,
                   "status": "approved", "body": "{business}: {demo_link}"}),
        )
        .await;
    }
    state
        .commands
        .run(
            &staff,
            "crm.opportunity.attach_demo",
            json!({"opportunity": opp, "demo_url": "https://a.karbaft.ir"}),
        )
        .await
        .unwrap();
    state
        .commands
        .run(
            &staff,
            "crm.outreach.settings_set",
            json!({"link_base": "https://karbaft.ir", "recontact_days": 1,
                   "followup_asset_tag": "followup-1", "pulse_enabled": true}),
        )
        .await
        .unwrap();
    let draft = state
        .commands
        .run(
            &staff,
            "crm.outreach.draft",
            json!({"opportunity": opp, "asset_tag": "first-1", "channel": "manual",
                   "contact": null}),
        )
        .await
        .unwrap();
    let id = draft["id"].as_str().unwrap().to_owned();
    let version: i64 =
        sqlx::query_scalar("SELECT version FROM crm_crm_outreach_draft WHERE id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await
            .unwrap();
    state
        .commands
        .run(
            &staff,
            "crm.outreach.approve",
            json!({"id": id, "version": version}),
        )
        .await
        .unwrap();
    state
        .commands
        .run(&staff, "crm.outreach.mark_sent", json!({"id": id}))
        .await
        .unwrap();
    opp
}

async fn follow_up_drafts(state: &AppState) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM crm_crm_outreach_draft \
         WHERE json_extract(data, '$.reason') LIKE 'پیگیری خودکار%'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_due_follow_up_is_drafted_through_the_job() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    first_pass_done(&state).await;
    due_follow_up(&state).await;

    make_due(&state, "crm.pulse").await;
    wait_until("the follow-up is drafted", || async {
        follow_up_drafts(&state).await == 1
    })
    .await;
    let job = job_state(&state, "crm.pulse").await;
    assert_eq!(job.last_outcome.as_deref(), Some("ok"));
    assert_eq!(job.failures, 0);
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE entity_type = 'crm_outreach_draft'")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    assert!(
        causes.iter().any(|c| c.as_deref() == Some("job:crm.pulse")),
        "causes: {causes:?}"
    );
}

#[test]
fn the_server_names_neither_module_in_its_loops() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app.rs");
    let source = std::fs::read_to_string(path).unwrap();
    for name in ["crm.pulse.run", "appointment.run_due"] {
        assert!(!source.contains(name), "app.rs still names {name}");
    }
}

// ---- the outbox, payment reconcile and wallet hold expiry as jobs (Task 4)

mod moved {
    use super::{first_pass_done, job_state, wait_until, wait_up_to};
    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use karb_core::auth::Actor;
    use karb_core::capability::{
        Capabilities, FakeSms, Inquiry, PaymentError, PaymentProvider, PaymentStart, Verified,
    };
    use karb_core::clock::{FixedClock, to_db};
    use karb_core::config::Config;
    use karb_core::ctx::Ctx;
    use karb_core::jobs::Lane;
    use karb_core::module::Module;
    use karb_core::site::SiteModule;
    use karb_core::wallet::{self, HoldId, WalletCtx};
    use karb_server::app::{AppState, build_app_with};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    async fn boot(dir: &std::path::Path, caps: Capabilities) -> AppState {
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (_app, state) = build_app_with(Config::minimal(dir), modules, caps)
            .await
            .unwrap();
        state
    }

    async fn queue_sms(state: &AppState, id: &str) {
        sqlx::query(
            "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at,
                                 created_at)
             VALUES (?, 'sms', '09121234567', 'پیام', 'pending', 0,
                     '2000-01-01T00:00:00.000Z', '2000-01-01T00:00:00.000Z')",
        )
        .bind(id)
        .execute(&state.pool)
        .await
        .unwrap();
    }

    async fn outbox_status(state: &AppState, id: &str) -> String {
        sqlx::query_scalar("SELECT status FROM outbox WHERE id = ?")
            .bind(id)
            .fetch_one(&state.pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn the_outbox_sends_through_its_job_in_the_network_lane() {
        let dir = tempfile::tempdir().unwrap();
        let sms = Arc::new(FakeSms::default());
        let state = boot(dir.path(), Capabilities::default().with_sms(sms.clone())).await;
        let job = job_state(&state, "outbox.send").await;
        assert_eq!(job.lane, "network");
        assert_eq!(job.every_secs, 5);
        assert_eq!(job.module, "kernel");
        queue_sms(&state, "t1").await;
        // The network lane wakes every 5 seconds (the outbox job): wait 8.
        wait_up_to(8, "the sms is sent", || async {
            outbox_status(&state, "t1").await == "sent"
        })
        .await;
        assert_eq!(sms.sent.lock().unwrap().len(), 1);
        wait_up_to(8, "the job records its run", || async {
            job_state(&state, "outbox.send")
                .await
                .last_outcome
                .as_deref()
                == Some("ok")
        })
        .await;
    }

    #[tokio::test]
    async fn a_site_with_no_channel_and_no_gateway_declares_neither_job() {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(dir.path(), Capabilities::default()).await;
        let names: Vec<String> = state
            .jobs
            .states()
            .await
            .unwrap()
            .into_iter()
            .map(|j| j.name)
            .collect();
        assert!(!names.iter().any(|n| n == "outbox.send"), "{names:?}");
        assert!(!names.iter().any(|n| n == "payment.reconcile"), "{names:?}");
    }

    /// A gateway whose `inquire` waits until the test opens the gate.
    struct SlowGateway {
        entered: AtomicBool,
        open: tokio::sync::Semaphore,
    }

    impl Default for SlowGateway {
        fn default() -> Self {
            SlowGateway {
                entered: AtomicBool::new(false),
                open: tokio::sync::Semaphore::new(0),
            }
        }
    }

    #[async_trait]
    impl PaymentProvider for SlowGateway {
        fn id(&self) -> &'static str {
            "slow"
        }
        async fn request(
            &self,
            _amount_rial: i64,
            _callback_url: &url::Url,
            _reference: &str,
        ) -> Result<PaymentStart, PaymentError> {
            Err(PaymentError::NotPaid)
        }
        async fn verify(&self, _track_id: &str) -> Result<Verified, PaymentError> {
            Err(PaymentError::NotPaid)
        }
        async fn inquire(&self, _track_id: &str) -> Result<Inquiry, PaymentError> {
            self.entered.store(true, Ordering::SeqCst);
            let _permit = self.open.acquire().await.unwrap();
            Ok(Inquiry::Pending)
        }
    }

    #[tokio::test]
    async fn a_slow_gateway_does_not_hold_up_the_outbox() {
        let dir = tempfile::tempdir().unwrap();
        let gateway = Arc::new(SlowGateway::default());
        let sms = Arc::new(FakeSms::default());
        let caps = Capabilities::default()
            .with_sms(sms.clone())
            .with_payments(gateway.clone());
        let state = boot(dir.path(), caps).await;
        first_pass_done(&state).await;
        // An intent left open an hour ago, so the reconcile asks the gateway.
        sqlx::query(
            "INSERT INTO payment_intent (id, at, amount_rial, ref, provider, track_id, state)
             VALUES ('i1', ?, 1000, 'r1', 'slow', 'trk1', 'redirected')",
        )
        .bind(to_db(Utc::now() - chrono::Duration::hours(1)))
        .execute(&state.pool)
        .await
        .unwrap();
        sqlx::query(
            "UPDATE job_state SET next_due_at = '2000-01-01T00:00:00.000Z'
             WHERE name = 'payment.reconcile'",
        )
        .execute(&state.pool)
        .await
        .unwrap();
        // A heavy-lane pass takes the reconcile now, rather than waiting up
        // to a minute for the lane's own loop.
        let heavy = {
            let jobs = state.jobs.clone();
            tokio::spawn(async move { jobs.run_due_in(Lane::Heavy).await })
        };
        wait_until("the reconcile is waiting on the gateway", || async {
            gateway.entered.load(Ordering::SeqCst)
        })
        .await;
        queue_sms(&state, "t2").await;
        // The network lane's own loop wakes every 5 seconds (the outbox job).
        wait_up_to(8, "the sms is sent while the gateway hangs", || async {
            outbox_status(&state, "t2").await == "sent"
        })
        .await;
        assert!(state.tasks.is_started("jobs-network"));
        gateway.open.add_permits(10);
        heavy.await.unwrap().unwrap();
    }

    /// The network lane holds the outbox alone, so a slow job cannot delay
    /// messages: no other declared job is in it, and no module names it.
    #[tokio::test]
    async fn the_outbox_has_the_network_lane_to_itself() {
        let dir = tempfile::tempdir().unwrap();
        let caps = Capabilities::default()
            .with_sms(Arc::new(FakeSms::default()))
            .with_payments(Arc::new(karb_core::capability::FakePayments::default()));
        let state = boot(dir.path(), caps).await;
        let names: Vec<String> =
            sqlx::query_scalar("SELECT name FROM job_state WHERE lane = 'network' ORDER BY name")
                .fetch_all(&state.pool)
                .await
                .unwrap();
        assert_eq!(names, ["outbox.send"]);

        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let modules = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules");
        let mut files = Vec::new();
        sources(&modules, &mut files);
        assert!(files.len() > 10, "module sources found: {}", files.len());
        for file in files {
            let source = std::fs::read_to_string(&file).unwrap();
            assert!(
                !source.contains("Lane::Network"),
                "{} names the network lane",
                file.display()
            );
        }
    }

    fn system_at(now: DateTime<Utc>) -> Ctx {
        Ctx {
            lang: None,
            actor: Actor::system(),
            clock: Arc::new(FixedClock(now)),
            ids: Arc::new(karb_core::ids::UuidV7),
            cause: None,
        }
    }

    async fn hold_state(state: &AppState, id: i64) -> String {
        sqlx::query_scalar("SELECT state FROM wallet_hold WHERE id = ?")
            .bind(id)
            .fetch_one(&state.pool)
            .await
            .unwrap()
    }

    async fn hold_job(state: &AppState, id: i64) -> Option<(String, String, String)> {
        sqlx::query_as(
            "SELECT id, status, command FROM job_once WHERE module = 'kernel' AND key = ?
             ORDER BY created_at DESC LIMIT 1",
        )
        .bind(format!("hold:{id}"))
        .fetch_optional(&state.pool)
        .await
        .unwrap()
    }

    async fn held(state: &AppState) -> i64 {
        sqlx::query_scalar("SELECT held_rial FROM wallet WHERE id = 1")
            .fetch_one(&state.pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_hold_is_released_by_its_own_job_at_its_expiry() {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(dir.path(), Capabilities::default()).await;
        // The boot pass runs the hourly sweep once; let it finish first, or
        // it may release the old hold before its own job does.
        first_pass_done(&state).await;
        let ctx = system_at(Utc::now());
        let w = WalletCtx::new(&state.pool, &ctx);
        wallet::topup(&w, 1000, "p1").await.unwrap();
        // Taken 20 minutes ago: its expiry has passed.
        let old = system_at(Utc::now() - chrono::Duration::minutes(20));
        let HoldId(id) = wallet::hold(&WalletCtx::new(&state.pool, &old), "ai", "r-old", 400)
            .await
            .unwrap();
        // Taken now: not yet due.
        let HoldId(fresh) = wallet::hold(&w, "ai", "r-new", 300).await.unwrap();
        let (job, status, command) = hold_job(&state, id).await.expect("a job for the hold");
        assert_eq!(command, "wallet.hold.expire");
        assert_eq!(status, "pending");
        let run_at: String = sqlx::query_scalar("SELECT run_at FROM job_once WHERE id = ?")
            .bind(&job)
            .fetch_one(&state.pool)
            .await
            .unwrap();
        let expires: String = sqlx::query_scalar("SELECT expires_at FROM wallet_hold WHERE id = ?")
            .bind(id)
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert_eq!(run_at, expires);
        assert_eq!(held(&state).await, 700);

        state.jobs.run_due_in(Lane::Default).await.unwrap();
        wait_until("the old hold is released", || async {
            hold_state(&state, id).await == "released"
        })
        .await;
        assert_eq!(hold_state(&state, fresh).await, "open");
        assert_eq!(held(&state).await, 300);
        wait_until("its job is done", || async {
            hold_job(&state, id).await.unwrap().1 == "done"
        })
        .await;
        assert_eq!(hold_job(&state, fresh).await.unwrap().1, "pending");
        let cause: Option<String> = sqlx::query_scalar(
            "SELECT cause FROM event_log WHERE event = 'wallet.release' AND entity_id = ?",
        )
        .bind(id.to_string())
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert_eq!(cause, Some(format!("once:{job}")));

        // Run twice (a restart after the release): nothing more happens.
        let out = state
            .commands
            .run(
                &Ctx::system(Actor::job(&["wallet:system"])),
                "wallet.hold.expire",
                serde_json::json!({"id": id}),
            )
            .await
            .unwrap();
        assert_eq!(out["released"], 0);
        assert_eq!(held(&state).await, 300);
        // And a hold not yet past its expiry is left alone.
        let out = state
            .commands
            .run(
                &Ctx::system(Actor::job(&["wallet:system"])),
                "wallet.hold.expire",
                serde_json::json!({"id": fresh}),
            )
            .await
            .unwrap();
        assert_eq!(out["released"], 0);
        assert_eq!(hold_state(&state, fresh).await, "open");
    }

    #[tokio::test]
    async fn a_hold_whose_job_failed_is_released_by_the_hourly_sweep() {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(dir.path(), Capabilities::default()).await;
        // The boot pass's own sweep must not take the hold before the test does.
        first_pass_done(&state).await;
        let job = job_state(&state, "wallet.hold.sweep").await;
        assert_eq!((job.every_secs, job.lane.as_str()), (3600, "default"));
        assert_eq!(job.module, "kernel");
        let ctx = system_at(Utc::now());
        wallet::topup(&WalletCtx::new(&state.pool, &ctx), 1000, "p1")
            .await
            .unwrap();
        let old = system_at(Utc::now() - chrono::Duration::minutes(20));
        let HoldId(id) = wallet::hold(&WalletCtx::new(&state.pool, &old), "ai", "r-f", 400)
            .await
            .unwrap();
        // Its own job used up its attempts.
        sqlx::query(
            "UPDATE job_once SET status = 'failed', attempts = 5, finished_at = run_at
             WHERE module = 'kernel' AND key = ?",
        )
        .bind(format!("hold:{id}"))
        .execute(&state.pool)
        .await
        .unwrap();
        assert_eq!(hold_state(&state, id).await, "open");
        let out = state
            .commands
            .run(
                &Ctx::system(Actor::job(&["wallet:system"])),
                "wallet.hold.sweep",
                serde_json::json!({}),
            )
            .await
            .unwrap();
        assert_eq!(out["released"], 1);
        assert_eq!(hold_state(&state, id).await, "released");
        assert_eq!(held(&state).await, 0);
    }

    #[tokio::test]
    async fn a_captured_hold_has_no_pending_job() {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(dir.path(), Capabilities::default()).await;
        let ctx = system_at(Utc::now());
        let w = WalletCtx::new(&state.pool, &ctx);
        wallet::topup(&w, 1000, "p1").await.unwrap();
        let captured = wallet::hold(&w, "ai", "r-cap", 400).await.unwrap();
        let released = wallet::hold(&w, "ai", "r-rel", 100).await.unwrap();
        assert_eq!(hold_job(&state, captured.0).await.unwrap().1, "pending");
        wallet::capture(&w, captured, 350, "tokens", 10.0, "fake")
            .await
            .unwrap();
        wallet::release(&w, released).await.unwrap();
        for id in [captured.0, released.0] {
            assert_eq!(hold_job(&state, id).await.unwrap().1, "cancelled", "{id}");
        }
        let live: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM job_once WHERE status IN ('pending', 'running')",
        )
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert_eq!(live, 0);
    }

    #[tokio::test]
    async fn holds_open_before_the_upgrade_are_released_at_boot() {
        let dir = tempfile::tempdir().unwrap();
        let (expired, open) = {
            // The old version: holds with no job.
            let pool = karb_core::db::open(dir.path()).await.unwrap();
            let now = system_at(Utc::now());
            let old = system_at(Utc::now() - chrono::Duration::minutes(20));
            wallet::topup(&WalletCtx::new(&pool, &now), 1000, "p1")
                .await
                .unwrap();
            let a = wallet::hold(&WalletCtx::new(&pool, &old), "ai", "r-a", 400)
                .await
                .unwrap();
            let b = wallet::hold(&WalletCtx::new(&pool, &now), "ai", "r-b", 300)
                .await
                .unwrap();
            sqlx::query("DELETE FROM job_once")
                .execute(&pool)
                .await
                .unwrap();
            pool.close().await;
            (a.0, b.0)
        };
        let state = boot(dir.path(), Capabilities::default()).await;
        assert_eq!(hold_state(&state, expired).await, "released");
        assert_eq!(hold_state(&state, open).await, "open");
        assert_eq!(held(&state).await, 300);
        let (_, status, command) = hold_job(&state, open)
            .await
            .expect("the open hold has a job");
        assert_eq!(
            (status.as_str(), command.as_str()),
            ("pending", "wallet.hold.expire")
        );
        assert!(hold_job(&state, expired).await.is_none());
        // A second boot schedules nothing new.
        drop(state);
        let again = boot(dir.path(), Capabilities::default()).await;
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_once")
            .fetch_one(&again.pool)
            .await
            .unwrap();
        assert_eq!(n, 1);
    }

    #[tokio::test]
    async fn the_server_no_longer_runs_these_three_loops() {
        let dir = tempfile::tempdir().unwrap();
        let caps = Capabilities::default()
            .with_sms(Arc::new(FakeSms::default()))
            .with_payments(Arc::new(karb_core::capability::FakePayments::default()));
        let state = boot(dir.path(), caps).await;
        for name in ["outbox", "payment-reconcile", "wallet-hold-expiry"] {
            assert!(!state.tasks.is_started(name), "{name} is still a loop");
        }
        for name in ["outbox.send", "payment.reconcile"] {
            job_state(&state, name).await;
        }
    }
}
