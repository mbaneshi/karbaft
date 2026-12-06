use assert_cmd::Command;
use ground_core::{
    auth::{self, Actor, ActorKind},
    clock::SystemClock,
    config::Config,
    ctx::Ctx,
    db,
    eventlog::{self, NewEvent},
    ids::UuidV7,
};
use ground_server::app::build_app;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
        .stdout(format!(
            "ok: 0 events, head seq 0 hash {}\n",
            eventlog::GENESIS
        ));
}

#[tokio::test]
async fn audit_verify_prints_the_head_hash() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let config = Config::load(&cfg).unwrap();
    let pool = db::open(&config.data_dir).await.unwrap();
    let ctx = Ctx {
        actor: Actor {
            sub: "u1".into(),
            username: "admin".into(),
            perms: vec![],
            kind: ActorKind::Human,
        },
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
    };
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    for event in ["one", "two"] {
        eventlog::append(
            &mut tx,
            &ctx,
            None,
            NewEvent {
                entity_type: "test",
                entity_id: "x",
                event,
                before: None,
                after: None,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    let (seq, hash): (i64, String) =
        sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    pool.close().await;

    ground()
        .args(["audit", "verify", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout(format!("ok: 2 events, head seq {seq} hash {hash}\n"));
}
