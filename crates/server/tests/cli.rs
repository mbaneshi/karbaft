use assert_cmd::Command;
use ground_core::{auth, config::Config};
use ground_server::app::build_app;
use std::path::{Path, PathBuf};

fn write_config(dir: &Path) -> PathBuf {
    let data = dir.join("data");
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            data
        ),
    )
    .unwrap();
    path
}

fn ground() -> Command {
    Command::cargo_bin("ground").unwrap()
}

#[tokio::test]
async fn migrate_then_user_add_then_login() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());

    ground()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();

    ground()
        .args(["user", "add", "--config"])
        .arg(&cfg)
        .args(["--username", "admin", "--role", "admin"])
        .write_stdin("pw-123456\n")
        .assert()
        .success();

    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let token = auth::login(&state.pool, "admin", "pw-123456").await;
    assert!(token.is_ok(), "login after CLI user add should succeed");
}

#[test]
fn user_add_rejects_empty_password() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    ground()
        .args(["user", "add", "--config"])
        .arg(&cfg)
        .args(["--username", "admin", "--role", "admin"])
        .write_stdin("\n")
        .assert()
        .failure();
}

#[test]
fn serve_refuses_missing_config() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope.toml");
    let out = ground()
        .args(["serve", "--config"])
        .arg(&missing)
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(&missing.display().to_string()),
        "stderr should name the missing path, got: {stderr}"
    );
}

#[test]
fn audit_verify_reports_ok() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    ground()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    ground()
        .args(["audit", "verify", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("ok: 0 events\n");
}
