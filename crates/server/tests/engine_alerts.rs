//! Where the engine's alerts go, on a whole site (`karb_engine::OwnerAlertSink`).

use karb_core::capability::Capabilities;
use karb_core::config::Config;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_engine::{Alert, AlertSink, BudgetScope, OwnerAlertSink};
use karb_server::app::{AppState, build_state};

const OWNER_EVENT: &str = "engine_alert.sent";
const PROVIDER_EVENT: &str = "engine_alert.provider";

async fn site(dir: &std::path::Path, channel: bool) -> (AppState, OwnerAlertSink) {
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = build_state(Config::minimal(dir), modules, Capabilities::default())
        .await
        .unwrap();
    if channel {
        set_channel(&state).await;
    }
    let sink = OwnerAlertSink::new(state.pool.clone(), state.clock.clone(), state.ids.clone());
    (state, sink)
}

async fn set_channel(state: &AppState) {
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
}

async fn owner_messages(state: &AppState) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT body FROM outbox WHERE channel = 'bale' AND recipient = '777' ORDER BY rowid",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap()
}

async fn events(state: &AppState, event: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = ?")
        .bind(event)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

fn short() -> Alert {
    Alert::WalletShort {
        needed_rial: 50_000,
        available_rial: 100,
    }
}

#[tokio::test]
async fn an_alert_is_queued_to_the_owner() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), true).await;
    sink.send(short()).await;
    let msgs = owner_messages(&state).await;
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("کیف پول"), "{}", msgs[0]);
    assert!(msgs[0].contains("100"), "{}", msgs[0]);
}

#[tokio::test]
async fn the_same_alert_is_sent_once_a_day() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), true).await;
    sink.send(short()).await;
    sink.send(short()).await;
    assert_eq!(owner_messages(&state).await.len(), 1);
}

#[tokio::test]
async fn different_thresholds_are_different_alerts() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), true).await;
    for percent in [80, 100] {
        sink.send(Alert::Budget {
            scope: BudgetScope::GlobalDay,
            percent,
        })
        .await;
    }
    assert_eq!(owner_messages(&state).await.len(), 2);
}

#[tokio::test]
async fn provider_alerts_never_reach_the_owner() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), true).await;
    let down = Alert::BreakerOpen {
        provider: "avalai".into(),
    };
    sink.send(down.clone()).await;
    sink.send(Alert::BalanceRunway { days: 2.5 }).await;
    sink.send(down).await;
    assert!(owner_messages(&state).await.is_empty());
    assert_eq!(events(&state, PROVIDER_EVENT).await, 2);
    assert_eq!(events(&state, OWNER_EVENT).await, 0);
}

#[tokio::test]
async fn budget_alerts_of_different_roles_are_both_sent() {
    // The budget guard already dedupes by window, role and threshold;
    // the sink must not collapse two roles (or two days) into one.
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), true).await;
    let a = Alert::Budget {
        scope: BudgetScope::RoleDay,
        percent: 80,
    };
    sink.send(a.clone()).await;
    sink.send(a).await;
    assert_eq!(owner_messages(&state).await.len(), 2);
}

#[tokio::test]
async fn send_says_whether_anyone_was_told() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), false).await;
    assert!(!sink.send(short()).await, "no channel: nobody was told");
    set_channel(&state).await;
    assert!(sink.send(short()).await);
    assert!(sink.send(short()).await, "already recorded counts as done");
}

#[tokio::test]
async fn no_channel_means_nothing_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let (state, sink) = site(dir.path(), false).await;
    sink.send(short()).await;
    assert!(owner_messages(&state).await.is_empty());
    assert_eq!(events(&state, OWNER_EVENT).await, 0);
    set_channel(&state).await;
    sink.send(short()).await;
    assert_eq!(owner_messages(&state).await.len(), 1);
}
