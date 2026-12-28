//! The owner's brief says the same words for the same data, byte for byte,
//! whichever way the server learns what waits (the owner-work hook). The
//! expected text was recorded from the code before the hook
//! (`OWNER_WORK_RECORD=1` writes it again).
#![cfg(all(
    feature = "leads",
    feature = "shop",
    feature = "appointments",
    feature = "work"
))]

use chrono::{DateTime, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{Capabilities, FakeMessenger, FakeSms};
use karb_core::clock::{FixedClock, to_db};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_state};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

/// 08:00 on 2026-12-23 in Tehran (UTC+3:30).
const EIGHT: &str = "2026-12-23T04:30:00Z";
const NAME: &str = "مریم رضایی";
const PHONE: &str = "09123456789";

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/owner_work_brief.txt")
}

fn time(t: &str) -> DateTime<Utc> {
    t.parse().unwrap()
}

fn at(now: &str) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: Arc::new(FixedClock(time(now))),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    }
}

async fn boot(dir: &std::path::Path) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default()
        .with_messenger(Arc::new(FakeMessenger::default()))
        .with_sms(Arc::new(FakeSms::default()));
    build_state(Config::minimal(dir), modules, caps)
        .await
        .unwrap()
}

async fn run(state: &AppState, command: &str, input: Value) -> Value {
    state
        .commands
        .run(&at(EIGHT), command, input)
        .await
        .unwrap()
}

async fn row(state: &AppState, table: &str, id: &str, data: Value, created: &str) {
    let sql = format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', ?, ?)"
    );
    let created = to_db(time(created));
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data.to_string())
        .bind(&created)
        .bind(&created)
        .execute(&state.pool)
        .await
        .unwrap();
}

/// Invented work of every kind the brief counts, with names and numbers in
/// the rows so that the brief can be seen to leave them out.
async fn work(state: &AppState) {
    row(
        state,
        "appointments_provider",
        "p1",
        json!({"name": "دکتر", "active": true}),
        "2026-12-01T04:00:00Z",
    )
    .await;
    for (id, status, created) in [
        ("l1", "new", "2026-12-21T04:00:00Z"),
        ("l2", "new", "2026-12-23T01:00:00Z"),
        ("l3", "answered", "2026-12-20T04:00:00Z"),
    ] {
        row(
            state,
            "leads_lead",
            id,
            json!({"name": NAME, "phone": PHONE, "status": status}),
            created,
        )
        .await;
    }
    row(
        state,
        "shop_shop_request",
        "r1",
        json!({"name": NAME, "phone": PHONE, "status": "new"}),
        "2026-12-22T22:00:00Z",
    )
    .await;
    for (id, status, day) in [
        ("b1", "booked", "2026-12-23"),
        ("b2", "confirmed", "2026-12-23"),
        ("b3", "booked", "2026-12-24"),
    ] {
        row(
            state,
            "appointments_booking",
            id,
            json!({"name": NAME, "mobile": PHONE, "status": status, "provider": "p1", "local_date": day}),
            "2026-12-20T04:00:00Z",
        )
        .await;
    }
    for (id, state_, due) in [
        ("t1", "open", "2026-12-23"),
        ("t2", "open", "2026-12-22"),
        ("t3", "open", "2026-12-19"),
        ("t4", "done", "2026-12-23"),
    ] {
        row(
            state,
            "work_work_task",
            id,
            json!({"title": "کار", "state": state_, "due": due}),
            "2026-12-18T04:00:00Z",
        )
        .await;
    }
}

async fn brief(dir: &std::path::Path, channel: Value, shop_off: bool) -> String {
    let state = boot(dir).await;
    run(
        &state,
        "settings.update",
        json!({"group": "notify", "version": 0, "value": channel}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "brief", "version": 0, "value": {"enabled": true, "hour": 8, "quiet_line": false}}),
    )
    .await;
    work(&state).await;
    if shop_off {
        run(
            &state,
            "modules.set_enabled",
            json!({"module": "shop", "enabled": false}),
        )
        .await;
    }
    run(&state, "brief.send", json!({})).await;
    let bodies: Vec<String> =
        sqlx::query_scalar("SELECT body FROM outbox WHERE body LIKE 'گزارش صبح%' ORDER BY rowid")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    assert_eq!(bodies.len(), 1, "{bodies:?}");
    bodies[0].clone()
}

#[tokio::test]
async fn the_brief_says_the_same_words_for_the_same_data() {
    let mut got = String::new();
    for (name, channel, shop_off) in [
        ("bale", json!({"bale_chat_id": "777"}), false),
        ("sms", json!({"sms_phone": PHONE}), false),
        ("bale, shop off", json!({"bale_chat_id": "777"}), true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let text = brief(dir.path(), channel, shop_off).await;
        assert!(
            !text.contains("مریم") && !text.contains("9123456789"),
            "{text}"
        );
        got.push_str(&format!("=== {name}\n{text}\n"));
    }
    if std::env::var_os("OWNER_WORK_RECORD").is_some() {
        std::fs::write(fixture(), &got).unwrap();
    }
    let want = std::fs::read_to_string(fixture()).expect("record the fixture first");
    assert_eq!(got, want);
}

/// Leads and work now answer the setup check too (they register the hook for
/// the brief). Sold on a site's price list, they still need nothing set up:
/// no setup step, and their pages are not closed for it.
#[tokio::test]
async fn selling_leads_or_work_adds_no_setup_step() {
    let dir = tempfile::tempdir().unwrap();
    {
        let pool = karb_core::db::open(dir.path()).await.unwrap();
        let units = ["leads", "work"]
            .into_iter()
            .map(|m| karb_core::wallet::UnitPrice {
                capability: format!("feature:module:{m}"),
                unit: "30d".into(),
                rial_per_unit: 1_000,
            })
            .collect();
        let list = karb_core::wallet::PriceList {
            units,
            ..karb_core::wallet::PriceList::default()
        };
        let ctx = Ctx::system(Actor::system());
        karb_core::wallet::set_prices(&karb_core::wallet::WalletCtx::new(&pool, &ctx), &list)
            .await
            .unwrap();
        pool.close().await;
    }
    let state = boot(dir.path()).await;
    let mut list = state.modules.list();
    karb_server::readiness::describe(&state, &mut list).await;
    for id in ["leads", "work"] {
        let m = list
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == id)
            .unwrap();
        assert!(m.get("setup").is_none(), "{id}: {m}");
    }
}
