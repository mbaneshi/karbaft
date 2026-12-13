//! #188 item 1: a `site` settings change written by another process (such as
//! `karb pack apply`) reaches the running site without a restart.

use karb_core::config::Config;
use karb_server::{app::build_app, live};
use serde_json::json;
use std::time::Duration;

#[tokio::test]
async fn a_change_from_another_process_shows_up_without_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let before = state.live.site().name.clone();

    // The row as another process leaves it: changed and committed, with no
    // event on this process's bus (the bus lives in memory, per process).
    let (mut value, version) = state.settings.get("site").await.unwrap();
    value["name"] = json!("نام تازه");
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('site', ?, ?, 'other-process', '2026-12-13T00:00:00Z')
           ON CONFLICT("group") DO UPDATE SET value = excluded.value,
             version = excluded.version, updated_by = excluded.updated_by,
             updated_at = excluded.updated_at"#,
    )
    .bind(value.to_string())
    .bind(version + 1)
    .execute(&state.pool)
    .await
    .unwrap();

    // The app's own reloader looks every `live::POLL`; a second one with a
    // short period keeps the test quick and exercises the same code.
    live::spawn_reloader(
        &state.tasks,
        state.live.clone(),
        state.settings.clone(),
        &state.bus,
        Duration::from_millis(50),
    );
    for _ in 0..100 {
        if state.live.site().name == "نام تازه" {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!(
        "the running site still shows {:?} (was {before:?})",
        state.live.site().name
    );
}

/// A site must not stay stale for long after `pack apply`.
#[test]
fn the_app_looks_again_at_least_once_a_minute() {
    assert!(live::POLL <= Duration::from_secs(60));
}
