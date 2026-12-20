//! The jobs dispatcher at boot: the server holds a `Jobs` value and one
//! supervised task named `jobs` drives it.

use karb_core::config::Config;
use karb_server::app::build_app;

#[tokio::test]
async fn the_server_boots_with_the_declared_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    assert!(state.jobs.states().await.is_ok());
}

#[tokio::test]
async fn readyz_lists_the_jobs_task() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    assert!(state.tasks.is_started("jobs"));
}
