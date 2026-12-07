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
        cause: None,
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
                changed: None,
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

#[test]
fn probe_addr_maps_unspecified_bind_to_loopback() {
    use ground_server::health::probe_addr;
    assert_eq!(
        probe_addr("0.0.0.0:18190".parse().unwrap()),
        "127.0.0.1:18190".parse().unwrap()
    );
    assert_eq!(
        probe_addr("100.111.153.48:18190".parse().unwrap()),
        "100.111.153.48:18190".parse().unwrap()
    );
}

#[tokio::test]
async fn health_reports_ok_for_a_running_server_and_fails_without_one() {
    let dir = tempfile::tempdir().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let data = dir.path().join("data");
    let cfg = dir.path().join("site.toml");
    std::fs::write(
        &cfg,
        format!(
            "data_dir = {data:?}\nbind = \"0.0.0.0:{port}\"\nbase_url = \"http://127.0.0.1/\"\n"
        ),
    )
    .unwrap();
    let (app, _state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await });

    let cfg2 = cfg.clone();
    let ok = tokio::task::spawn_blocking(move || {
        ground()
            .args(["health", "--config"])
            .arg(&cfg2)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stdout)
    );
    assert_eq!(String::from_utf8_lossy(&ok.stdout).trim(), "ok");

    server.abort();
    let _ = server.await;
    let down = tokio::task::spawn_blocking(move || {
        ground()
            .args(["health", "--config"])
            .arg(&cfg)
            .output()
            .unwrap()
    })
    .await
    .unwrap();
    assert!(!down.status.success());
}

#[cfg(feature = "leads")]
#[test]
fn pack_apply_seeds_then_keeps() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let run = |extra: &[&str]| {
        let out = ground()
            .args(["pack", "apply", "--config"])
            .arg(&cfg)
            .args(["--pack", "professional"])
            .args(extra)
            .assert()
            .success()
            .get_output()
            .clone();
        String::from_utf8(out.stdout).unwrap()
    };
    let dry = run(&["--dry-run"]);
    assert!(dry.contains("+ page home"), "{dry}");
    let first = run(&[]);
    assert!(first.contains("+ theme theme"), "{first}");
    assert!(first.contains("+ page home"), "{first}");
    assert!(first.contains("+ post welcome"), "{first}");
    let second = run(&[]);
    assert!(second.contains("= page about"), "{second}");
    assert!(!second.contains('+'), "{second}");
}

#[test]
fn pack_apply_rejects_unknown_pack() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let out = ground()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .args(["--pack", "nope"])
        .assert()
        .failure()
        .get_output()
        .clone();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("unknown pack \"nope\""), "{err}");
    assert!(err.contains("professional"), "{err}");
}

#[cfg(not(feature = "leads"))]
#[test]
fn pack_with_lead_forms_is_refused_without_the_leads_module() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let out = ground()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .args(["--pack", "professional"])
        .assert()
        .failure()
        .get_output()
        .clone();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("targets `lead`"), "{err}");
}
