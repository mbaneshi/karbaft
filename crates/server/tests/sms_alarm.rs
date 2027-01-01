//! #318: the silent-gateway alarm. A phone gateway that starts failing is
//! recorded (an audited event), the owner is told once, and once again when
//! it recovers; `karb status` has an `sms` line that lists the providers in
//! failover order and says since when smsgate has been failing.

use chrono::{DateTime, Duration, Utc};
use karb_core::{
    auth::Actor, capability::Capabilities, config::Config, ctx::Ctx, module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_state};
use karb_server::sms_alarm::{self, Observation};
use karb_server::status::{self, Level};
use std::path::Path;

fn config(dir: &Path) -> Config {
    std::fs::write(dir.join("sg.key"), "pw\n").unwrap();
    std::fs::write(dir.join("kv.key"), "key\n").unwrap();
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n\
             [[sms]]\nprovider = \"smsgate\"\nkey_file = {:?}\napi_base = \"http://192.0.2.1:8080\"\nuser = \"u\"\n\
             [[sms]]\nprovider = \"kavenegar\"\nkey_file = {:?}\n",
            dir.join("data"),
            dir.join("sg.key"),
            dir.join("kv.key"),
        ),
    )
    .unwrap();
    Config::load(&path).unwrap()
}

async fn site(dir: &Path) -> AppState {
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = build_state(config(dir), modules, Capabilities::default())
        .await
        .unwrap();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
    state
}

fn ctx(state: &AppState) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

async fn owner_messages(state: &AppState) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT body FROM outbox WHERE channel = 'bale' AND recipient = '777' ORDER BY rowid",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap()
}

async fn events(state: &AppState) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'sms_gateway' AND entity_id = 'smsgate' ORDER BY seq",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap()
}

async fn sms_line(state: &AppState, now: DateTime<Utc>) -> (Level, String) {
    let r = status::collect(&state.pool, &state.config, None, now).await;
    let i = r
        .items
        .iter()
        .find(|i| i.name == "sms")
        .expect("an sms line");
    (i.level, i.detail.clone())
}

fn obs(failing_since: Option<DateTime<Utc>>, last_ok: Option<DateTime<Utc>>) -> Observation {
    Observation {
        failing_since,
        last_ok,
    }
}

#[tokio::test]
async fn failing_is_recorded_alerted_once_and_recovery_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    let t0 = Utc::now() - Duration::minutes(30);

    // healthy: nothing recorded, the line lists the failover order
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(None, None))
        .await
        .unwrap();
    assert!(events(&state).await.is_empty());
    let (level, line) = sms_line(&state, Utc::now()).await;
    assert_eq!(level, Level::Healthy, "{line}");
    assert!(line.contains("smsgate, kavenegar"), "{line}");

    // starts failing: one event, one owner alert, status degraded
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(Some(t0), None))
        .await
        .unwrap();
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(Some(t0), None))
        .await
        .unwrap();
    assert_eq!(events(&state).await, ["sms_gateway.failing"]);
    let alerts = owner_messages(&state).await;
    assert_eq!(alerts.len(), 1, "{alerts:?}");
    assert!(alerts[0].contains("smsgate"), "{alerts:?}");
    let (level, line) = sms_line(&state, Utc::now()).await;
    assert_eq!(level, Level::Degraded, "{line}");
    assert!(line.contains("smsgate failing since"), "{line}");

    // a restart forgets the in-memory state: no send yet, so no recovery
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(None, None))
        .await
        .unwrap();
    assert_eq!(events(&state).await.len(), 1);
    // a success older than the failure is not a recovery either
    sms_alarm::observe(
        &state.pool,
        &ctx(&state),
        "smsgate",
        obs(None, Some(t0 - Duration::minutes(1))),
    )
    .await
    .unwrap();
    assert_eq!(events(&state).await.len(), 1);

    // a send succeeded after the failure: recovered, said once
    let ok = Some(t0 + Duration::minutes(20));
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(None, ok))
        .await
        .unwrap();
    sms_alarm::observe(&state.pool, &ctx(&state), "smsgate", obs(None, ok))
        .await
        .unwrap();
    assert_eq!(
        events(&state).await,
        ["sms_gateway.failing", "sms_gateway.recovered"]
    );
    assert_eq!(owner_messages(&state).await.len(), 2);
    let (level, line) = sms_line(&state, Utc::now()).await;
    assert_eq!(level, Level::Healthy, "{line}");
    assert!(!line.contains("failing"), "{line}");

    // and a new failure is a new alarm
    sms_alarm::observe(
        &state.pool,
        &ctx(&state),
        "smsgate",
        obs(Some(Utc::now()), ok),
    )
    .await
    .unwrap();
    assert_eq!(events(&state).await.len(), 3);
    assert_eq!(owner_messages(&state).await.len(), 3);
}

#[tokio::test]
async fn no_sms_provider_says_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.path().join("data")
        ),
    )
    .unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = build_state(
        Config::load(&path).unwrap(),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let (level, line) = sms_line(&state, Utc::now()).await;
    assert_eq!(level, Level::Healthy);
    assert_eq!(line, "none");
}

#[tokio::test]
async fn the_alerts_line_reads_a_row_with_a_key_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = karb_server::app::build_app(Config::minimal(dir.path()))
        .await
        .unwrap();
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('notify', ?, 1)"#)
        .bind(r#"{"bale_chat_id": "1", "later": "x"}"#)
        .execute(&state.pool)
        .await
        .unwrap();
    assert!(status::alerts(&state.pool, &state.config).await.is_ok());
}
