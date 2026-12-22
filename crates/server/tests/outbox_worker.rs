//! The outbox worker delivers every channel the site can send on. A site
//! with SMS and no Bale (karbaft.ir on 2026-12-14) queued its owner alerts
//! and never sent them, because the worker started only with a messenger.
//! Since #702 the worker is the kernel's `outbox.send` job.

use karb_core::capability::{Capabilities, FakeSms};
use karb_core::config::Config;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_app_with};
use std::sync::Arc;
use std::time::Duration;

async fn boot(dir: &std::path::Path, caps: Capabilities) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(Config::minimal(dir), modules, caps)
        .await
        .unwrap();
    state
}

async fn queue_sms(state: &AppState, to: &str) {
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at)
         VALUES ('t1', 'sms', ?, 'درخواست تازه', 'pending', 0,
                 '2000-01-01T00:00:00.000Z', '2000-01-01T00:00:00.000Z')",
    )
    .bind(to)
    .execute(&state.pool)
    .await
    .unwrap();
}

async fn has_outbox_job(state: &AppState) -> bool {
    state
        .jobs
        .states()
        .await
        .unwrap()
        .iter()
        .any(|j| j.name == "outbox.send")
}

async fn status(state: &AppState) -> String {
    sqlx::query_scalar("SELECT status FROM outbox WHERE id = 't1'")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn an_sms_only_site_starts_the_outbox_worker() {
    let dir = tempfile::tempdir().unwrap();
    let caps = Capabilities::default().with_sms(Arc::new(FakeSms::default()));
    let state = boot(dir.path(), caps).await;
    assert!(has_outbox_job(&state).await);
}

#[tokio::test]
async fn an_sms_only_site_delivers_a_queued_sms() {
    let dir = tempfile::tempdir().unwrap();
    let sms = Arc::new(FakeSms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let state = boot(dir.path(), caps).await;
    queue_sms(&state, "09121234567").await;
    for _ in 0..80 {
        if status(&state).await == "sent" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(status(&state).await, "sent");
    assert_eq!(sms.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_site_with_no_channel_starts_no_worker() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(dir.path(), Capabilities::default()).await;
    assert!(!has_outbox_job(&state).await);
}
