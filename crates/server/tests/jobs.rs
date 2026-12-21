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
    expected.push(("appointments.due", 300));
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
    for (name, every_secs) in [("proposal.sweep", 600), ("inbox.notice", 1800)] {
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

/// Polls `check` until it holds; the server's own dispatcher may take a due
/// run before the test does, so callers wait for the effect.
async fn wait_until<F, Fut>(what: &str, check: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    for _ in 0..100 {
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
