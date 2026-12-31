//! The task rules (`karb_server::work_rules`): off until switched on, one task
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
use serde_json::{Value, json};
use std::sync::Arc;

/// 08:00 on 2026-12-23 in Tehran.
const EIGHT: &str = "2026-12-23T04:30:00Z";

async fn run(state: &AppState, command: &str, input: Value) -> Value {
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: Arc::new(FixedClock(EIGHT.parse::<DateTime<Utc>>().unwrap())),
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

/// The title says that a drafted message waits, as long as the inbox shows it:
/// not once it is decided, and not once its time is over.
#[tokio::test]
async fn a_draft_is_in_the_title_while_the_inbox_shows_it() {
    const LEAD: &str = "00000000-0000-7000-8000-000000000001";
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state).await;
    lead(&state, LEAD, "new").await;
    let draft = "INSERT INTO proposal (id, origin, key, command, input, content_hash, provenance,
             effect_key, proposed_by, created_at, expires_at)
         VALUES ('p1', 'test', 'k', 'lead.followup.send', ?1, 'h', 'internal', 'e', 'test',
             '2026-12-22T04:00:00.000Z', '2099-01-01T00:00:00.000Z')";
    let draft = sqlx::query(draft).bind(json!({"id": LEAD}).to_string());
    draft.execute(&state.pool).await.unwrap();
    let plain = "تماس با درخواست تازه";
    let waits = "تماس با درخواست تازه — پیش‌نویس پیام در صندوق منتظر است";
    for (change, title) in [
        ("status = 'pending'", waits),
        ("status = 'rejected'", plain),
        ("status = 'pending'", waits),
        ("expires_at = '2026-12-22T05:00:00.000Z'", plain),
    ] {
        let sql = format!("UPDATE proposal SET {change}");
        let sql = sqlx::query(sqlx::AssertSqlSafe(sql));
        sql.execute(&state.pool).await.unwrap();
        run(&state, "work.rules", json!({})).await;
        assert_eq!(tasks(&state).await, [(title.into(), "open".into())]);
    }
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
