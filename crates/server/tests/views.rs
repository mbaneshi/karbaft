//! The dashboard's views (UI primitives stage 6b-1, #670; the operator
//! home's views, #804): seventeen view Definitions as data, seven dashboard
//! reads, `GET /v1/views` and `GET /v1/sources/{name}`, and the dashboard's
//! copy of the served list.
#![cfg(all(feature = "leads", feature = "shop"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    definition::check_schema,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use tower::ServiceExt;

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    cookie: String,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let pw = password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &pw, "admin")
            .await
            .unwrap(),
    );
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": pw}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    T {
        app,
        state,
        admin,
        cookie,
        _dir: dir,
    }
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn get(&self, uri: &str, signed_in: bool) -> (StatusCode, String) {
        let mut r = Request::get(uri);
        if signed_in {
            r = r.header(header::COOKIE, &self.cookie);
        }
        let res = self
            .app
            .clone()
            .oneshot(r.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let b = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&b).into_owned())
    }

    async fn json(&self, uri: &str) -> Value {
        let (s, body) = self.get(uri, true).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {body}");
        serde_json::from_str(&body).unwrap()
    }
}

fn views_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../views/src/views")
}

#[tokio::test]
async fn the_views_route_lists_every_view_as_a_definition() {
    let t = setup().await;
    let body = t.json("/v1/views").await;
    let views = body["views"].as_array().unwrap();
    assert_eq!(views.len(), 47);
    let types: Vec<&str> = views.iter().map(|v| v["type"].as_str().unwrap()).collect();
    let mut sorted = types.clone();
    sorted.sort();
    assert_eq!(types, sorted);
    for v in views {
        let t = &v["type"];
        assert_eq!(v["kind"], "view", "{t}");
        assert_eq!(v["region"], "dashboard", "{t}");
        assert!(check_schema(&v["schema"]).is_empty(), "{t}");
        assert!(!v["variants"].as_array().unwrap().is_empty(), "{t}");
        assert!(!v["fixtures"].as_array().unwrap().is_empty(), "{t}");
    }
    let reads: Vec<&str> = body["reads"]
        .as_array()
        .unwrap()
        .iter()
        // A module's own are listed in core's `debt_guard` (NAMED_READS).
        .filter(|r| r["route"] != "GET /v1/reads/{name}")
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        reads,
        [
            "bazdid.clicks",
            "bazdid.devices",
            "bazdid.live",
            "bazdid.overview",
            "bazdid.pages",
            "bazdid.paths",
            "bazdid.places",
            "bazdid.sources",
            "daftar.browse",
            "daftar.row",
            "entities.list",
            "entities.row",
            "fleet.requests",
            "fleet.status",
            "inbox.waiting",
            "wallet.status"
        ]
    );
    assert_eq!(t.get("/v1/views", false).await.0, StatusCode::UNAUTHORIZED);
    let mut files: Vec<String> = std::fs::read_dir(views_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    let mut named: Vec<String> = karb_server::views::DEFINITIONS
        .iter()
        .map(|(t, _)| format!("{t}.json"))
        .collect();
    named.sort();
    assert_eq!(files, named);
    for (type_, json) in karb_server::views::DEFINITIONS {
        let on_disk = std::fs::read_to_string(views_dir().join(format!("{type_}.json"))).unwrap();
        assert_eq!(on_disk, json, "{type_}");
        let v: Value = serde_json::from_str(json).unwrap();
        assert_eq!(v["type"], type_);
    }
}

#[tokio::test]
async fn the_views_route_carries_no_row_value() {
    let t = setup().await;
    let name = format!("نام-یگانه-{}", std::process::id());
    t.run(
        "lead.create",
        json!({"data": {"name": name, "phone": "09120000000", "message": "پیام",
                        "consent": true, "page": "x", "status": "new"}}),
    )
    .await;
    let (s, body) = t.get("/v1/views", true).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!body.contains(&name));
    let v: Value = serde_json::from_str(&body).unwrap();
    let mut stack = vec![&v];
    while let Some(x) = stack.pop() {
        match x {
            Value::Object(o) => {
                // A ranking's literal fixture rows (report-panel) are gallery data.
                assert!(!o.contains_key("rows") || o.contains_key("keyLabel"));
                assert!(!o.contains_key("items"));
                // A schema's `items` is a JSON Schema keyword, not a value.
                stack.extend(o.iter().filter(|(k, _)| *k != "schema").map(|(_, v)| v));
            }
            Value::Array(a) => stack.extend(a),
            _ => {}
        }
    }
}

#[tokio::test]
async fn a_public_source_reads_for_a_signed_in_person() {
    let t = setup().await;
    for (slug, at) in [
        ("one", "2026-12-01T08:00:00.000Z"),
        ("two", "2026-12-02T08:00:00.000Z"),
    ] {
        let p = json!({"slug": slug, "title": slug, "body": "متن", "published": true,
                       "published_at": at});
        t.run("post.create", json!({"data": p})).await;
    }
    let body = t.json("/v1/sources/site.posts?limit=1").await;
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    let declared = karb_core::site::source::source("site.posts")
        .unwrap()
        .1
        .fields;
    for k in items[0].as_object().unwrap().keys() {
        assert!(declared.contains(&k.as_str()), "{k}");
    }
    assert_eq!(items[0]["slug"], "two");
    let where_ = "%7B%22nope%22%3A1%7D";
    let (s, b) = t
        .get(&format!("/v1/sources/site.posts?where={where_}"), true)
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(b.contains("/bind/where/nope"), "{b}");
    let (s, b) = t.get("/v1/sources/site.posts?limit=0", true).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(b.contains("/bind/limit"), "{b}");
    assert_eq!(
        t.get("/v1/sources/nope.x", true).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        t.get("/v1/sources/site.posts", false).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        t.get("/v1/sources/shop.products", true).await.0,
        StatusCode::OK
    );
    t.run(
        "modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    assert_eq!(
        t.get("/v1/sources/shop.products", true).await.0,
        StatusCode::NOT_FOUND
    );
}

/// `(method, path)` of every `/v1` route, read from `api/mod.rs` and the
/// group files (as `bot_api.rs` does), and the addresses of the shared program
/// of notices, which is built in.
fn v1_routes() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let registry = std::fs::read_to_string(root.join("api/mod.rs")).unwrap();
    let groups = registry.split("const GROUPS").nth(1).unwrap();
    let groups = groups.split("];").next().unwrap();
    let notices = include_str!("../../notices/src/lib.rs").lines();
    let own = notices.filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix('"'));
    let own = own.filter(|p| p.starts_with("/v1/"));
    let mut out: Vec<(String, String)> = own.map(|p| ("GET".into(), p.into())).collect();
    for entry in groups.split(',').map(str::trim) {
        let Some(path) = entry
            .strip_suffix("routes")
            .map(|p| p.trim_end_matches(':'))
        else {
            continue;
        };
        let file = match path.strip_prefix("crate::") {
            Some(rest) => root.join(format!("{}.rs", rest.split("::").next().unwrap())),
            None => {
                let module = path.split("::").next().unwrap();
                let module = module.rsplit(char::is_whitespace).next().unwrap();
                root.join(format!("api/{module}.rs"))
            }
        };
        let src = std::fs::read_to_string(&file).unwrap();
        for chunk in src.split(".route(").skip(1) {
            let Some(p) = chunk.split('"').nth(1) else {
                continue;
            };
            let rest = &chunk[..chunk.find(')').unwrap_or(chunk.len())];
            for m in ["get", "post", "put", "patch", "delete"] {
                if rest.contains(&format!("{m}(")) {
                    out.push((m.to_uppercase(), format!("/v1{p}")));
                }
            }
        }
    }
    // Daftar's, those a read may name: each a GET.
    let daftar = include_str!("../../daftar/src/part.rs").lines();
    let own = daftar.filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix('"'));
    let own = own.filter(|p| p.starts_with("/v1/daftar/tables"));
    out.extend(own.map(|p| ("GET".to_owned(), p.to_owned())));
    // The addresses `karb-views` declares, and the control room's status,
    // each a GET.
    for file in [
        "../../views/src/addresses.rs",
        "../../modules/fleet/src/status.rs",
    ] {
        let src = std::fs::read_to_string(root.join(file)).unwrap();
        for chunk in src.split("fn path(&self) -> &'static str {").skip(1) {
            out.push((
                "GET".to_owned(),
                chunk.split('"').nth(1).unwrap().to_owned(),
            ));
        }
    }
    out
}

#[tokio::test]
async fn a_dashboard_read_names_a_route_that_exists() {
    let t = setup().await;
    let routes = v1_routes();
    for r in karb_core::view::reads_json() {
        let route = r["route"].as_str().unwrap();
        let (method, path) = route.split_once(' ').unwrap();
        // A named read has no line of its own in the route table: ask it.
        if method == "GET" && path.starts_with("/v1/reads/") && !path.ends_with('}') {
            t.json(path).await;
            continue;
        }
        assert!(
            routes.iter().any(|(m, p)| m == method && p == path),
            "{route} is not a route"
        );
    }
    t.json("/v1/bazdid/overview?from=2026-12-01&to=2026-12-14")
        .await;
    t.run(
        "lead.create",
        json!({"data": {"name": "x", "phone": "09120000000", "message": "m",
                        "consent": true, "page": "x", "status": "new"}}),
    )
    .await;
    let page = t.json("/v1/daftar/tables/leads_lead/rows").await;
    let key = page["rows"][0]["key"].as_str().unwrap().to_owned();
    t.json(&format!("/v1/daftar/tables/leads_lead/rows/{key}"))
        .await;
}

/// Two sites may start in one process at the same moment.
#[test]
fn boots_at_the_same_moment_register_each_view_once() {
    let start = std::sync::Barrier::new(8);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                start.wait();
                karb_server::views::install().unwrap();
            });
        }
    });
    assert_eq!(karb_core::view::views_json().len(), 47);
}

#[tokio::test]
async fn the_dashboard_copy_of_the_views_is_current() {
    // A module's reads are listed when a site starts: without one this test
    // would say what another test of this program happened to start before it.
    let _t = setup().await;
    // And the server's own reads only: the modules' depend on the build.
    let mut reads = karb_core::view::reads_json();
    reads.retain(|r| r["route"] != "GET /v1/reads/{name}");
    let body = json!({"views": karb_core::view::views_json(), "reads": reads});
    let text = serde_json::to_string_pretty(&body).unwrap() + "\n";
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/e2e/fixtures/views.json");
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        on_disk == text,
        "web/dashboard/e2e/fixtures/views.json is not current: run UPDATE_FIXTURES=1 cargo test -p karb-server --test views"
    );
}

/// The browser tests draw the shop from `e2e/fixtures/shop.json`: each type's
/// schema as the site serves it today, not as somebody copied it once.
#[tokio::test]
async fn the_dashboard_copy_of_the_shop_schemas_is_current() {
    let t = setup().await;
    let served = t.json("/v1/modules").await;
    let shop = served
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "shop")
        .expect("the shop module");
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/e2e/fixtures/shop.json");
    let on_disk: serde_json::Map<String, Value> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let now: serde_json::Map<String, Value> = on_disk
        .keys()
        .map(|kind| {
            let entity = shop["entities"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["type"] == *kind)
                .unwrap_or_else(|| panic!("the shop has no {kind}"));
            (kind.clone(), entity["schema"].clone())
        })
        .collect();
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
        return;
    }
    assert!(
        on_disk == now,
        "web/dashboard/e2e/fixtures/shop.json is not current: run UPDATE_FIXTURES=1 cargo test -p karb-server --test views"
    );
}

/// Both are addresses, so a query key sent twice is refused and named. A key
/// sent once is taken as before.
#[tokio::test]
async fn the_views_and_their_reads_refuse_a_query_key_sent_twice() {
    let t = setup().await;
    for uri in ["/v1/views?a=1&a=2", "/v1/reads/crm.sales_numbers?a=1&a=2"] {
        let (status, body) = t.get(uri, true).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}: {body}");
        let problem: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(problem["error_codes"]["/a"], "invalid", "{uri}: {body}");
    }
    t.json("/v1/views?a=1").await;
}

#[test]
fn the_grid_is_offered_as_it_was_before_the_new_widths() {
    karb_server::views::install().unwrap();
    let offers = karb_core::view::offers();
    let (grid, _) = offers.iter().find(|(d, _)| d.type_ == "view-grid").unwrap();
    let was = |prop: &str| {
        let p = &grid.schema["properties"][prop];
        json!([p["enum"], p["x-labels"]])
    };
    assert_eq!(was("min"), json!([["card", "wide"], ["کارت", "پهن"]]));
    assert_eq!(
        was("gap"),
        json!([["s", "m", "l"], ["کم", "میانه", "زیاد"]])
    );
}

#[tokio::test]
async fn a_visit_read_names_only_what_its_route_answers() {
    let t = setup().await;
    let mut checked = 0;
    for (_, r) in karb_server::views::reads()
        .iter()
        .filter(|(owner, _)| *owner == "bazdid")
    {
        assert_eq!(r.permission, "analytics:read", "{}", r.name);
        let path = r.route.strip_prefix("GET ").unwrap();
        // Every visit route but the live one asks for its days.
        let days = "?from=2026-12-01&to=2026-12-14";
        let asked = if r.name == "bazdid.live" {
            path.to_owned()
        } else {
            format!("{path}{days}")
        };
        let body = t.json(&asked).await;
        // The overview's item is made by the dashboard from a nested answer, and so are
        // the sources' totals per kind, the pages visits began and ended on and the places
        // by country and province, all from `rows`: all wait for the server to make them.
        if r.name == "bazdid.overview" {
            checked += 1;
            continue;
        }
        for f in r.fields {
            let made = [
                ("bazdid.sources", "kinds"),
                ("bazdid.pages", "entries"),
                ("bazdid.pages", "exits"),
                ("bazdid.places", "countries"),
                ("bazdid.places", "provinces"),
            ];
            if made.contains(&(r.name, *f)) {
                continue;
            }
            assert!(body.get(f).is_some(), "{}: {path} answers no {f}", r.name);
        }
        assert_eq!(
            t.get(&asked, false).await.0,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
        checked += 1;
    }
    assert_eq!(checked, 8);
}
