//! The owner setup link end to end (#201, RFC §10): `karb user create-owner
//! <name> --setup-link` prints only the token; `POST /v1/auth/setup` sets the
//! first password with it once and signs the owner in.

use assert_cmd::Command;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{self, create_user, issue_setup_link},
    config::Config,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tower::ServiceExt;

/// The password these tests set: made per run, so no fixed password sits in the source.
static PASS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut s = std::process::id().to_string();
    s.push('-');
    s.push_str(&nanos.to_string());
    s
});

async fn site() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (app, state, dir)
}

async fn setup(app: &Router, token: &str, password: &str) -> (StatusCode, Value, Option<String>) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"token": token, "password": password}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    )
}

#[tokio::test]
async fn api_setup_sets_password_then_login_works() {
    let (app, state, _d) = site().await;
    let user = create_user(&state.pool, "owner", "nobody-knows-1", "admin")
        .await
        .unwrap();
    let token = issue_setup_link(&state.pool, &user.sub, Duration::from_secs(3600))
        .await
        .unwrap();

    let (s, body, cookie) = setup(&app, &token, &PASS).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["username"], "owner");
    let cookie = cookie.expect("signed in");
    assert!(cookie.starts_with("karb_session="), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    auth::login(&state.pool, "owner", &PASS).await.unwrap();

    // Once only.
    let (s, body, cookie) = setup(&app, &token, "second-pass-2").await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "auth.link_invalid");
    assert!(cookie.is_none());
}

#[tokio::test]
async fn api_setup_refuses_expired_weak_and_unknown() {
    let (app, state, _d) = site().await;
    let user = create_user(&state.pool, "owner", "nobody-knows-1", "admin")
        .await
        .unwrap();
    let live = issue_setup_link(&state.pool, &user.sub, Duration::from_secs(3600))
        .await
        .unwrap();
    let dead = issue_setup_link(&state.pool, &user.sub, Duration::ZERO)
        .await
        .unwrap();

    let (s, body, _) = setup(&app, &dead, &PASS).await;
    assert_eq!(s, StatusCode::GONE, "{body}");
    assert_eq!(body["code"], "auth.link_expired");

    let (s, body, _) = setup(&app, &live, "short").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "auth.weak_password");

    let (s, body, _) = setup(&app, "made-up", &PASS).await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "auth.link_invalid");

    // The weak attempt did not use the link up.
    let (s, _, _) = setup(&app, &live, &PASS).await;
    assert_eq!(s, StatusCode::OK);
}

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

#[tokio::test]
async fn cli_create_owner_prints_only_the_token() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    // Exactly the job runner's call (deploy/karb-job-runner).
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "--config"])
        .arg(&cfg)
        .args(["owner", "--setup-link"])
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let token = stdout.strip_suffix('\n').expect("one line");
    assert!(!token.contains(char::is_whitespace), "{stdout:?}");
    assert!(
        token.len() >= 43
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "only the token: {stdout:?}"
    );
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stderr.contains(token), "the token is never logged");

    let (app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let expires: String = sqlx::query_scalar("SELECT expires_at FROM setup_link")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let expires = chrono::DateTime::parse_from_rfc3339(&expires).unwrap();
    let hours = (expires.to_utc() - chrono::Utc::now()).num_minutes() as f64 / 60.0;
    assert!((71.9..=72.0).contains(&hours), "TTL is 72 hours: {hours}");

    let (s, body, _) = setup(&app, token, &PASS).await;
    assert_eq!(s, StatusCode::OK, "{body}");

    // A second owner by the same name is refused; nothing is printed.
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "owner", "--setup-link", "--config"])
        .arg(&cfg)
        .assert()
        .failure()
        .get_output()
        .clone();
    assert!(out.stdout.is_empty());
}

/// #355: `karb user setup-link` as the job runner's `relink` verb calls it.
#[tokio::test]
async fn cli_setup_link_replaces_an_unused_link_and_refuses_an_active_owner() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let run = |args: &[&str]| {
        Command::cargo_bin("karb")
            .unwrap()
            .args(["user"])
            .args(args)
            .arg("--config")
            .arg(&cfg)
            .output()
            .unwrap()
    };
    let first = run(&["create-owner", "owner", "--setup-link"]);
    let first = String::from_utf8(first.stdout).unwrap();
    let first = first.trim_end();

    // Exactly the job runner's call (deploy/karb-job-runner).
    let out = run(&["setup-link", "owner"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let token = stdout.strip_suffix('\n').expect("one line");
    assert!(
        token.len() >= 43
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "only the token: {stdout:?}"
    );
    assert_ne!(token, first);
    assert!(!String::from_utf8(out.stderr).unwrap().contains(token));

    let (app, _state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let (s, body, _) = setup(&app, first, &PASS).await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "the old link is dead: {body}");
    let (s, body, _) = setup(&app, token, &PASS).await;
    assert_eq!(s, StatusCode::OK, "{body}");

    // The owner is in: exit 3, nothing on stdout.
    let out = run(&["setup-link", "owner"]);
    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    // An unknown user is an ordinary failure, not the "needs no link" code.
    let out = run(&["setup-link", "nobody"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
}

/// Each command's `--help` shows its own text and not its neighbour's.
#[test]
fn cli_help_of_the_two_link_commands_is_each_its_own() {
    let help = |cmd: &str| {
        let out = Command::cargo_bin("karb")
            .unwrap()
            .args(["user", cmd, "--help"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let create = help("create-owner");
    assert!(create.contains("Add the site's owner"), "{create}");
    assert!(!create.contains("Replace an owner's unused"), "{create}");
    let link = help("setup-link");
    assert!(link.contains("Replace an owner's unused"), "{link}");
    assert!(!link.contains("Add the site's owner"), "{link}");
}

#[test]
fn cli_create_owner_needs_setup_link() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "owner", "--config"])
        .arg(&cfg)
        .assert()
        .failure();
}

/// #192: `create-owner --phone` makes the owner with a verified phone, so
/// the owner signs in by code; no setup link is needed and none is printed.
#[tokio::test]
async fn cli_create_owner_with_a_phone_needs_no_link() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args([
            "user",
            "create-owner",
            "owner",
            "--phone",
            "+989121234567",
            "--config",
        ])
        .arg(&cfg)
        .assert()
        .success()
        .get_output()
        .clone();
    assert!(out.stdout.is_empty(), "no token without --setup-link");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        !stderr.contains("9121234567"),
        "no number in the log: {stderr}"
    );
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let phone: Option<String> =
        sqlx::query_scalar("SELECT phone FROM users WHERE username = 'owner'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(phone.as_deref(), Some("09121234567"));
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(links, 0);
}

#[tokio::test]
async fn cli_create_owner_with_a_phone_and_a_link_prints_the_token() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args([
            "user",
            "create-owner",
            "owner",
            "--phone",
            "09121234567",
            "--setup-link",
            "--config",
        ])
        .arg(&cfg)
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.trim().len() >= 43, "{stdout:?}");
}

#[test]
fn cli_create_owner_refuses_a_bad_phone_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    Command::cargo_bin("karb")
        .unwrap()
        .args([
            "user",
            "create-owner",
            "owner",
            "--phone",
            "021-1234",
            "--config",
        ])
        .arg(&cfg)
        .assert()
        .failure();
    // The name is still free.
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "owner", "--setup-link", "--config"])
        .arg(&cfg)
        .assert()
        .success();
}

/// #192 break-glass: `user set-phone <username> <phone>` on the host.
#[tokio::test]
async fn cli_set_phone() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "owner", "--setup-link", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "set-phone", "owner", "۰۹۱۲۱۲۳۴۵۶۷", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "set-phone", "nobody", "09121234567", "--config"])
        .arg(&cfg)
        .assert()
        .failure();
    let (_app, state) = build_app(Config::load(&cfg).unwrap()).await.unwrap();
    let phone: Option<String> =
        sqlx::query_scalar("SELECT phone FROM users WHERE username = 'owner'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(phone.as_deref(), Some("09121234567"));
}

fn portuguese_config(dir: &Path) -> PathBuf {
    let path = write_config(dir);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}country = \"PT\"\n")).unwrap();
    path
}

async fn users(dir: &Path) -> Vec<(String, Option<String>)> {
    let pool = karb_core::db::open(&dir.join("data")).await.unwrap();
    sqlx::query_as("SELECT username, phone FROM users ORDER BY username")
        .fetch_all(&pool)
        .await
        .unwrap()
}

fn karb(args: &[&str], cfg: &Path) -> assert_cmd::assert::Assert {
    Command::cargo_bin("karb")
        .unwrap()
        .args(args)
        .arg("--config")
        .arg(cfg)
        .assert()
}

/// Before the first start the database has not heard of the config's country:
/// the host commands follow the config all the same.
#[tokio::test]
async fn host_commands_follow_the_configs_country_before_the_first_start() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = portuguese_config(dir.path());
    karb(
        &["user", "create-owner", "owner", "--phone", "+351912345678"],
        &cfg,
    )
    .success();
    assert_eq!(
        users(dir.path()).await,
        [("owner".to_owned(), Some("+351912345678".to_owned()))]
    );

    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb(&["user", "create-owner", "owner", "--setup-link"], &cfg).success();
    let cfg = portuguese_config(dir.path());
    karb(&["user", "set-phone", "owner", "912345678"], &cfg).success();
    assert_eq!(
        users(dir.path()).await[0].1.as_deref(),
        Some("+351912345678")
    );
}

/// An owner is made whole or not at all.
#[tokio::test]
async fn create_owner_with_a_taken_phone_leaves_no_user() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    karb(
        &["user", "create-owner", "owner", "--phone", "09121234567"],
        &cfg,
    )
    .success();
    karb(
        &["user", "create-owner", "second", "--phone", "09121234567"],
        &cfg,
    )
    .failure();
    let names: Vec<String> = users(dir.path()).await.into_iter().map(|u| u.0).collect();
    assert_eq!(names, ["owner"]);
}
