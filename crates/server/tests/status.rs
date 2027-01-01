//! `karb status` (#58): full detail from the database, read-only, with
//! an overall level and exit codes 0 healthy / 1 degraded / 2 critical.

use assert_cmd::Command;
use karb_core::{capability::Capabilities, clock, config::Config, module::Module};
use karb_server::app::{AppState, build_state};
use karb_server::health;
use karb_site::SiteModule;
use std::path::{Path, PathBuf};

fn write_config(dir: &Path) -> PathBuf {
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.join("data")
        ),
    )
    .unwrap();
    path
}

/// A site as a running server leaves it: migrated, heartbeat fresh.
async fn site(dir: &Path) -> (PathBuf, AppState) {
    let cfg = write_config(dir);
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = build_state(
        Config::load(&cfg).unwrap(),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    assert!(health::write_probe(&state).await);
    (cfg, state)
}

fn status(cfg: &Path) -> (i32, String) {
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["status", "--config"])
        .arg(cfg)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

fn minutes_ago(m: i64) -> String {
    clock::to_db(clock::now_utc() - chrono::Duration::minutes(m))
}

#[tokio::test]
async fn a_fresh_site_is_healthy() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _state) = site(dir.path()).await;
    let (code, out) = status(&cfg);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("overall    healthy"), "{out}");
    assert!(out.contains("messenger: none; ai: none"), "{out}");
}

/// #321: requests arrive, the Notifications page is empty.
#[tokio::test]
async fn requests_with_no_alert_target_are_degraded() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    let (_, out) = status(&cfg);
    assert!(out.contains("no module takes visitor requests"), "{out}");

    sqlx::query(
        "INSERT INTO site_modules (module, enabled, updated_at) VALUES ('leads', 1, ?)
         ON CONFLICT(module) DO UPDATE SET enabled = 1",
    )
    .bind(minutes_ago(0))
    .execute(&state.pool)
    .await
    .unwrap();
    let (code, out) = status(&cfg);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("nobody is alerted"), "{out}");
    assert!(out.contains("/settings/notify"), "{out}");

    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (code, out) = status(&cfg);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("owner target: bale"), "{out}");
    assert!(!out.contains("777"), "the chat id is personal: {out}");
}

#[tokio::test]
async fn a_terminal_outbox_failure_is_degraded_not_critical() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
         VALUES ('f', 'bale', '1', '', 'failed', '{}', '{}')",
        minutes_ago(3),
        minutes_ago(30)
    )))
    .execute(&state.pool)
    .await
    .unwrap();
    let (code, out) = status(&cfg);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("1 failed in 24 h"), "{out}");
    assert!(out.contains("1 failed in all"), "{out}");
    assert!(out.contains("overall    degraded"), "{out}");
}

/// H0-9 (K7): an old terminal failure no longer degrades the site, but it
/// stays counted until someone retries it.
#[tokio::test]
async fn an_old_terminal_failure_stays_counted() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
         VALUES ('f', 'bale', '1', '', 'failed', '{}', '{}')",
        minutes_ago(3 * 24 * 60),
        minutes_ago(3 * 24 * 60)
    )))
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, out) = status(&cfg);
    assert!(out.contains("0 failed in 24 h, 1 failed in all"), "{out}");
    assert!(out.contains("outbox.retry"), "{out}");
}

async fn failed_job(state: &AppState, id: &str, command: &str, finished: String) {
    sqlx::query(
        "INSERT INTO job_once (id, module, key, command, input, perms, lane, status, run_at,
                               attempts, max_attempts, created_at, finished_at)
         VALUES (?1, 'leads', ?2, ?3, '{\"id\":\"rec-777\"}', '[]', 'default', 'failed', ?4,
                 5, 5, ?4, ?4)",
    )
    .bind(id)
    .bind(format!("rec-777:{id}"))
    .bind(command)
    .bind(finished)
    .execute(&state.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn failed_run_once_jobs_are_counted_by_command() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    let (_, out) = status(&cfg);
    assert!(
        out.contains("0 failed in 24 h, 0 failed in 30 days"),
        "{out}"
    );

    failed_job(&state, "j1", "leads.follow_up", minutes_ago(3 * 24 * 60)).await;
    let (code, out) = status(&cfg);
    assert_eq!(code, 0, "an old failure stays counted: {out}");
    assert!(
        out.contains("0 failed in 24 h, 1 failed in 30 days (leads.follow_up 1)"),
        "{out}"
    );

    failed_job(&state, "j2", "leads.follow_up", minutes_ago(3)).await;
    failed_job(&state, "j3", "inbound.process", minutes_ago(3)).await;
    let (code, out) = status(&cfg);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(
            "2 failed in 24 h, 3 failed in 30 days (inbound.process 1, leads.follow_up 2)"
        ),
        "{out}"
    );
    assert!(
        !out.contains("rec-777"),
        "a key or input holds a record: {out}"
    );
}

#[tokio::test]
async fn an_unknown_stored_country_is_said_without_its_value() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    let (_, out) = status(&cfg);
    assert!(!out.contains("stored country"), "{out}");

    for stored in [r#"{"code":"XQ","sms":true}"#, "not json XQ"] {
        sqlx::query(
            r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES ('country', ?, 1)"#,
        )
        .bind(stored)
        .execute(&state.pool)
        .await
        .unwrap();
        let (code, out) = status(&cfg);
        assert_eq!(code, 1, "{stored}: {out}");
        assert!(out.contains("the stored country cannot be read"), "{out}");
        assert!(!out.contains("XQ"), "{out}");
    }
}

#[tokio::test]
async fn a_stale_heartbeat_is_critical() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, state) = site(dir.path()).await;
    sqlx::query("UPDATE heartbeat SET at = ?")
        .bind(minutes_ago(5))
        .execute(&state.pool)
        .await
        .unwrap();
    let (code, out) = status(&cfg);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("overall    critical"), "{out}");
}

#[test]
fn a_missing_database_is_critical_and_not_created() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let (code, out) = status(&cfg);
    assert_eq!(code, 2, "{out}");
    assert!(!dir.path().join("data/karb.db").exists());
}

#[tokio::test]
async fn backup_age_is_reported_when_the_dir_is_given() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _state) = site(dir.path()).await;
    let backups = dir.path().join("backups");
    std::fs::create_dir_all(&backups).unwrap();
    let run = || {
        let out = Command::cargo_bin("karb")
            .unwrap()
            .args(["status", "--config"])
            .arg(&cfg)
            .arg("--backup-dir")
            .arg(&backups)
            .output()
            .unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
        )
    };
    let (code, out) = run();
    assert_eq!(code, 1, "no backup yet: {out}");
    assert!(out.contains("no backup found"), "{out}");

    let name = format!("karb-{}.db", chrono::Utc::now().format("%Y%m%dT%H%M%SZ"));
    std::fs::write(backups.join(name), b"").unwrap();
    let (code, out) = run();
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("latest taken 0 h ago"), "{out}");
}

fn status_env(cfg: &Path, creds: Option<&Path>) -> (i32, String) {
    let mut cmd = Command::cargo_bin("karb").unwrap();
    cmd.args(["status", "--config"]).arg(cfg);
    match creds {
        Some(d) => cmd.env("CREDENTIALS_DIRECTORY", d),
        None => cmd.env_remove("CREDENTIALS_DIRECTORY"),
    };
    let out = cmd.output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap(),
    )
}

/// #128: a provider key file the site cannot read is reported by path and
/// reason, never by content; a bare name resolves into the site's key
/// directory, or into `$CREDENTIALS_DIRECTORY` under systemd.
#[tokio::test]
async fn an_unreadable_key_file_is_degraded_and_never_printed() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _state) = site(dir.path()).await;
    let mut text = std::fs::read_to_string(&cfg).unwrap();
    text.push_str("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"kavenegar.key\"\n");
    std::fs::write(&cfg, text).unwrap();

    let (code, out) = status_env(&cfg, None);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("keys"), "{out}");
    assert!(out.contains("site.d/kavenegar.key unreadable"), "{out}");

    let keys = dir.path().join("site.d");
    std::fs::create_dir(&keys).unwrap();
    std::fs::write(keys.join("kavenegar.key"), "\n").unwrap();
    let (code, out) = status_env(&cfg, None);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("kavenegar.key is empty"), "{out}");

    std::fs::write(keys.join("kavenegar.key"), "SECRETKEY\n").unwrap();
    let (code, out) = status_env(&cfg, None);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("1 readable"), "{out}");
    assert!(!out.contains("SECRETKEY"), "{out}");

    // Under systemd the same name is the `keys_` credential.
    let creds = dir.path().join("creds");
    std::fs::create_dir(&creds).unwrap();
    let (code, out) = status_env(&cfg, Some(&creds));
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("creds/keys_kavenegar.key unreadable"), "{out}");
    std::fs::write(creds.join("keys_kavenegar.key"), "SECRETKEY\n").unwrap();
    let (code, out) = status_env(&cfg, Some(&creds));
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("SECRETKEY"), "{out}");
}
