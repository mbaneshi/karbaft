//! The two ready roles walk everything: every command, every record type,
//! every table of the data browser and every dashboard route. Each role is
//! refused all of it except what is listed here, so a new command, table or
//! route fails this test until someone says who may reach it.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use tower::ServiceExt;

/// Dashboard GET routes any signed-in user may open: their own account, the
/// site's name, and lists that show each caller only what they may read.
const ANYONE: &[&str] = &[
    "/auth/me",
    "/commands",
    "/inbox",
    "/modules",
    "/views",
    "/site/info",
    "/version",
    "/daftar/tables",
    // Only the caller's own.
    "/bot/links",
    "/agent/tools",
    // Asked before anyone signs in: which ways in the site offers.
    "/auth/methods",
    // Public content, as a page reads it.
    "/sources/{name}",
];

/// GET routes a role opens beside [`ANYONE`].
const SECRETARY_ROUTES: &[&str] = &["/end-users"];
const WRITER_ROUTES: &[&str] = &[
    "/compositions/shipped",
    "/compositions/{type}/uses",
    "/storage/files",
    "/storage/quota",
    "/storage/files/{id}/download",
    "/storage/files/{id}/preview",
    "/storage/files/{id}/shares",
    "/changesets/{id}/preview/{page_id}",
];

/// GET routes outside the walk: machine doors with their own credentials.
const NOT_A_SCREEN: &[&str] = &["/fleet/checkin", "/pay/callback"];

struct T {
    app: Router,
    state: AppState,
    _dir: tempfile::TempDir,
}

fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| format!("pw-{}-roles", std::process::id()))
        .clone()
}

async fn site() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    T {
        app,
        state,
        _dir: dir,
    }
}

async fn send(t: &T, method: &str, uri: &str, cookie: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A signed-in user of `role`: the cookie.
async fn signed_in(t: &T, role: &str) -> String {
    create_user(&t.state.pool, role, &test_password(), role)
        .await
        .unwrap();
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": role, "password": test_password()}).to_string(),
        ))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

/// The commands `perms` may run, by each command's own permission.
fn reachable(t: &T, perms: &[&str]) -> BTreeSet<String> {
    t.state
        .commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| perms.contains(&c["permission"].as_str().unwrap()))
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

/// What a role must never get, whatever its list says.
fn owners_only(name: &str) -> bool {
    let start = [
        "users.",
        "settings.",
        "modules.",
        "mcp.",
        "engine.",
        "job.",
        "notify.",
        "outbox.",
        "plans.",
        "wallet.",
        "fleet",
        "changeset.",
        "proposal.",
    ];
    start.iter().any(|s| name.starts_with(s)) || name.ends_with(".erase")
}

async fn refused_commands(t: &T, cookie: &str, allowed: &BTreeSet<String>) {
    let all = t.state.commands.list();
    for c in all.as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        if allowed.contains(name) {
            assert!(!owners_only(name), "a role reaches {name}");
            continue;
        }
        let uri = format!("/v1/commands/{name}");
        let (status, body) = send(t, "POST", &uri, cookie, json!({})).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{name}: {body}");
    }
}

/// Every record type and every data-browser table outside the role's reads.
async fn refused_records(t: &T, cookie: &str, perms: &[&str]) {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    let (status, listed) = send(t, "GET", "/v1/daftar/tables", cookie, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    let listed: BTreeSet<&str> = listed["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    for table in &tables {
        let uri = format!("/v1/daftar/tables/{table}/rows");
        let (status, body) = send(t, "GET", &uri, cookie, Value::Null).await;
        if listed.contains(table.as_str()) {
            continue;
        }
        assert!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "{table}: {status} {body}"
        );
    }
    for kernel in ["users", "event_log", "settings", "sessions", "roles"] {
        assert!(!listed.contains(kernel), "{kernel} is listed");
    }
    let commands = t.state.commands.list();
    let types: BTreeSet<&str> = commands
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str().unwrap().strip_suffix(".create"))
        .collect();
    assert!(types.len() > 10, "{types:?}");
    for type_ in types {
        let may = perms.contains(&format!("{type_}:read").as_str());
        let uri = format!("/v1/entities/{type_}");
        let (status, body) = send(t, "GET", &uri, cookie, Value::Null).await;
        if may {
            assert_eq!(status, StatusCode::OK, "{type_}: {body}");
        } else {
            assert!(
                status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
                "{type_}: {status} {body}"
            );
        }
    }
}

/// Every GET route the dashboard's source declares.
fn get_routes() -> BTreeSet<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut files: Vec<String> = std::fs::read_dir(format!("{dir}/api"))
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    files.push(std::fs::read_to_string(format!("{dir}/pay.rs")).unwrap());
    let mut out = BTreeSet::new();
    for source in files {
        for after in source.split(".route(").skip(1) {
            let Some((_, rest)) = after.split_once('"') else {
                continue;
            };
            let Some((path, methods)) = rest.split_once('"') else {
                continue;
            };
            let methods = methods.trim_start_matches(|c: char| c == ',' || c.is_whitespace());
            if methods.starts_with("get(") {
                out.insert(path.to_owned());
            }
        }
    }
    assert!(out.len() > 40, "{out:?}");
    out
}

/// A route with something in each of its places. `None` where no real value
/// exists to try.
fn filled(path: &str) -> String {
    let type_ = if path.starts_with("/compositions") {
        "section"
    } else if path.starts_with("/entities") {
        "lead"
    } else {
        "page"
    };
    path.replace("{type}", type_)
        .replace("{table}", "users")
        .replace("{group}", "theme")
        .replace("{lang}", "en")
        .replace("{page_id}", "x")
        .replace("{key}", "x")
        .replace("{id}", "x")
        .replace("{name}", "x")
}

async fn walk_routes(t: &T, cookie: &str, allowed: &[&str]) {
    for path in get_routes() {
        if ANYONE.contains(&path.as_str()) || NOT_A_SCREEN.contains(&path.as_str()) {
            continue;
        }
        let may = allowed.contains(&path.as_str());
        let query = match path.as_str() {
            "/plans/entitlements" => "?subject=x",
            _ => "",
        };
        let uri = format!("/v1{}{query}", filled(&path));
        let (status, body) = send(t, "GET", &uri, cookie, Value::Null).await;
        if may {
            assert_ne!(status, StatusCode::FORBIDDEN, "{path}: {body}");
        } else if path.starts_with("/entities") {
            continue; // walked per type above
        } else if path == "/fleet/status" {
            // Not the control room: there is no such address at all.
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {body}");
        } else {
            assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {body}");
        }
    }
}

/// The writes that are not commands.
async fn refused_writes(t: &T, cookie: &str) {
    for (method, uri, body) in [
        (
            "POST",
            "/v1/daftar/reveal",
            json!({"table": "users", "key": "x", "column": "phone"}),
        ),
        ("POST", "/v1/daftar/export", json!({"table": "users"})),
        ("POST", "/v1/daftar/query", json!({"sql": "SELECT 1"})),
        (
            "PUT",
            "/v1/storage/quota",
            json!({"subject_id": "site", "max_bytes": 1}),
        ),
        ("POST", "/v1/theme/derive", json!({})),
        ("POST", "/v1/colleagues/x/off", json!({})),
        ("POST", "/v1/theme/preview", json!({})),
        ("POST", "/v1/end-users/x/erase", json!({})),
        ("POST", "/v1/changesets/x/approve", json!({})),
        ("POST", "/v1/plans/purchases/x/refund", json!({})),
        ("POST", "/v1/wallet/topup", json!({})),
        ("POST", "/v1/onboarding/confirm/x", json!({})),
        ("POST", "/v1/bot/link-codes", json!({})),
        ("POST", "/v1/agent/chat", json!({"text": "x"})),
    ] {
        let (status, got) = send(t, method, uri, cookie, body).await;
        assert!(
            status == StatusCode::FORBIDDEN || status == StatusCode::UNPROCESSABLE_ENTITY,
            "{method} {uri}: {status} {got}"
        );
        if status == StatusCode::UNPROCESSABLE_ENTITY {
            panic!("{method} {uri} read the body before the permission: {got}");
        }
    }
}

#[tokio::test]
async fn a_secretary_reaches_requests_customers_appointments_orders_and_nothing_else() {
    let t = site().await;
    let cookie = signed_in(&t, "secretary").await;
    let perms = karb_server::colleagues::SECRETARY;
    let allowed = reachable(&t, perms);
    for name in ["lead.update", "crm_contact.create", "appointment.book"] {
        assert!(allowed.contains(name), "{name}");
    }
    for name in ["page.create", "post.create", "lead.erase", "users.add"] {
        assert!(!allowed.contains(name), "{name}");
    }
    refused_commands(&t, &cookie, &allowed).await;
    refused_records(&t, &cookie, perms).await;
    walk_routes(&t, &cookie, SECRETARY_ROUTES).await;
    refused_writes(&t, &cookie).await;
}

#[tokio::test]
async fn a_writer_reaches_pages_posts_and_media_and_no_customer_data() {
    let t = site().await;
    let cookie = signed_in(&t, "writer").await;
    let perms = karb_server::colleagues::WRITER;
    let allowed = reachable(&t, perms);
    for name in ["page.create", "post.update", "document.revert"] {
        assert!(allowed.contains(name), "{name}");
    }
    for p in perms {
        let customers = [
            "lead",
            "crm",
            "booking",
            "end_user",
            "shop_request",
            "shop_order",
        ];
        assert!(!customers.iter().any(|c| p.starts_with(c)), "{p}");
    }
    refused_commands(&t, &cookie, &allowed).await;
    refused_records(&t, &cookie, perms).await;
    walk_routes(&t, &cookie, WRITER_ROUTES).await;
    refused_writes(&t, &cookie).await;
    // Media: the site's own files, never another person's.
    for uri in [
        "/v1/storage/files?subject=someone",
        "/v1/storage/quota?subject=someone",
    ] {
        let (status, _) = send(&t, "GET", uri, &cookie, Value::Null).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
}

#[tokio::test]
async fn the_owner_still_reaches_what_the_roles_cannot() {
    let t = site().await;
    let cookie = signed_in(&t, "admin").await;
    for uri in [
        "/v1/analytics",
        "/v1/bazdid/live",
        "/v1/daftar/tables/users/rows",
        "/v1/storage/files?subject=someone",
    ] {
        let (status, body) = send(&t, "GET", uri, &cookie, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// The dashboard's menu tests read the two roles from this file.
#[test]
fn the_dashboard_knows_the_same_roles() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../web/dashboard/src/lib/roles.json"
    );
    let held: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(
        held,
        json!({
            "secretary": karb_server::colleagues::SECRETARY,
            "writer": karb_server::colleagues::WRITER,
        })
    );
}

#[tokio::test]
async fn a_draft_post_is_the_writers_to_see_and_not_the_secretarys() {
    let t = site().await;
    let writer = signed_in(&t, "writer").await;
    let secretary = signed_in(&t, "secretary").await;
    let body = json!({"data": {"title": "پیش‌نویس نمونه", "slug": "draft-sample",
        "body": "متن نمونه", "published": false}});
    let (status, made) = send(&t, "POST", "/v1/commands/post.create", &writer, body).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, seen) = send(&t, "GET", "/v1/entities/post", &writer, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{seen}");
    assert!(seen.to_string().contains("draft-sample"), "{seen}");
    let (status, got) = send(&t, "GET", "/v1/entities/post", &secretary, Value::Null).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{got}");
}
