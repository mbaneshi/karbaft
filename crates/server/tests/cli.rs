use assert_cmd::Command;
use karb_core::{
    auth::{self, Actor, ActorKind},
    clock::SystemClock,
    config::Config,
    ctx::Ctx,
    db,
    eventlog::{self, NewEvent},
    ids::UuidV7,
};
use karb_server::app::build_app;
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

fn karb() -> Command {
    Command::cargo_bin("karb").unwrap()
}

#[tokio::test]
async fn migrate_then_user_add_then_login() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());

    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();

    karb()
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
    karb()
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
    let out = karb()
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
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    karb()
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
        lang: None,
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

    karb()
        .args(["audit", "verify", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout(format!("ok: 2 events, head seq {seq} hash {hash}\n"));
}

#[test]
fn probe_addr_maps_unspecified_bind_to_loopback() {
    use karb_server::health::probe_addr;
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
    let _one = ONE.lock().await;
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
        karb()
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
        karb()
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
        let out = karb()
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

/// S1 (FD-24): a customer's pack is applied from its directory, not by name.
/// karbaft.ir's pack has a lead form, so this needs the leads module.
#[cfg(feature = "leads")]
#[test]
fn pack_apply_accepts_a_directory_and_dry_runs() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let site = concat!(env!("CARGO_MANIFEST_DIR"), "/../../sites/karbaft.ir");
    let out = karb()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .args(["--pack", site, "--dry-run"])
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("+ page home"), "{stdout}");
    assert!(stdout.contains("+ theme theme"), "{stdout}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("dry run"), "{stderr}");
    // Nothing was written: a second dry run still plans the same additions.
    let again = karb()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .args(["--pack", site, "--dry-run"])
        .assert()
        .success()
        .get_output()
        .clone();
    assert_eq!(String::from_utf8(again.stdout).unwrap(), stdout);
}

#[test]
fn pack_apply_rejects_unknown_pack() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let out = karb()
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
    let out = karb()
        .args(["pack", "apply", "--config"])
        .arg(&cfg)
        .args(["--pack", "professional"])
        .assert()
        .failure()
        .get_output()
        .clone();
    let err = String::from_utf8(out.stderr).unwrap();
    // The pack lists the leads module (#366), which this build lacks.
    assert!(err.contains("pack needs module leads"), "{err}");
}

/// H0-6 acceptance: data → `karb backup` → a fresh directory → the site
/// serves the same pages and leads, and the audit chain verifies.
#[tokio::test]
async fn backup_restores_into_a_fresh_directory() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    {
        let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
        let admin = auth::create_user(&state.pool, "admin", "pw-123456", "admin")
            .await
            .unwrap();
        let ctx = Ctx::system(admin);
        state
            .commands
            .run(
                &ctx,
                "page.create",
                serde_json::json!({"data": {"slug": "home", "title": "خانهٔ پشتیبان",
                    "published": true, "doc": {"sections": []}}}),
            )
            .await
            .unwrap();
        #[cfg(feature = "leads")]
        state
            .commands
            .run(
                &ctx,
                "lead.create",
                serde_json::json!({"data": {"name": "مریم", "phone": "09123456789", "page": "home"}}),
            )
            .await
            .unwrap();
        state.pool.close().await;
    }

    let backups = dir.path().join("backups");
    let out = karb()
        .args(["backup", "--config"])
        .arg(&cfg)
        .arg("--dir")
        .arg(&backups)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let file = PathBuf::from(String::from_utf8(out).unwrap().trim());
    assert!(file.starts_with(&backups), "{}", file.display());
    let name = file.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("karb-") && name.ends_with(".db"), "{name}");

    // Restore: the backup becomes karb.db in an empty data directory.
    let fresh = tempfile::tempdir().unwrap();
    let fresh_cfg = write_config(fresh.path());
    std::fs::create_dir_all(fresh.path().join("data")).unwrap();
    std::fs::copy(&file, fresh.path().join("data").join(db::DB_FILE)).unwrap();
    karb()
        .args(["audit", "verify", "--config"])
        .arg(&fresh_cfg)
        .assert()
        .success();

    let (app, state) = build_app(Config::load(&fresh_cfg).unwrap()).await.unwrap();
    use tower::ServiceExt;
    let res = app
        .oneshot(
            axum::http::Request::get("/")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), axum::http::StatusCode::OK);
    let body = http_body_util::BodyExt::collect(res.into_body())
        .await
        .unwrap()
        .to_bytes();
    assert!(String::from_utf8_lossy(&body).contains("خانهٔ پشتیبان"));
    #[cfg(feature = "leads")]
    {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leads_lead")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert_eq!(n, 1);
    }
    assert!(auth::login(&state.pool, "admin", "pw-123456").await.is_ok());
    assert_eq!(
        eventlog::verify(&state.pool).await.unwrap().first_bad_seq,
        None
    );
}

#[test]
fn backup_refuses_a_missing_database() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["backup", "--config"])
        .arg(&cfg)
        .arg("--dir")
        .arg(dir.path().join("backups"))
        .assert()
        .failure();
    assert!(
        !dir.path().join("data").join(db::DB_FILE).exists(),
        "no empty db created"
    );
}

/// H0-10: the CLI reset sets a new password and ends every session.
#[tokio::test]
async fn user_set_password_resets_and_signs_everyone_out() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    karb()
        .args(["user", "add", "--config"])
        .arg(&cfg)
        .args(["--username", "admin"])
        .write_stdin("pw-123456\n")
        .assert()
        .success();
    let token = {
        let pool = db::open(&dir.path().join("data")).await.unwrap();
        let t = auth::login(&pool, "admin", "pw-123456").await.unwrap();
        pool.close().await;
        t
    };
    for (pw, ok) in [("short\n", false), ("fresh-pass-1\n", true)] {
        let a = karb()
            .args(["user", "set-password", "--config"])
            .arg(&cfg)
            .args(["--username", "admin"])
            .write_stdin(pw)
            .assert();
        if ok {
            a.success();
        } else {
            a.failure();
        }
    }
    karb()
        .args(["user", "set-password", "--config"])
        .arg(&cfg)
        .args(["--username", "nobody"])
        .write_stdin("fresh-pass-1\n")
        .assert()
        .failure();
    let pool = db::open(&dir.path().join("data")).await.unwrap();
    assert!(auth::session_user(&pool, &token).await.unwrap().is_none());
    assert!(auth::login(&pool, "admin", "pw-123456").await.is_err());
    assert!(auth::login(&pool, "admin", "fresh-pass-1").await.is_ok());
}

#[test]
fn wallet_topup_is_idempotent_and_show_prints_the_balance() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let show = |expect: &str| {
        let out = karb()
            .args(["wallet", "show", "--config"])
            .arg(&cfg)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains(expect), "{out}");
    };
    show("mode: free");
    for _ in 0..2 {
        karb()
            .args(["wallet", "topup", "--config"])
            .arg(&cfg)
            .args(["250000", "--ref", "bank-1"])
            .assert()
            .success();
    }
    show("balance_rial: 250000");
    show("mode: prepaid");
    karb()
        .args(["wallet", "topup", "--config"])
        .arg(&cfg)
        .args(["0", "--ref", "bank-2"])
        .assert()
        .failure();
}

#[test]
fn wallet_prices_are_set_and_shown_by_the_operator() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let prices = dir.path().join("prices.toml");
    std::fs::write(&prices, "min_charge_rial = 700\nai_markup_percent = 20\n").unwrap();
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    karb()
        .args(["wallet", "prices", "set", "--config"])
        .arg(&cfg)
        .arg("--file")
        .arg(&prices)
        .assert()
        .success();
    let out = karb()
        .args(["wallet", "prices", "show", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("# source: operator"), "{out}");
    assert!(out.contains("min_charge_rial = 700"), "{out}");
    std::fs::write(&prices, "ai_markup_percent = 5000\n").unwrap();
    karb()
        .args(["wallet", "prices", "set", "--config"])
        .arg(&cfg)
        .arg("--file")
        .arg(&prices)
        .assert()
        .failure();
}

/// One licence as `licenses.import` takes it, with `kind` for its one item.
#[cfg(feature = "licenses")]
fn licence_line(id: &str, kind: &str) -> String {
    serde_json::json!({"licenses": [{
        "id": id, "title": format!("مجوز {id}"), "sector": "صنفی",
        "source_url": "https://example.test/x", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": kind, "seq": 1, "label": "شرط"}],
    }]})
    .to_string()
}

#[cfg(feature = "licenses")]
async fn stored_licenses(cfg: &Path) -> i64 {
    let (_app, state) = build_app(Config::load(cfg).unwrap()).await.unwrap();
    sqlx::query_scalar("SELECT count(*) FROM licenses_license")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[cfg(feature = "licenses")]
fn data_import(cfg: &Path, command: &str, file: &Path) -> assert_cmd::assert::Assert {
    karb()
        .args(["data", "import", "--config"])
        .arg(cfg)
        .args(["--command", command, "--input"])
        .arg(file)
        .assert()
}

#[cfg(feature = "licenses")]
#[tokio::test]
async fn data_import_runs_each_line() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let file = dir.path().join("in.jsonl");
    std::fs::write(
        &file,
        format!(
            "{}\n\n{}\n",
            licence_line("1", "cost"),
            licence_line("2", "cost")
        ),
    )
    .unwrap();
    let out = data_import(&cfg, "licenses.import", &file).success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("imported 2 batches"), "{stdout}");
    assert_eq!(stored_licenses(&cfg).await, 2);
}

#[cfg(feature = "licenses")]
#[tokio::test]
async fn data_import_refuses_other_commands() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let file = dir.path().join("in.jsonl");
    std::fs::write(&file, "{\"module\":\"licenses\",\"enabled\":false}\n").unwrap();
    data_import(&cfg, "modules.set_enabled", &file).failure();
    assert_eq!(stored_licenses(&cfg).await, 0);
}

#[cfg(feature = "licenses")]
#[tokio::test]
async fn data_import_stops_at_a_bad_line() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let file = dir.path().join("in.jsonl");
    std::fs::write(
        &file,
        format!(
            "{}\n{}\n{}\n",
            licence_line("1", "cost"),
            licence_line("2", "bad"),
            licence_line("3", "cost")
        ),
    )
    .unwrap();
    let out = data_import(&cfg, "licenses.import", &file).failure();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("line 2"), "{stderr}");
    assert_eq!(stored_licenses(&cfg).await, 1);
}

// ---- karb pages flatten (UI primitives stage 5b, #670) ----

/// A site with page `a` holding box[stack[heading, text], grid[image]] and
/// page `b` holding none; returns the config path. The state is closed.
async fn seed_layout(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let config = Config::load(&cfg).unwrap();
    let caps = karb_server::app::capabilities(&config).unwrap();
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps)
        .await
        .unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let a = json!({"sections": [{"blocks": [
        {"id": "x1", "type": "box", "props": {}, "style": {"pad": "l"}, "children": [
            {"id": "s1", "type": "stack", "props": {}, "children": [
                {"id": "h1", "type": "heading", "props": {"text": "تیتر"}},
                {"id": "t1", "type": "text", "props": {"markdown": "متن"}}
            ]},
            {"id": "g1", "type": "grid", "props": {}, "children": [
                {"id": "i1", "type": "image", "props": {"image_src": "/static/samples/room.svg", "image_alt": "اتاق"}}
            ]}
        ]}
    ]}]});
    let b = json!({"sections": [{"blocks": [
        {"id": "t2", "type": "text", "props": {"markdown": "ساده"}}
    ]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": slug, "published": true, "doc": doc});
        state
            .commands
            .run(&ctx, "page.create", json!({"data": page}))
            .await
            .unwrap();
    }
    state.pool.close().await;
    cfg
}

/// Each page's stored data and version, by slug.
async fn pages(cfg: &Path) -> Vec<(String, String, i64)> {
    let config = Config::load(cfg).unwrap();
    let pool = db::open(&config.data_dir).await.unwrap();
    let rows = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), data, version FROM site_page ORDER BY 1",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    pool.close().await;
    rows
}

#[tokio::test]
async fn flatten_unwraps_every_container_and_keeps_leaf_order() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_layout(dir.path()).await;
    karb()
        .args(["pages", "flatten", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: unwrapped 3\n");
    let rows = pages(&cfg).await;
    let (_, a, va) = &rows[0];
    let (_, _, vb) = &rows[1];
    let a: serde_json::Value = serde_json::from_str(a).unwrap();
    let blocks = a["doc"]["sections"][0]["blocks"].as_array().unwrap();
    let ids: Vec<&str> = blocks.iter().map(|b| b["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["h1", "t1", "i1"]);
    assert!(blocks.iter().all(|b| b.get("children").is_none()));
    assert_eq!((*va, *vb), (2, 1), "one new version for a, none for b");
}

#[tokio::test]
async fn flatten_by_type_unwraps_only_that_type() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_layout(dir.path()).await;
    karb()
        .args(["pages", "flatten", "--type", "grid", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: unwrapped 1\n");
    let rows = pages(&cfg).await;
    assert!(rows[0].1.contains("\"box\"") && !rows[0].1.contains("\"grid\""));
}

#[tokio::test]
async fn flatten_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_layout(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "flatten", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "page a: unwrapped 3\n"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!(pages(&cfg).await, before);
}

/// A pack directory holding the professional pack plus one piece, the page
/// builder on and a page placing the piece. The professional pack needs the
/// leads module, so this and its test exist only in a build that has it.
#[cfg(feature = "leads")]
fn piece_pack(dir: &Path) -> PathBuf {
    use serde_json::json;
    let mut v = serde_json::to_value(karb_server::pack::by_name("professional").unwrap()).unwrap();
    let piece = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../core/tests/fixtures/pieces/price_row.json"
    ))
    .unwrap();
    let mut piece: serde_json::Value = serde_json::from_str(&piece).unwrap();
    piece["type"] = json!("lib_p");
    v["id"] = json!("t-pieces");
    v["compositions"] = json!([piece]);
    v["layout"] = json!(true);
    v["pages"] = json!([{"slug": "p", "title": "p", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "pr1", "type": "lib_p", "version": 1, "props": {"title": "x"}}]}]}}]);
    let at = dir.join("pack");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("pack.json"), v.to_string()).unwrap();
    at
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn pack_dry_run_lists_new_pieces() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let site = piece_pack(dir.path());
    let dry = || {
        let out = karb()
            .args(["pack", "apply", "--config"])
            .arg(&cfg)
            .arg("--pack")
            .arg(&site)
            .arg("--dry-run")
            .assert()
            .success()
            .get_output()
            .clone();
        String::from_utf8(out.stdout).unwrap()
    };
    let first = dry();
    assert!(first.contains("+ piece lib_p@1"), "{first}");
    assert!(first.contains("+ page p"), "{first}");
    assert_eq!(dry(), first);
    let config = Config::load(&cfg).unwrap();
    let pool = db::open(&config.data_dir).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM site_composition")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

/// Version 2 of a pack on a site that applied version 1 (UI primitives
/// stage 5d-2): the dry run lists the page builder switch as the only
/// addition, no page and no piece, and writes nothing. The dental pack needs
/// the appointments and leads modules, so the test exists only in a build
/// that has both.
#[cfg(all(feature = "leads", feature = "appointments"))]
#[tokio::test]
async fn pack_v2_dry_run_on_a_v1_site_lists_only_the_switch() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let v1 = root.join("tests/fixtures/packs-before-stage5/dental");
    let v2 = root.join("../../packs/dental");
    let apply = |pack: &Path, dry: bool| {
        let mut cmd = karb();
        cmd.args(["pack", "apply", "--config"])
            .arg(&cfg)
            .arg("--pack")
            .arg(pack);
        if dry {
            cmd.arg("--dry-run");
        }
        let out = cmd.assert().success().get_output().clone();
        String::from_utf8(out.stdout).unwrap()
    };
    apply(&v1, false);
    let config = Config::load(&cfg).unwrap();
    let pool = db::open(&config.data_dir).await.unwrap();
    let rows = || async {
        let pages: Vec<(String, i64, String)> =
            sqlx::query_as("SELECT id, version, data FROM site_page ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        let settings: i64 = sqlx::query_scalar("SELECT count(*) FROM settings")
            .fetch_one(&pool)
            .await
            .unwrap();
        (pages, settings)
    };
    let before = rows().await;
    let out = apply(&v2, true);
    let added: Vec<&str> = out.lines().filter(|l| l.starts_with("+ ")).collect();
    assert_eq!(added, ["+ layout layout"], "{out}");
    assert!(out.contains("= page home"), "{out}");
    assert!(!out.contains("+ page") && !out.contains("+ piece"), "{out}");
    assert_eq!(rows().await, before, "the dry run wrote nothing");
}

/// A site with the page builder on, pieces `lib_row` (price_row) and
/// `lib_outer` (a stack placing lib_row v1), and page `a` holding an
/// instance of each; page `b` holds none. The state is closed.
/// The tests that boot a site holding pieces: each boot loads the
/// process-wide piece library from its own database, so they run one at a
/// time (as compositions.rs does). Every test in this file that boots a
/// site in this process takes the lock, also those without pieces: their
/// boot loads an empty library, which would take the pieces away from a
/// test that is using them.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn seed_pieces(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let run = |name: &'static str, input: serde_json::Value| {
        let (state, ctx) = (state.clone(), ctx.clone());
        async move { state.commands.run(&ctx, name, input).await.unwrap() }
    };
    run(
        "settings.update",
        json!({"group": "layout", "value": {"enabled": true}, "version": 0}),
    )
    .await;
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../core/tests/fixtures/pieces/price_row.json"
    ))
    .unwrap();
    let mut row: serde_json::Value = serde_json::from_str(&text).unwrap();
    row["type"] = json!("lib_row");
    run(
        "composition.save",
        json!({"piece": row.clone(), "base_version": 0}),
    )
    .await;
    let mut outer = row;
    outer["type"] = json!("lib_outer");
    outer["slots"] = json!([]);
    outer["variants"][0]["body"] = json!({"id": "wrap", "type": "stack", "props": {}, "children": [
        {"id": "in", "type": "lib_row", "version": 1, "props": {"title": "{{props.title}}", "body": "درون"}}]});
    run(
        "composition.save",
        json!({"piece": outer, "base_version": 0}),
    )
    .await;
    let image = json!({"id": "i1", "type": "image",
        "props": {"image_src": "/static/samples/room.svg", "image_alt": "اتاق"}});
    let a = json!({"sections": [{"blocks": [
        {"id": "pr1", "type": "lib_row", "version": 1, "props": {"title": "یک", "body": "متن"},
         "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"}, "children": [image]}]},
        {"id": "o1", "type": "lib_outer", "version": 1, "props": {"title": "دو"}}
    ]}]});
    let b = json!({"sections": [{"blocks": [
        {"id": "t2", "type": "text", "props": {"markdown": "ساده"}}
    ]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": slug, "published": true, "doc": doc});
        run("page.create", json!({"data": page})).await;
    }
    state.pool.close().await;
    cfg
}

/// Page `slug`'s `<main>` with every `id="…"` taken out.
async fn main_without_ids(cfg: &Path, slug: &str) -> String {
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    let (app, state) = build_app(Config::load(cfg).unwrap()).await.unwrap();
    let mut req = axum::http::Request::builder()
        .uri(format!("/{slug}"))
        .body(axum::body::Body::empty())
        .unwrap();
    req.extensions_mut().insert(axum::extract::ConnectInfo(
        "127.0.0.1:1".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), axum::http::StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8(body.to_vec()).unwrap();
    state.pool.close().await;
    let main = &html[html.find("<main").unwrap()..html.find("</main>").unwrap()];
    let mut out = String::new();
    let mut rest = main;
    while let Some(k) = rest.find(" id=\"") {
        out.push_str(&rest[..k]);
        let tail = &rest[k + 5..];
        rest = &tail[tail.find('"').unwrap() + 1..];
    }
    out.push_str(rest);
    out
}

#[tokio::test]
async fn detach_all_leaves_plain_nodes_that_render_the_same() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_pieces(dir.path()).await;
    let before = main_without_ids(&cfg, "a").await;
    assert!(before.contains("درون") && before.contains("یک"), "{before}");
    karb()
        .args(["pages", "detach-all", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: detached 3\n");
    let rows = pages(&cfg).await;
    let (_, a, va) = &rows[0];
    let (_, _, vb) = &rows[1];
    assert_eq!((*va, *vb), (2, 1), "one new version for a, none for b");
    assert!(!a.contains("\"version\"") && !a.contains("\"slot\""), "{a}");
    assert_eq!(main_without_ids(&cfg, "a").await, before);
}

#[tokio::test]
async fn detach_all_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_pieces(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "detach-all", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: detached 3\n");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!(pages(&cfg).await, before);
}

/// Stage 5d: a template block (a hero with no version, whose type has a
/// twin from the blocks crate) is not an instance: detach-all leaves it.
#[tokio::test]
async fn detach_all_leaves_template_blocks_alone() {
    let _one = ONE.lock().await;
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_pieces(dir.path()).await;
    {
        let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
        let mut actor = Actor::system();
        actor.perms = vec!["page:write".into()];
        let ctx = Ctx {
            lang: None,
            actor,
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7),
            cause: None,
        };
        let doc = json!({"sections": [{"blocks": [
            {"id": "h1", "type": "hero", "props": {"title": "سلام"}},
            {"id": "o2", "type": "lib_outer", "version": 1, "props": {"title": "سه"}}
        ]}]});
        let page = json!({"slug": "c", "title": "c", "published": true, "doc": doc});
        state
            .commands
            .run(&ctx, "page.create", json!({"data": page}))
            .await
            .unwrap();
        state.pool.close().await;
    }
    let before = pages(&cfg).await;
    karb()
        .args(["pages", "detach-all", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: detached 3\npage c: detached 2\n");
    let after = pages(&cfg).await;
    let c: serde_json::Value = serde_json::from_str(&after[2].1).unwrap();
    let c0: serde_json::Value = serde_json::from_str(&before[2].1).unwrap();
    assert_eq!(
        c["doc"]["sections"][0]["blocks"][0],
        c0["doc"]["sections"][0]["blocks"][0]
    );
    assert!(!after[2].1.contains("\"version\""), "{}", after[2].1);
}

/// A page with two hero twins, one inside a stack, and a template text
/// (UI primitives stage 5d).
async fn seed_twins(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let run = |name: &'static str, input: serde_json::Value| {
        let (state, ctx) = (state.clone(), ctx.clone());
        async move { state.commands.run(&ctx, name, input).await.unwrap() }
    };
    run(
        "settings.update",
        json!({"group": "layout", "value": {"enabled": true}, "version": 0}),
    )
    .await;
    let hero =
        |id: &str| json!({"id": id, "type": "hero", "props": {"title": format!("سلام {id}")}});
    let plain = json!({"sections": [{"blocks": [
        {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
        hero("h1"),
        {"id": "s1", "type": "stack", "props": {}, "children": [hero("h2")]}
    ]}]});
    let mut twinned = plain.clone();
    twinned["sections"][0]["blocks"][1]["version"] = json!(2);
    twinned["sections"][0]["blocks"][2]["children"][0]["version"] = json!(2);
    for (slug, doc) in [("a", twinned), ("b", plain)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        run("page.create", json!({"data": page})).await;
    }
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn untwin_puts_every_twin_back_to_its_template() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_twins(dir.path()).await;
    let before = main_without_ids(&cfg, "a").await;
    assert!(
        before.contains("l-paragraph") || before.contains("l-box"),
        "{before}"
    );
    karb()
        .args(["pages", "untwin", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: untwinned 2\n");
    let rows = pages(&cfg).await;
    let (_, a, va) = &rows[0];
    let (_, b, vb) = &rows[1];
    assert_eq!((*va, *vb), (2, 1), "one new version for a, none for b");
    assert!(!a.contains("\"version\""), "{a}");
    let (a, b): (serde_json::Value, serde_json::Value) = (
        serde_json::from_str(a).unwrap(),
        serde_json::from_str(b).unwrap(),
    );
    assert_eq!(
        a["doc"], b["doc"],
        "a is stored as a page that never had twins"
    );
    assert_eq!(
        main_without_ids(&cfg, "a").await,
        main_without_ids(&cfg, "b").await
    );
}

#[tokio::test]
async fn untwin_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_twins(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "untwin", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "page a: untwinned 2\n"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!(pages(&cfg).await, before);
}

/// Page a: a top-level text that enters, a stack whose nested text hovers,
/// and a text with spacing only; page b: no motion (UI primitives stage 6a).
async fn seed_motion(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let run = |name: &'static str, input: serde_json::Value| {
        let (state, ctx) = (state.clone(), ctx.clone());
        async move { state.commands.run(&ctx, name, input).await.unwrap() }
    };
    run(
        "settings.update",
        json!({"group": "layout", "value": {"enabled": true}, "version": 0}),
    )
    .await;
    let text = |id: &str, style: serde_json::Value| {
        let mut b = json!({"id": id, "type": "text", "props": {"markdown": "یک"}});
        if !style.is_null() {
            b["style"] = style;
        }
        b
    };
    let a = json!({"sections": [{"blocks": [
        text("t1", json!({"enter": "rise", "space_after": "m"})),
        {"id": "s1", "type": "stack", "props": {}, "style": {"sequence": "calm", "connector": "line", "gap": "m"}, "children": [
            text("t2", json!({"hover": "lift"}))]},
        text("t3", json!({"space_after": "l", "scroll": "drift"}))
    ]}]});
    let b = json!({"sections": [{"blocks": [text("t1", json!({"space_after": "m"}))]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        run("page.create", json!({"data": page})).await;
    }
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn unmotion_clears_every_motion_key() {
    karb_core::site::node::write_scroll_in_tests();
    karb_core::site::node::write_look_in_tests();
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_motion(dir.path()).await;
    let before = pages(&cfg).await;
    karb()
        .args(["pages", "unmotion", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: unmotion 4\n");
    let rows = pages(&cfg).await;
    assert_eq!((rows[0].2, rows[1].2), (2, 1), "one new version for a");
    assert_eq!(rows[1], before[1], "b untouched");
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert!(!rows[0].1.contains("\"enter\"") && !rows[0].1.contains("\"hover\""));
    assert!(!rows[0].1.contains("\"scroll\""), "{}", rows[0].1);
    let blocks = &a["doc"]["sections"][0]["blocks"];
    assert_eq!(blocks[0]["style"], serde_json::json!({"space_after": "m"}));
    assert_eq!(blocks[1]["style"], serde_json::json!({"gap": "m"}));
    assert!(blocks[1]["children"][0].get("style").is_none(), "{a}");
    assert_eq!(blocks[2]["style"], serde_json::json!({"space_after": "l"}));
    // A second run finds nothing.
    karb()
        .args(["pages", "unmotion", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("");
}

#[tokio::test]
async fn unmotion_dry_run_writes_nothing() {
    karb_core::site::node::write_scroll_in_tests();
    karb_core::site::node::write_look_in_tests();
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_motion(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "unmotion", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: unmotion 4\n");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!(pages(&cfg).await, before);
}

/// Page a: a full-width section with a band and a gap, a narrow section,
/// a plain one and a second full one with its own id; page b: no full
/// width (UI primitives, gap G1).
async fn seed_full(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let text = |id: &str| json!({"id": id, "type": "text", "props": {"markdown": "یک"}});
    let a = json!({"sections": [
        {"band": "muted", "gap": "m", "width": "full", "blocks": [text("t1")]},
        {"width": "narrow", "blocks": [text("t2")]},
        {"blocks": [text("t3")]},
        {"id": "wide", "width": "full", "hide_below": "tablet", "blocks": [text("t4")]}
    ]});
    let b = json!({"sections": [{"width": "narrow", "blocks": [text("t1")]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        state
            .commands
            .run(&ctx, "page.create", json!({"data": page}))
            .await
            .unwrap();
    }
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn unfull_clears_every_full_width() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_full(dir.path()).await;
    let before = pages(&cfg).await;
    karb()
        .args(["pages", "unfull", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: unfull 2\n");
    let rows = pages(&cfg).await;
    assert_eq!((rows[0].2, rows[1].2), (2, 1), "one new version for a");
    assert_eq!(rows[1], before[1], "b untouched");
    assert!(!rows[0].1.contains("\"full\""), "{}", rows[0].1);
    // Only the width went: every other key of every section is as it was.
    let mut want: serde_json::Value = serde_json::from_str(&before[0].1).unwrap();
    for i in [0, 3] {
        want["doc"]["sections"][i]
            .as_object_mut()
            .unwrap()
            .remove("width");
    }
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert_eq!(a, want);
    assert_eq!(a["doc"]["sections"][1]["width"], "narrow");
    // A second run finds nothing.
    karb()
        .args(["pages", "unfull", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("");
}

#[tokio::test]
async fn unfull_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_full(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "unfull", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: unfull 2\n");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!(pages(&cfg).await, before);
}

// ---- Steps on a node (#670 package 1) ----

/// The dental pack in `dir`, with `style` on the first block of its first page.
fn pack_with_style(dir: &Path, style: serde_json::Value) -> PathBuf {
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental/pack.json");
    let mut pack: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(src).unwrap()).unwrap();
    pack["pages"][0]["doc"]["sections"][0]["blocks"][0]["style"] = style;
    let at = dir.join("pack");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("pack.json"), pack.to_string()).unwrap();
    at
}

fn apply_pack(cfg: &Path, pack: &Path, dry_run: bool) -> std::process::Output {
    let mut cmd = karb();
    cmd.args(["pack", "apply", "--config"])
        .arg(cfg)
        .arg("--pack")
        .arg(pack);
    if dry_run {
        cmd.arg("--dry-run");
    }
    cmd.output().unwrap()
}

const UNREAD: [&str; 2] = [
    "page home: /pages/0/doc/sections/0/blocks/0/style/glow: style.unknown",
    "page home: /pages/0/doc/sections/0/blocks/0/style/space_after: style.value",
];

// It ends by applying the dental pack as shipped, which needs these modules.
#[cfg(all(feature = "leads", feature = "appointments"))]
#[test]
fn a_pack_with_an_unread_style_key_is_refused_before_anything_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let style = serde_json::json!({"glow": "soft", "hide_below": "tablet", "space_after": "9xl"});
    let bad = pack_with_style(dir.path(), style);
    let out = apply_pack(&cfg, &bad, false);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("nothing was written"), "{err}");
    for line in UNREAD {
        assert!(err.contains(line), "{err}");
    }
    assert!(!err.contains("hide_below"), "{err}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    // Nothing was written: the pack as shipped still adds its theme and
    // every page.
    let good = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/dental"));
    let out = apply_pack(&cfg, good, true);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let plan = String::from_utf8_lossy(&out.stdout);
    assert!(
        plan.contains("+ page home") && plan.contains("+ theme theme"),
        "{plan}"
    );
}

#[test]
fn the_dry_run_names_the_same_keys() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let style = serde_json::json!({"glow": "soft", "space_after": "9xl"});
    let bad = pack_with_style(dir.path(), style);
    let (dry, wet) = (apply_pack(&cfg, &bad, true), apply_pack(&cfg, &bad, false));
    assert!(!dry.status.success() && !wet.status.success());
    assert_eq!(dry.stderr, wet.stderr);
    let err = String::from_utf8_lossy(&dry.stderr);
    for line in UNREAD {
        assert!(err.contains(line), "{err}");
    }
    // A style that is no set of keys is refused the same way, at the style.
    let word = pack_with_style(dir.path(), serde_json::json!("2xl"));
    let out = apply_pack(&cfg, &word, false);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    let line = "page home: /pages/0/doc/sections/0/blocks/0/style: style.value";
    assert!(err.contains(line), "{err}");
    // Every shipped pack reads whole: the built-in ones load.
    for name in karb_server::pack::names() {
        assert!(karb_server::pack::by_name(name).is_some(), "{name}");
    }
}

/// Page a: a blend band holding a sized heading (with a space after), a
/// box on a tone holding a sized button, and a box on a band; page b: a
/// muted band and no step. The theme carries a palette, its own `2xl` and
/// its own `xl`.
async fn seed_steps(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let run = |name: &'static str, input: serde_json::Value| {
        let (state, ctx) = (state.clone(), ctx.clone());
        async move { state.commands.run(&ctx, name, input).await.unwrap() }
    };
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    run("settings.update", on).await;
    let theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D",
        "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
        "motion": "subtle", "derivation_version": 1,
        "scales": {"type": {"xl": 1.75, "2xl": 3}},
        "palette": {"ground": "#FFF8ED", "tones": {"tone-2": "#38C8BE"},
            "blends": {"blend-1": {"from": "tone-2"}}}});
    run(
        "settings.update",
        json!({"group": "theme", "value": theme, "version": 0}),
    )
    .await;
    let a = json!({"sections": [
        {"band": "blend-1", "gap": "m", "blocks": [
            {"id": "h", "type": "heading", "props": {"text": "تیتر"},
                "style": {"size": "2xl", "space_after": "l"}},
            {"id": "b1", "type": "box", "props": {}, "style": {"surface": "tone-2", "pad": "xl"},
                "children": [{"id": "k", "type": "button",
                    "props": {"label": "دکمه", "href": "/"}, "style": {"size": "lg"}}]},
            {"id": "b2", "type": "box", "props": {}, "style": {"surface": "brand"},
                "children": [{"id": "p", "type": "paragraph", "props": {"text": "نوشته"}}]}]},
        {"band": "inverse", "blocks": [{"id": "t", "type": "text", "props": {"markdown": "یک"}}]}
    ]});
    let b = json!({"sections": [{"band": "muted", "blocks": [
        {"id": "t", "type": "text", "props": {"markdown": "یک"}}]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        run("page.create", json!({"data": page})).await;
    }
    state.pool.close().await;
    cfg
}

async fn stored_theme(cfg: &Path) -> (serde_json::Value, i64) {
    let (_app, state) = build_app(Config::load(cfg).unwrap()).await.unwrap();
    let out = state.settings.get("theme").await.unwrap();
    state.pool.close().await;
    out
}

#[tokio::test]
async fn unstep_clears_sizes_palette_surfaces_and_the_palette() {
    use serde_json::json;
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_steps(dir.path()).await;
    let before = pages(&cfg).await;
    let (theme, theme_version) = stored_theme(&cfg).await;
    karb()
        .args(["pages", "unstep", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: cleared 4\ntheme: palette cleared\n");
    let rows = pages(&cfg).await;
    assert_eq!((rows[0].2, rows[1].2), (2, 1), "one new version for a");
    assert_eq!(rows[1], before[1], "b untouched");
    // Only the steps went: every other key of every node is as it was.
    let mut want: serde_json::Value = serde_json::from_str(&before[0].1).unwrap();
    let s = &mut want["doc"]["sections"][0];
    s.as_object_mut().unwrap().remove("band");
    s["blocks"][0]["style"] = json!({"space_after": "l"});
    s["blocks"][1]["style"] = json!({"pad": "xl"});
    s["blocks"][1]["children"][0]
        .as_object_mut()
        .unwrap()
        .remove("style");
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert_eq!(a, want);
    assert_eq!(
        a["doc"]["sections"][0]["blocks"][2]["style"],
        json!({"surface": "brand"})
    );
    assert_eq!(a["doc"]["sections"][1]["band"], "inverse");
    // The theme lost its palette and its own 2xl in one version, nothing else.
    let (after, version) = stored_theme(&cfg).await;
    assert_eq!(version, theme_version + 1);
    let mut want = theme;
    want.as_object_mut().unwrap().remove("palette");
    want["scales"]["type"]
        .as_object_mut()
        .unwrap()
        .remove("2xl");
    assert_eq!(after, want);
    assert_eq!(after["scales"]["type"], json!({"xl": 1.75}));
    // A second run finds nothing.
    karb()
        .args(["pages", "unstep", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("");
}

#[tokio::test]
async fn unstep_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_steps(dir.path()).await;
    let before = (pages(&cfg).await, stored_theme(&cfg).await);
    let out = karb()
        .args(["pages", "unstep", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "page a: cleared 4\ntheme: palette cleared\n"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("dry run: nothing written"), "{err}");
    assert_eq!((pages(&cfg).await, stored_theme(&cfg).await), before);
}

/// Page a: a grid whose first card takes two columns and two rows and stays in
/// view, with a colour on it; page b: no place key at all.
async fn seed_place(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    state
        .commands
        .run(&ctx, "settings.update", on)
        .await
        .unwrap();
    let a = json!({"sections": [{"blocks": [{"id": "g", "type": "grid", "props": {},
        "style": {"columns": {"base": "1", "tablet": "2"}}, "children": [
        {"id": "x", "type": "paragraph", "props": {"text": "یک"},
            "style": {"space_after": "l"}},
        {"id": "y", "type": "paragraph", "props": {"text": "دو"}}]}]}]});
    let b = json!({"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "یک"}}]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        state
            .commands
            .run(&ctx, "page.create", json!({"data": page}))
            .await
            .unwrap();
    }
    // This release only reads the place keys: planted, as a build that wrote
    // them left the row.
    let style = r#"{"span":"2","span_rows":"2","stay":"on","space_after":"l"}"#;
    sqlx::query(
        "UPDATE site_page SET data = json_set(data,
         '$.doc.sections[0].blocks[0].children[0].style', json(?))
         WHERE json_extract(data, '$.slug') = 'a'",
    )
    .bind(style)
    .execute(&state.pool)
    .await
    .unwrap();
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn unstyle_clears_only_the_named_keys() {
    use serde_json::json;
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_place(dir.path()).await;
    let before = pages(&cfg).await;
    karb()
        .args([
            "pages",
            "unstyle",
            "--key",
            "span",
            "--key",
            "span_rows",
            "--key",
            "stay",
            "--config",
        ])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: cleared 1\n");
    let rows = pages(&cfg).await;
    assert_eq!((rows[0].2, rows[1].2), (2, 1), "one new version for a");
    assert_eq!(rows[1], before[1], "b untouched");
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert_eq!(
        a["doc"]["sections"][0]["blocks"][0]["children"][0]["style"],
        json!({"space_after": "l"})
    );
    karb()
        .args(["pages", "unstyle", "--key", "span", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("");
    karb()
        .args(["pages", "unstyle", "--key", "colour", "--config"])
        .arg(&cfg)
        .assert()
        .failure();
}

#[tokio::test]
async fn unstyle_dry_run_writes_nothing() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_place(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "unstyle", "--dry-run", "--key", "span", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: cleared 1\n");
    assert!(String::from_utf8_lossy(&out.stderr).contains("dry run: nothing written"));
    assert_eq!(pages(&cfg).await, before);
}

/// `seed_place` plus a saved piece whose body holds a place key.
async fn seed_place_with_a_piece(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = seed_place(dir).await;
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let piece = json!({
        "type": "lib_wide_card", "version": 1, "label": "کارت پهن", "hint": "", "description": "",
        "region": "page",
        "schema": {"type": "object", "additionalProperties": false, "properties": {}},
        "variants": [{"id": "card", "label": "کارت", "body": {
            "id": "box", "type": "box", "props": {}, "style": {"space_after": "l"},
            "children": [{"id": "h", "type": "heading", "props": {"text": "x", "level": 3}}]}}],
        "slots": [], "fixtures": [{}]
    });
    state
        .commands
        .run(
            &ctx,
            "composition.save",
            json!({"piece": piece, "base_version": 0}),
        )
        .await
        .unwrap();
    sqlx::query(
        "UPDATE site_composition SET data = json_set(data, '$.variants[0].body.style', json(?))",
    )
    .bind(r#"{"span":"2","space_after":"l"}"#)
    .execute(&state.pool)
    .await
    .unwrap();
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn unstyle_names_a_saved_piece_that_holds_the_key_and_is_not_a_clean_success() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_place_with_a_piece(dir.path()).await;
    for dry in [true, false] {
        let mut cmd = karb();
        cmd.args(["pages", "unstyle", "--key", "span", "--config"])
            .arg(&cfg);
        if dry {
            cmd.arg("--dry-run");
        }
        let out = cmd.output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success(),
            "dry {dry}: a piece still holds the key: {err}"
        );
        assert!(
            err.contains("lib_wide_card"),
            "dry {dry}: names the piece: {err}"
        );
        assert!(
            err.contains("Replace it") && err.contains("detach its uses"),
            "dry {dry}: says what to do: {err}"
        );
        // The pages are still reported, and cleared only without --dry-run.
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "page a: cleared 1\n",
            "dry {dry}"
        );
    }
    // The message gives the whole way, not half of it.
    let out = karb()
        .args(["pages", "unstyle", "--key", "span", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("composition.remove"), "{err}");
    assert!(err.contains("run this again"), "{err}");
    // The piece is not changed: the key is still in it.
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let data: String = sqlx::query_scalar("SELECT data FROM site_composition")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(data.contains(r#""span":"2""#), "{data}");
    // After the way the message names: the old version removed, the command ends clean.
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    state
        .commands
        .run(
            &ctx,
            "composition.remove",
            serde_json::json!({"type": "lib_wide_card", "version": 1}),
        )
        .await
        .unwrap();
    state.pool.close().await;
    let out = karb()
        .args(["pages", "unstyle", "--key", "span", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The operator loads a sold module before the site has unlocked it.
#[cfg(feature = "licenses")]
#[tokio::test]
async fn data_import_loads_a_locked_module() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let prices = dir.path().join("prices.toml");
    let sold = "[[units]]\ncapability = \"feature:module:licenses\"\nunit = \"30d\"\nrial_per_unit = 700\n";
    std::fs::write(&prices, sold).unwrap();
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    karb()
        .args(["wallet", "prices", "set", "--config"])
        .arg(&cfg)
        .arg("--file")
        .arg(&prices)
        .assert()
        .success();
    let file = dir.path().join("in.jsonl");
    std::fs::write(&file, format!("{}\n", licence_line("1", "cost"))).unwrap();
    data_import(&cfg, "licenses.import", &file).success();
    let db = dir.path().join("data").join("karb.db");
    let pool = sqlx::SqlitePool::connect_with(
        sqlx::sqlite::SqliteConnectOptions::new()
            .filename(db)
            .read_only(true),
    )
    .await
    .unwrap();
    let by: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT actor, actor_kind FROM event_log WHERE command = 'licenses.import'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(by, [("operator:cli".to_owned(), "system".to_owned())]);
}

#[tokio::test]
async fn unmotion_names_a_saved_piece_that_holds_a_motion_key() {
    karb_core::site::node::write_scroll_in_tests();
    karb_core::site::node::write_look_in_tests();
    use serde_json::json;
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_motion(dir.path()).await;
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let piece = json!({
        "type": "lib_rising_card", "version": 1, "label": "کارت", "hint": "", "description": "",
        "region": "page",
        "schema": {"type": "object", "additionalProperties": false, "properties": {}},
        "variants": [{"id": "card", "label": "کارت", "body": {
            "id": "box", "type": "box", "props": {}, "style": {"enter": "rise"},
            "children": [{"id": "h", "type": "heading", "props": {"text": "x", "level": 3}}]}}],
        "slots": [], "fixtures": [{}]
    });
    state
        .commands
        .run(
            &ctx,
            "composition.save",
            json!({"piece": piece, "base_version": 0}),
        )
        .await
        .unwrap();
    state.pool.close().await;
    let out = karb()
        .args(["pages", "unmotion", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "a piece still holds a key: {err}");
    assert!(err.contains("lib_rising_card v1 (enter)"), "{err}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: unmotion 4\n");
}

#[tokio::test]
async fn unstyle_removes_one_key_or_step_and_keeps_the_rest() {
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_steps(dir.path()).await;
    let before = pages(&cfg).await;
    let run = |args: &[&str]| {
        let mut cmd = karb();
        cmd.args(["pages", "unstyle"])
            .args(args)
            .arg("--config")
            .arg(&cfg);
        cmd.assert()
    };
    // A dry run, a type and a step that are not there write nothing.
    run(&["--key", "size", "--dry-run"])
        .success()
        .stdout("page a: cleared 2\n");
    run(&["--key", "size", "--type", "box"])
        .success()
        .stdout("");
    run(&["--key", "surface", "--value", "tone-5"])
        .success()
        .stdout("");
    run(&["--key", "colour"]).failure();
    assert_eq!(pages(&cfg).await, before);
    run(&["--key", "size", "--value", "2xl"])
        .success()
        .stdout("page a: cleared 1\n");
    let rows = pages(&cfg).await;
    let mut want: serde_json::Value = serde_json::from_str(&before[0].1).unwrap();
    want["doc"]["sections"][0]["blocks"][0]["style"] = serde_json::json!({"space_after": "l"});
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert_eq!(a, want);
    assert_eq!(rows[1], before[1], "b untouched");
}

// ---- The badge (#670 package 2) ----

async fn seed_badges(dir: &Path) -> PathBuf {
    use serde_json::json;
    let cfg = write_config(dir);
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    state
        .commands
        .run(&ctx, "settings.update", on)
        .await
        .unwrap();
    let a = json!({"sections": [{"blocks": [
        {"id": "n", "type": "badge", "variant": "number", "props": {"text": "۱"},
            "style": {"size": "lg", "surface": "tone-1", "space_after": "l"}},
        {"id": "b", "type": "box", "props": {}, "children": [
            {"id": "h", "type": "heading", "props": {"text": "تیتر", "level": 2}},
            {"id": "s", "type": "badge", "props": {"text": "نو", "href": "/x"}, "style": {"fill": "outline"}}]}
    ]}]});
    let b = json!({"sections": [{"blocks": [
        {"id": "t", "type": "text", "props": {"markdown": "یک"}}]}]});
    for (slug, doc) in [("a", a), ("b", b)] {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        state
            .commands
            .run(&ctx, "page.create", json!({"data": page}))
            .await
            .unwrap();
    }
    state.pool.close().await;
    cfg
}

#[tokio::test]
async fn unbadge_turns_badges_into_paragraphs() {
    karb_core::site::node::write_look_in_tests();
    use serde_json::json;
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_badges(dir.path()).await;
    let before = pages(&cfg).await;
    karb()
        .args(["pages", "unbadge", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("page a: unbadged 2\n");
    let rows = pages(&cfg).await;
    assert_eq!((rows[0].2, rows[1].2), (2, 1), "one new version for a");
    assert_eq!(rows[1], before[1], "b untouched");
    let a: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    let blocks = &a["doc"]["sections"][0]["blocks"];
    assert_eq!(
        blocks[0],
        json!({"id": "n", "type": "paragraph", "variant": "marker", "props": {"text": "۱"},
            "style": {"size": "lg", "space_after": "l"}})
    );
    assert_eq!(blocks[1]["children"][0]["id"], "h");
    assert_eq!(
        blocks[1]["children"][1],
        json!({"id": "s", "type": "paragraph", "variant": "marker",
            "props": {"text": "نو", "href": "/x"}})
    );
    // A second run finds nothing.
    karb()
        .args(["pages", "unbadge", "--config"])
        .arg(&cfg)
        .assert()
        .success()
        .stdout("");
}

#[tokio::test]
async fn unbadge_dry_run_writes_nothing() {
    karb_core::site::node::write_look_in_tests();
    let _one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let cfg = seed_badges(dir.path()).await;
    let before = pages(&cfg).await;
    let out = karb()
        .args(["pages", "unbadge", "--dry-run", "--config"])
        .arg(&cfg)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "page a: unbadged 2\n");
    assert_eq!(pages(&cfg).await, before);
}
