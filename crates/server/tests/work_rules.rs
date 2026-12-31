//! The task rules (the `work` module's job `work.rules`): off until switched on, one task
//! per thing, closed with the thing, one booking task a day, and a line of
//! counts in the morning brief.

#![cfg(all(feature = "work", feature = "leads", feature = "appointments"))]

use chrono::{DateTime, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::clock::{FixedClock, to_db};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_state};
use karb_server::status;
use serde_json::{Value, json};
use std::sync::Arc;

/// 08:00 on 2026-12-23 in Tehran.
const EIGHT: &str = "2026-12-23T04:30:00Z";

async fn run(state: &AppState, command: &str, input: Value) -> Value {
    run_at(state, EIGHT, command, input).await
}

async fn run_at(state: &AppState, at: &str, command: &str, input: Value) -> Value {
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: Arc::new(FixedClock(at.parse::<DateTime<Utc>>().unwrap())),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    state.commands.run(&ctx, command, input).await.unwrap()
}

async fn row(state: &AppState, table: &str, id: &str, data: Value) {
    let sql = format!(
        "INSERT OR REPLACE INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', ?, ?)"
    );
    let at = to_db("2026-12-22T04:00:00Z".parse::<DateTime<Utc>>().unwrap());
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data.to_string())
        .bind(&at)
        .bind(&at)
        .execute(&state.pool)
        .await
        .unwrap();
}

/// `(title, state)` of every task, oldest first.
async fn tasks(state: &AppState) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT json_extract(data, '$.title'), json_extract(data, '$.state')
         FROM work_work_task ORDER BY rowid",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap()
}

async fn site(dir: &std::path::Path) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    build_state(Config::minimal(dir), modules, caps)
        .await
        .unwrap()
}

async fn booking(state: &AppState, id: &str, status: &str) {
    let data = json!({"provider": "p1", "local_date": "2026-12-24", "status": status});
    row(state, "appointments_booking", id, data).await;
}

async fn lead(state: &AppState, id: &str, status: &str) {
    let data = json!({"name": "مریم", "phone": "09123456789", "status": status});
    row(state, "leads_lead", id, data).await;
}

async fn switch_on(state: &AppState) {
    run(
        state,
        "settings.update",
        json!({"group": "task_rules", "version": 0,
               "value": {"new_request": true, "confirm_bookings": true}}),
    )
    .await;
}

#[tokio::test]
async fn nothing_is_made_until_the_owner_switches_a_rule_on() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    lead(&state, "l1", "new").await;
    assert_eq!(run(&state, "work.rules", json!({})).await["changed"], 0);
    assert!(tasks(&state).await.is_empty());
}

#[tokio::test]
async fn one_task_per_request_and_one_a_day_for_bookings_closed_with_the_thing() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    row(
        &state,
        "appointments_provider",
        "p1",
        json!({"name": "دکتر"}),
    )
    .await;
    lead(&state, "l1", "new").await;
    for id in ["b1", "b2"] {
        booking(&state, id, "booked").await;
    }
    run(&state, "work.rules", json!({})).await;
    assert_eq!(run(&state, "work.rules", json!({})).await["changed"], 0);
    let open = |t: &str| (t.to_owned(), "open".to_owned());
    assert_eq!(
        tasks(&state).await,
        [open("تماس با درخواست تازه"), open("تأیید ۲ نوبت فردا")]
    );
    // The count follows the day; the answered request and the confirmed day close.
    booking(&state, "b2", "confirmed").await;
    run(&state, "work.rules", json!({})).await;
    assert_eq!(tasks(&state).await[1], open("تأیید ۱ نوبت فردا"));
    booking(&state, "b1", "confirmed").await;
    lead(&state, "l1", "contacted").await;
    run(&state, "work.rules", json!({})).await;
    let states: Vec<String> = tasks(&state).await.into_iter().map(|(_, s)| s).collect();
    assert_eq!(states, ["done", "done"]);
}

/// A rule whose module is switched off does nothing: it makes no task, and it
/// closes none, as if everything were answered. The other rule goes on.
#[tokio::test]
async fn a_rule_rests_while_its_module_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    let provider = json!({"name": "دکتر"});
    row(&state, "appointments_provider", "p1", provider).await;
    lead(&state, "l1", "new").await;
    booking(&state, "b1", "booked").await;
    run(&state, "work.rules", json!({})).await;
    let both = tasks(&state).await;
    assert_eq!(both.len(), 2);

    let switch = |module: &str, on: bool| json!({"module": module, "enabled": on});
    for module in ["leads", "appointments"] {
        run(&state, "modules.set_enabled", switch(module, false)).await;
    }
    lead(&state, "l1", "contacted").await;
    lead(&state, "l2", "new").await;
    booking(&state, "b1", "confirmed").await;
    assert_eq!(run(&state, "work.rules", json!({})).await["changed"], 0);
    assert_eq!(tasks(&state).await, both);

    run(&state, "modules.set_enabled", switch("leads", true)).await;
    assert_eq!(run(&state, "work.rules", json!({})).await["changed"], 2);
    let states: Vec<String> = tasks(&state).await.into_iter().map(|(_, s)| s).collect();
    assert_eq!(states, ["done", "open", "open"]);
}

#[tokio::test]
async fn the_morning_brief_counts_tasks_and_names_nobody() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    for (group, value) in [
        ("notify", json!({"bale_chat_id": "777"})),
        (
            "brief",
            json!({"enabled": true, "hour": 8, "quiet_line": false}),
        ),
    ] {
        let input = json!({"group": group, "version": 0, "value": value});
        run(&state, "settings.update", input).await;
    }
    for (title, due) in [("زنگ به مریم", "2026-12-23"), ("قدیمی", "2026-12-20")] {
        run(
            &state,
            "work_task.create",
            json!({"data": {"title": title, "due": due}}),
        )
        .await;
    }
    run(&state, "brief.send", json!({})).await;
    let body: String = sqlx::query_scalar("SELECT body FROM outbox WHERE body LIKE 'گزارش صبح%'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(body.contains("۱ کار امروز، ۱ عقب‌افتاده"), "{body}");
    assert!(!body.contains("مریم"), "{body}");
}

/// A rule's task never copies the person: once the request is erased, the
/// task is closed and holds neither their name nor their number.
#[tokio::test]
async fn the_closed_task_of_an_erased_request_keeps_no_name_or_number() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    lead(&state, "l1", "new").await;
    run(&state, "work.rules", json!({})).await;
    sqlx::query("DELETE FROM leads_lead WHERE id = 'l1'")
        .execute(&state.pool)
        .await
        .unwrap();
    run(&state, "work.rules", json!({})).await;
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT data, search_key FROM work_work_task")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_ne!(tasks(&state).await[0].1, "open");
    let whole = format!("{}{}", rows[0].0, rows[0].1);
    assert!(
        !whole.contains("مریم") && !whole.contains("9123456789"),
        "{whole}"
    );
}

// What the answers are where a module is off, a draft waits, or time has
// passed. Held for the rules' move into the `work` module.

async fn enable(state: &AppState, module: &str, enabled: bool) {
    let input = json!({"module": module, "enabled": enabled});
    run(state, "modules.set_enabled", input).await;
}

async fn states(state: &AppState) -> Vec<String> {
    tasks(state).await.into_iter().map(|(_, s)| s).collect()
}

async fn changed(state: &AppState, at: &str) -> Value {
    run_at(state, at, "work.rules", json!({})).await["changed"].clone()
}

/// With the tasks off the job is refused and ends "skipped": no failure to
/// the job list, and nothing for `karb status` to report.
#[tokio::test]
async fn with_work_off_the_job_is_skipped_and_is_no_failure() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    lead(&state, "l1", "new").await;
    enable(&state, "work", false).await;
    state.jobs.sync().await.unwrap();
    state.jobs.run_due().await.unwrap();
    let ended: (String, i64) =
        sqlx::query_as("SELECT last_outcome, failures FROM job_state WHERE name = 'work.rules'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(ended, ("skipped".to_owned(), 0));
    assert!(tasks(&state).await.is_empty());
    let report = status::collect(&state.pool, &state.config, None, Utc::now()).await;
    let jobs = report.items.iter().find(|i| i.name == "jobs").unwrap();
    assert_eq!(jobs.level, status::Level::Healthy, "{}", jobs.detail);
    assert!(!report.to_string().contains("work.rules"), "{report}");
}

/// Skipped means untouched: not made, and not closed either.
#[tokio::test]
async fn a_rule_is_skipped_while_the_module_it_reads_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    row(
        &state,
        "appointments_provider",
        "p1",
        json!({"name": "دکتر"}),
    )
    .await;
    lead(&state, "l1", "new").await;
    booking(&state, "b1", "booked").await;
    assert_eq!(changed(&state, EIGHT).await, 2);
    lead(&state, "l1", "contacted").await;
    lead(&state, "l2", "new").await;
    booking(&state, "b1", "confirmed").await;
    for module in ["leads", "appointments"] {
        enable(&state, module, false).await;
    }
    assert_eq!(changed(&state, EIGHT).await, 0);
    assert_eq!(states(&state).await, ["open", "open"]);
    for module in ["leads", "appointments"] {
        enable(&state, module, true).await;
    }
    assert_eq!(changed(&state, EIGHT).await, 3);
    assert_eq!(states(&state).await, ["done", "done", "open"]);
}

#[tokio::test]
async fn a_waiting_draft_is_said_in_the_title_while_it_waits() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    // A request's id is a UUID, and a draft waits until its end has passed, by
    // the site's own clock: the end is far off.
    let id = "01900000-0000-7000-8000-000000000001";
    lead(&state, id, "new").await;
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, input, content_hash, provenance,
             effect_key, proposed_by, created_at, expires_at)
         VALUES ('p1', 'test', 'k', 'lead.followup.send', json_object('id', ?2), 'h', 'internal',
             'e', 'test', ?1, ?3)",
    )
    .bind(to_db(EIGHT.parse::<DateTime<Utc>>().unwrap()))
    .bind(id)
    .bind(to_db(
        "2099-01-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap(),
    ))
    .execute(&state.pool)
    .await
    .unwrap();
    assert_eq!(changed(&state, EIGHT).await, 1);
    assert_eq!(
        tasks(&state).await[0].0,
        "تماس با درخواست تازه — پیش‌نویس پیام در صندوق منتظر است"
    );
    sqlx::query("UPDATE proposal SET status = 'rejected'")
        .execute(&state.pool)
        .await
        .unwrap();
    assert_eq!(changed(&state, EIGHT).await, 1);
    assert_eq!(tasks(&state).await[0].0, "تماس با درخواست تازه");
    // A request that is gone is dropped, not done.
    sqlx::query("DELETE FROM leads_lead")
        .execute(&state.pool)
        .await
        .unwrap();
    assert_eq!(changed(&state, EIGHT).await, 1);
    assert_eq!(states(&state).await, ["dropped"]);
}

/// A drafted follow-up whose time to be approved has passed waits for nobody:
/// the task does not say that a draft is in the inbox.
#[tokio::test]
async fn an_expired_draft_is_not_said_to_wait() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    let id = "01900000-0000-7000-8000-000000000001";
    lead(&state, id, "new").await;
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, input, content_hash, provenance,
             effect_key, proposed_by, created_at, expires_at)
         VALUES ('p1', 'test', 'k', 'lead.followup.send', json_object('id', ?1), 'h', 'internal',
             'e', 'test', ?2, ?2)",
    )
    .bind(id)
    .bind(to_db(
        "2000-01-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap(),
    ))
    .execute(&state.pool)
    .await
    .unwrap();
    assert_eq!(changed(&state, EIGHT).await, 1);
    assert_eq!(tasks(&state).await[0].0, "تماس با درخواست تازه");
}

/// A stored value that is not JSON, or of the wrong shape, is not "off": the
/// job fails, makes nothing, and a run by hand says which group.
#[tokio::test]
async fn a_stored_rule_that_does_not_read_fails_the_job() {
    for stored in ["{", r#"{"new_request": "yes"}"#] {
        let dir = tempfile::tempdir().unwrap();
        let state = site(dir.path()).await;
        switch_on(&state).await;
        lead(&state, "l1", "new").await;
        sqlx::query(r#"UPDATE settings SET value = ?1 WHERE "group" = 'task_rules'"#)
            .bind(stored)
            .execute(&state.pool)
            .await
            .unwrap();
        state.jobs.sync().await.unwrap();
        state.jobs.run_due().await.unwrap();
        let ended: (String, i64) = sqlx::query_as(
            "SELECT last_outcome, failures FROM job_state WHERE name = 'work.rules'",
        )
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert_eq!(ended, ("internal".to_owned(), 1), "{stored}");
        assert!(tasks(&state).await.is_empty(), "{stored}");
        let ctx = Ctx {
            lang: None,
            actor: Actor::job(&["work:system"]),
            clock: state.clock.clone(),
            ids: state.ids.clone(),
            cause: None,
        };
        let refused = state.commands.run(&ctx, "work.rules", json!({})).await;
        let refused = refused.unwrap_err().to_string();
        assert!(refused.contains("task_rules"), "{refused}");
    }
}

/// Seven days back and no further; a day that has come is dropped.
#[tokio::test]
async fn old_requests_make_nothing_and_a_past_day_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    lead(&state, "old", "new").await;
    sqlx::query("UPDATE leads_lead SET created_at = ?")
        .bind(to_db(
            "2026-12-16T04:29:00Z".parse::<DateTime<Utc>>().unwrap(),
        ))
        .execute(&state.pool)
        .await
        .unwrap();
    assert_eq!(changed(&state, EIGHT).await, 0);
    row(
        &state,
        "appointments_provider",
        "p1",
        json!({"name": "دکتر"}),
    )
    .await;
    booking(&state, "b1", "pending_approval").await;
    assert_eq!(changed(&state, EIGHT).await, 1);
    assert_eq!(changed(&state, "2026-12-24T04:30:00Z").await, 1);
    assert_eq!(states(&state).await, ["dropped"]);
}

/// The rules' round on a site where one row holds something odd: how it ended.
async fn round(state: &AppState) -> Result<Value, String> {
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&["work:system"]),
        clock: Arc::new(FixedClock(EIGHT.parse::<DateTime<Utc>>().unwrap())),
        ids: state.ids.clone(),
        cause: None,
    };
    let out = state.commands.run(&ctx, "work.rules", json!({})).await;
    out.map_err(|e| format!("{e:?}"))
}

/// A booking counts only with its provider.
async fn doctor(state: &AppState) {
    let data = json!({"name": "دکتر"});
    row(state, "appointments_provider", "p1", data).await;
}

/// The state of the task with this key.
async fn by_key(state: &AppState, key: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT json_extract(data, '$.state') FROM work_work_task
         WHERE json_extract(data, '$.key') = ?",
    )
    .bind(key)
    .fetch_optional(&state.pool)
    .await
    .unwrap()
}

/// One odd request or task before the sound ones: these get their tasks made
/// and closed all the same, and the bookings' rule has its turn.
#[tokio::test]
async fn an_odd_request_or_task_takes_nobody_elses_task() {
    let unreadable = "UPDATE leads_lead SET data = 'null' WHERE id = 'a-odd'";
    let of_the_task = "WHERE json_extract(data, '$.about_id') = 'a-odd'";
    let kind =
        format!("UPDATE work_work_task SET data = json_set(data, '$.kind', 'x') {of_the_task}");
    let title =
        format!("UPDATE work_work_task SET data = json_set(data, '$.title', 5) {of_the_task}");
    let due =
        format!("UPDATE work_work_task SET data = json_set(data, '$.due', 'soon') {of_the_task}");
    // What is spoiled, and whether it is so before the first round.
    for (what, sql, first) in [
        ("the request, before its task", unreadable, true),
        ("the request, after its task", unreadable, false),
        ("the task's kind", kind.as_str(), false),
        ("the task's title", title.as_str(), false),
        ("the task's day", due.as_str(), false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let state = site(dir.path()).await;
        switch_on(&state).await;
        for id in ["a-odd", "b-answered", "c-new"] {
            lead(&state, id, "new").await;
        }
        let spoil = async || {
            let done = sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
                .execute(&state.pool)
                .await;
            assert_eq!(done.unwrap().rows_affected(), 1, "{what}");
        };
        if first {
            spoil().await;
        }
        let made = round(&state).await;
        assert!(made.is_ok(), "{what}: {made:?}");
        assert_eq!(
            by_key(&state, "request:c-new").await.as_deref(),
            Some("open"),
            "{what}"
        );
        if !first {
            lead(&state, "a-odd", "contacted").await;
            spoil().await;
        }
        lead(&state, "b-answered", "contacted").await;
        lead(&state, "d-late", "new").await;
        doctor(&state).await;
        booking(&state, "b1", "booked").await;
        let out = round(&state).await;
        for (key, state_now) in [
            ("request:b-answered", "done"),
            ("request:c-new", "open"),
            ("request:d-late", "open"),
            ("bookings:2026-12-24", "open"),
        ] {
            assert_eq!(
                by_key(&state, key).await.as_deref(),
                Some(state_now),
                "{what}: {key}, {out:?}"
            );
        }
        let out = out.unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(
            out["skipped"].as_u64().is_some_and(|n| n > 0),
            "{what}: {out}"
        );
    }
}

/// The only request there is can't be read: the bookings' rule is done, and
/// then the job has failed, with the rule's name and no word of the row's.
#[tokio::test]
async fn a_rule_of_which_no_row_went_fails_the_job_after_the_other() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    lead(&state, "a-odd", "new").await;
    let sql = "UPDATE leads_lead SET data = 'null'";
    sqlx::query(sql).execute(&state.pool).await.unwrap();
    doctor(&state).await;
    booking(&state, "b1", "booked").await;
    let failed = round(&state).await.unwrap_err();
    assert!(failed.contains("new_request"), "{failed}");
    assert_eq!(
        by_key(&state, "bookings:2026-12-24").await.as_deref(),
        Some("open")
    );
}

/// The database's own error is no odd row: the round stops.
#[tokio::test]
async fn the_databases_error_stops_the_rules() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    for id in ["a", "b"] {
        lead(&state, id, "new").await;
    }
    sqlx::query(
        "CREATE TRIGGER full BEFORE INSERT ON work_work_task
         WHEN json_extract(NEW.data, '$.about_id') = 'a'
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let failed = round(&state).await.unwrap_err();
    assert!(failed.contains("disk full"), "{failed}");
    assert_eq!(by_key(&state, "request:b").await, None);
}
