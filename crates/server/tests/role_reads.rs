//! What each role may read on the dashboard's own routes, in one table.
//!
//! The rows are every `GET` route the API declares (a test reads the sources
//! and fails when one has no row). The columns are a secretary, a writer and
//! a signed-in person whose role holds nothing; the administrator opens all
//! of them. A route is `Open` to a role when it answers and `Closed` when it
//! is refused with 403.

mod ready_list;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    capability::Capabilities,
    config::Config,
    ctx::Ctx,
    module::Module,
    proposal::{NewProposal, Provenance},
};
use karb_server::app::build_app_with;
use karb_site::SiteModule;
use karb_site::changeset::Op;
use serde_json::{Value, json};
use tower::ServiceExt;

/// The ready roles as the server writes them, and a role that holds nothing.
fn held_roles() -> [(&'static str, Vec<&'static str>); 4] {
    let listed = |name| (name, ready_list::role(name));
    [
        listed("secretary"),
        listed("orders"),
        listed("writer"),
        ("nothing", Vec::new()),
    ]
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sees {
    Open,
    Closed,
}
use Sees::{Closed as No, Open as Yes};

/// `(route as declared, a request for it, secretary, orders, writer, nothing)`.
type Row = (&'static str, &'static str, Sees, Sees, Sees, Sees);

const PERIOD: &str = "?from=2026-12-01&to=2026-12-07";

#[rustfmt::skip]
const TABLE: &[Row] = &[
    // What anyone who is signed in may ask: about themselves, about the
    // site, and lists that hold only what their permissions open.
    ("/auth/me", "/auth/me", Yes, Yes, Yes, Yes),
    ("/auth/methods", "/auth/methods", Yes, Yes, Yes, Yes),
    ("/site/info", "/site/info", Yes, Yes, Yes, Yes),
    ("/version", "/version", Yes, Yes, Yes, Yes),
    ("/modules", "/modules", Yes, Yes, Yes, Yes),
    ("/commands", "/commands", Yes, Yes, Yes, Yes),
    ("/views", "/views", Yes, Yes, Yes, Yes),
    ("/sources/{name}", "/sources/none", Yes, Yes, Yes, Yes),
    // The deals, counted: for whoever may read the deals.
    ("/reads/{name}", "/reads/crm.sales_numbers", Yes, No, No, No),
    ("/inbox", "/inbox", Yes, Yes, Yes, Yes),
    ("/bot/links", "/bot/links", Yes, Yes, Yes, Yes),
    ("/agent/tools", "/agent/tools", Yes, Yes, Yes, Yes),
    ("/daftar/tables", "/daftar/tables", Yes, Yes, Yes, Yes),
    ("/schema", "/schema", Yes, Yes, Yes, Yes),
    // Visit counts are the administrator's.
    ("/analytics", "/analytics", No, No, No, No),
    ("/bazdid/overview", "/bazdid/overview", No, No, No, No),
    ("/bazdid/pages", "/bazdid/pages", No, No, No, No),
    ("/bazdid/sources", "/bazdid/sources", No, No, No, No),
    ("/bazdid/devices", "/bazdid/devices", No, No, No, No),
    ("/bazdid/places", "/bazdid/places", No, No, No, No),
    ("/bazdid/clicks", "/bazdid/clicks", No, No, No, No),
    ("/bazdid/paths", "/bazdid/paths", No, No, No, No),
    ("/bazdid/live", "/bazdid/live", No, No, No, No),
    // Customers.
    ("/end-users", "/end-users", Yes, No, No, No),
    // A module's declared read; this one asks for the deals right.
    ("/reads/{name}", "/reads/crm.sales_numbers", Yes, No, No, No),
    // The shop's orders, what the order handler is for.
    ("/entities/{type}", "/entities/shop_order", Yes, Yes, No, No),
    ("/entities/{type}", "/entities/shop_payment_claim", Yes, Yes, No, No),
    ("/entities/{type}", "/entities/lead", Yes, No, No, No),
    ("/entities/{type}", "/entities/crm_contact", Yes, No, No, No),
    // Pages and files.
    ("/entities/{type}", "/entities/page", No, No, Yes, No),
    ("/compositions/shipped", "/compositions/shipped", No, No, Yes, No),
    ("/compositions/{type}/uses", "/compositions/page/uses", No, No, Yes, No),
    ("/storage/files", "/storage/files", No, No, Yes, No),
    ("/storage/quota", "/storage/quota", No, No, Yes, No),
    ("/storage/files/{id}/download", "/storage/files/none/download", No, No, Yes, No),
    ("/storage/files/{id}/preview", "/storage/files/none/preview", No, No, Yes, No),
    ("/storage/files/{id}/shares", "/storage/files/none/shares", No, No, Yes, No),
    ("/changesets/{id}/preview/{page_id}", "/changesets/none/preview/none", No, No, Yes, No),
    // The tables behind the records: a record type's table follows the
    // type, every other table is the administrator's.
    ("/daftar/tables/{table}/rows", "/daftar/tables/users/rows", No, No, No, No),
    ("/daftar/tables/{table}/rows", "/daftar/tables/roles/rows", No, No, No, No),
    ("/daftar/tables/{table}/rows", "/daftar/tables/sessions/rows", No, No, No, No),
    ("/daftar/tables/{table}/rows", "/daftar/tables/outbox/rows", No, No, No, No),
    ("/daftar/tables/{table}/rows", "/daftar/tables/ledger_entry/rows", No, No, No, No),
    ("/daftar/tables/{table}/rows/{key}", "/daftar/tables/users/rows/none", No, No, No, No),
    ("/daftar/tables/{table}/rows/{key}/history", "/daftar/tables/users/rows/none/history", No, No, No, No),
    ("/colleagues/{id}/alerts", "/colleagues/none/alerts", No, No, No, No),
    // The administrator's: settings, money, the agent's work and the health
    // of the site.
    ("/settings/{group}", "/settings/site", No, No, No, No),
    ("/settings/theme/revisions", "/settings/theme/revisions", No, No, No, No),
    ("/plans", "/plans", No, No, No, No),
    ("/plans/purchases", "/plans/purchases", No, No, No, No),
    ("/plans/entitlements", "/plans/entitlements?subject=none", No, No, No, No),
    ("/ai/invocations", "/ai/invocations", No, No, No, No),
    ("/agent/conversations", "/agent/conversations", No, No, No, No),
    ("/agent/conversations/{id}", "/agent/conversations/none", No, No, No, No),
    ("/agent/turns/{turn_ref}", "/agent/turns/none", No, No, No, No),
    ("/changesets", "/changesets", No, No, No, No),
    ("/changesets/{id}", "/changesets/none", No, No, No, No),
    ("/overview", "/overview", No, No, No, No),
    ("/brief", "/brief", No, No, No, No),
    ("/onboarding", "/onboarding", No, No, No, No),
    ("/inbound/status", "/inbound/status", No, No, No, No),
    ("/outbox/failures", "/outbox/failures", No, No, No, No),
    ("/studio/templates/tip/starter", "/studio/templates/tip/starter", No, No, No, No),
    ("/translations/{lang}/{type}/{id}", "/translations/en/page/none", No, No, No, No),
];

/// Declared `GET` routes that the table cannot call on this site, and why.
const ELSEWHERE: &[(&str, &str)] = &[
    ("/fleet/status", "control room only: operator_home.rs"),
    ("/fleet/usage", "control room only, asks for fleet:read"),
    (
        "/fleet/domain",
        "control room only, asks for fleet:lifecycle",
    ),
    ("/api/names", "answers access keys, not a session: keyed.rs"),
    (
        "/api/openapi.json",
        "answers access keys, not a session: keyed.rs",
    ),
    (
        "/api/proposals/{id}",
        "answers access keys, not a session: keyed.rs",
    ),
    ("/mcp/types", "answers MCP tokens, not a session: mcp.rs"),
    (
        "/entities/{type}/{id}",
        "the type's read permission, as its list",
    ),
    (
        "/entities/{type}/{id}/revisions",
        "the type's read permission",
    ),
    (
        "/offers/{id}/preview",
        "needs a priced offer: offer_preview.rs",
    ),
    (
        "/studio/compositions/{id}/pages/{page}/preview",
        "needs a composition: studio.rs",
    ),
];

/// Whether this build has the module that answers `request`: the smaller
/// builds carry neither the studio nor the leads.
fn built(request: &str) -> bool {
    (cfg!(feature = "studio") || !request.starts_with("/studio/"))
        && (cfg!(feature = "leads") || request != "/entities/lead")
        && (cfg!(feature = "shop") || !request.starts_with("/entities/shop_"))
}

/// The paths of the `GET` routes declared in `src/api`, and of the addresses
<<<<<<< HEAD
/// of the shared programs of plans, notices, views and files, which are built
/// in, and of Daftar's.
=======
/// of the shared programs of plans, notices, views and the site's library, which
/// are built in, and of Daftar's.
>>>>>>> ff057523b
fn declared() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/api");
    let mut out = Vec::new();
    for file in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        for call in text.split(".route(").skip(1) {
            let Some(path) = call.trim_start().strip_prefix('"') else {
                continue;
            };
            let Some((path, rest)) = path.split_once('"') else {
                continue;
            };
            // Up to the parenthesis that closes this call: its methods.
            let mut depth = 1;
            let methods: String = rest
                .chars()
                .take_while(|c| {
                    depth += i32::from(*c == '(') - i32::from(*c == ')');
                    depth > 0
                })
                .collect();
            if methods.contains("get(") {
                out.push(path.to_owned());
            }
        }
    }
    let plans = include_str!("../../plans/src/pages.rs").lines();
    let own = plans.filter_map(|l| l.split_once("=> \"/v1")?.1.split_once('"'));
    out.extend(own.map(|(path, _)| path.to_owned()));
    let notices = include_str!("../../notices/src/lib.rs").lines();
    // The studio's export is no read, and has its row in no table here.
    let studio = include_str!("../../modules/studio/src/addresses.rs").lines();
    let studio = studio.filter(|l| !l.contains("/export\""));
    let assistant = include_str!("../../assistant/src/lib.rs").lines();
    let brief = include_str!("../../assistant/src/brief.rs").lines();
    let links = include_str!("../../assistant/src/links.rs").lines();
    let own = notices
        .chain(links.filter(|l| !l.contains("link-codes") && !l.contains("{id}")))
        .chain(assistant)
        .chain(brief)
        .chain(studio)
        .filter_map(|l| l.trim().strip_prefix("\"/v1")?.strip_suffix('"'));
    out.extend(own.map(str::to_owned));
    let daftar = include_str!("../../daftar/src/part.rs").lines();
    let own = daftar.filter_map(|l| l.trim().strip_prefix("\"/v1")?.strip_suffix('"'));
    // The three that are `POST` are not reads.
    let own = own.filter(|p| p.starts_with("/daftar/tables"));
    out.extend(own.map(str::to_owned));
    let views = include_str!("../../views/src/addresses.rs").lines();
    let own = views.filter_map(|l| l.trim().strip_prefix("\"/v1")?.strip_suffix('"'));
    out.extend(own.map(str::to_owned));
<<<<<<< HEAD
    // One line for each, its method first. A customer's stand in a file apart.
    let files = include_str!("../../files/src/address/person.rs").lines();
    let own = files.filter_map(|l| l.trim().strip_prefix("Get \"/v1")?.split_once('"'));
    out.extend(own.map(|(path, _)| path.to_owned()));
=======
    let site = include_str!("../../site/src/addresses.rs").lines();
    let own = site.filter_map(|l| l.trim().strip_prefix("\"/v1")?.strip_suffix('"'));
    out.extend(own.map(str::to_owned));
>>>>>>> ff057523b
    out.sort();
    out.dedup();
    out
}

#[test]
fn every_read_route_has_a_row() {
    let declared = declared();
    assert!(declared.len() > 40, "{declared:?}");
    let missing: Vec<&String> = declared
        .iter()
        .filter(|path| {
            !TABLE.iter().any(|row| row.0 == path.as_str())
                && !ELSEWHERE.iter().any(|row| row.0 == path.as_str())
        })
        .collect();
    assert!(missing.is_empty(), "add a row for {missing:?}");
    for (path, _) in TABLE.iter().map(|r| (r.0, r.1)) {
        assert!(declared.iter().any(|d| d == path), "no such route: {path}");
    }
}

/// The permission that opens the tables of no record type (accounts, roles,
/// sessions, the message queue) is the administrator's alone.
#[test]
fn no_limited_role_holds_the_permission_for_record_less_tables() {
    for (role, perms) in held_roles() {
        let actor = Actor::job(&perms);
        assert!(!actor.can("data:read"), "{role} holds data:read");
    }
}

fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

async fn sign_in(app: &Router, username: &str, password: &str) -> String {
    let request = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": username, "password": password}).to_string(),
        ))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT, "sign-in");
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn status(app: &Router, path: &str, cookie: &str) -> StatusCode {
    let request = Request::get(path)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn each_role_reads_what_the_table_says_and_nothing_more() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let secret = password();
    let mut cookies = Vec::new();
    for (role, perms) in [("admin", vec!["*:*"])].into_iter().chain(held_roles()) {
        // The server writes the ready roles' rows itself.
        if role == "nothing" {
            sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?1, ?1, ?2)")
                .bind(role)
                .bind(serde_json::to_string(&perms).unwrap())
                .execute(&state.pool)
                .await
                .unwrap();
        }
        create_user(&state.pool, role, &secret, role).await.unwrap();
        cookies.push(sign_in(&app, role, &secret).await);
    }

    let mut wrong = Vec::new();
    for &(_, request, secretary, orders, writer, nothing) in TABLE.iter().filter(|row| built(row.1))
    {
        let period = if request.starts_with("/bazdid/") && !request.ends_with("live") {
            PERIOD
        } else {
            ""
        };
        let path = format!("/v1{request}{period}");
        let admin = status(&app, &path, &cookies[0]).await;
        if admin == StatusCode::FORBIDDEN || admin.is_server_error() {
            wrong.push(format!("{path}: admin got {admin}"));
        }
        for (i, sees) in [secretary, orders, writer, nothing].into_iter().enumerate() {
            let got = status(&app, &path, &cookies[i + 1]).await;
            let is = if got == StatusCode::FORBIDDEN {
                No
            } else {
                Yes
            };
            if is != sees || got.is_server_error() {
                wrong.push(format!("{path}: {} got {got}", held_roles()[i].0));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // The list of tables offers only what the same person may open.
    for cookie in &cookies[1..] {
        let request = Request::get("/v1/daftar/tables")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let bytes = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        let list: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for table in list["tables"].as_array().unwrap() {
            assert!(table["entity_type"].is_string(), "{}", table["name"]);
        }
    }
}

/// The permission each closed read asks for, `(route, a request, permission)`.
#[rustfmt::skip]
const ASKS: &[(&str, &str, &str)] = &[
    ("/end-users", "/end-users", "end_user:read"),
    // Each named read asks its own right; one that is not declared is not there.
    ("/reads/{name}", "/reads/crm.sales_numbers", "crm_opportunity:read"),
    ("/reads/{name}", "/reads/crm.sales_activity", "crm_activity:read"),
    #[cfg(feature = "appointments")]
    ("/reads/{name}", "/reads/appointments.upcoming", "booking:read"),
    #[cfg(feature = "charges")]
    (
        "/reads/{name}",
        "/reads/charges.leases_ending",
        "charges_ledger:read",
    ),
    ("/entities/{type}", "/entities/shop_order", "shop_order:read"),
    ("/entities/{type}", "/entities/shop_payment_claim", "shop_payment_claim:read"),
    ("/entities/{type}", "/entities/lead", "lead:read"),
    ("/entities/{type}", "/entities/page", "page:read"),
    ("/compositions/shipped", "/compositions/shipped", "page:read"),
    ("/compositions/{type}/uses", "/compositions/page/uses", "page:read"),
    ("/changesets/{id}/preview/{page_id}", "/changesets/none/preview/none", "page:read"),
    ("/storage/files", "/storage/files", "storage:read"),
    ("/storage/quota", "/storage/quota", "storage:read"),
    ("/storage/files/{id}/download", "/storage/files/none/download", "storage:read"),
    ("/storage/files/{id}/preview", "/storage/files/none/preview", "storage:read"),
    ("/storage/files/{id}/shares", "/storage/files/none/shares", "storage:read"),
    ("/daftar/tables/{table}/rows", "/daftar/tables/users/rows", "data:read"),
    ("/daftar/tables/{table}/rows", "/daftar/tables/ledger_entry/rows", "wallet:read"),
    ("/daftar/tables/{table}/rows/{key}", "/daftar/tables/users/rows/none", "data:read"),
    ("/daftar/tables/{table}/rows/{key}/history", "/daftar/tables/users/rows/none/history", "data:read"),
    ("/colleagues/{id}/alerts", "/colleagues/none/alerts", "staff:manage"),
    ("/analytics", "/analytics", "analytics:read"),
    ("/bazdid/overview", "/bazdid/overview", "analytics:read"),
    ("/bazdid/pages", "/bazdid/pages", "analytics:read"),
    ("/bazdid/sources", "/bazdid/sources", "analytics:read"),
    ("/bazdid/devices", "/bazdid/devices", "analytics:read"),
    ("/bazdid/places", "/bazdid/places", "analytics:read"),
    ("/bazdid/clicks", "/bazdid/clicks", "analytics:read"),
    ("/bazdid/paths", "/bazdid/paths", "analytics:read"),
    ("/bazdid/live", "/bazdid/live", "analytics:read"),
    ("/settings/{group}", "/settings/site", "settings:read"),
    ("/settings/theme/revisions", "/settings/theme/revisions", "settings:read"),
    ("/ai/invocations", "/ai/invocations", "wallet:read"),
    ("/plans", "/plans", "plans:read"),
    ("/plans/purchases", "/plans/purchases", "plans:read"),
    ("/plans/entitlements", "/plans/entitlements?subject=none", "plans:read"),
    ("/agent/conversations", "/agent/conversations", "agent:chat"),
    ("/agent/conversations/{id}", "/agent/conversations/none", "agent:chat"),
    ("/agent/turns/{turn_ref}", "/agent/turns/none", "agent:chat"),
    ("/changesets", "/changesets", "changeset:read"),
    ("/changesets/{id}", "/changesets/none", "changeset:read"),
    ("/overview", "/overview", "site:status"),
    ("/brief", "/brief", "site:status"),
    ("/onboarding", "/onboarding", "site:status"),
    ("/inbound/status", "/inbound/status", "inbound:read"),
    ("/outbox/failures", "/outbox/failures", "outbox:retry"),
    ("/studio/templates/tip/starter", "/studio/templates/tip/starter", "studio_composition:write"),
    ("/translations/{lang}/{type}/{id}", "/translations/en/page/none", "translation:write"),
];

/// The reads that ask for a sign-in and no permission, and why each may.
#[rustfmt::skip]
const OPEN: &[(&str, &str)] = &[
    ("/auth/me", "the person's own account"),
    ("/auth/methods", "the sign-in screen asks it before anyone is signed in"),
    ("/site/info", "the site's and operator's names, and which screens exist"),
    ("/version", "the version of the running program"),
    ("/modules", "lists only the modules whose records the person may read"),
    ("/commands", "lists only the commands the person may run"),
    ("/agent/tools", "the same list, for the assistant"),
    ("/daftar/tables", "lists only the tables the person may open"),
    ("/inbox", "each source answers only with what the person may read"),
    ("/views", "describes the screens' building blocks; holds no record"),
    ("/sources/{name}", "what a page of the site shows its visitors"),
    ("/schema", "lists only the settings groups the person may read"),
    ("/bot/links", "the person's own linked chats"),
];

#[test]
fn every_read_asks_for_a_permission_or_says_why_not() {
    for path in declared() {
        let asks = ASKS.iter().any(|row| row.0 == path);
        let open = OPEN.iter().any(|row| row.0 == path);
        let elsewhere = ELSEWHERE.iter().any(|row| row.0 == path);
        assert!(
            u8::from(asks) + u8::from(open) + u8::from(elsewhere) == 1,
            "{path}: give it a permission in ASKS or a reason in OPEN, not both"
        );
    }
}

struct Site {
    app: Router,
    state: karb_server::app::AppState,
    secret: String,
    _dir: tempfile::TempDir,
}

impl Site {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app, state) = build_app_with(
            Config::minimal(dir.path()),
            modules,
            Capabilities::default(),
        )
        .await
        .unwrap();
        Site {
            app,
            state,
            secret: password(),
            _dir: dir,
        }
    }

    /// A signed-in person in a role of their own holding `perms`.
    async fn person(&self, role: &str, perms: &[&str]) -> String {
        sqlx::query("INSERT OR IGNORE INTO roles (id, name, perms) VALUES (?1, ?1, ?2)")
            .bind(role)
            .bind(serde_json::to_string(&perms).unwrap())
            .execute(&self.state.pool)
            .await
            .unwrap();
        create_user(&self.state.pool, role, &self.secret, role)
            .await
            .unwrap();
        sign_in(&self.app, role, &self.secret).await
    }

    async fn read(&self, request: &str, cookie: &str) -> (StatusCode, serde_json::Value) {
        let period = if request.starts_with("/bazdid/") && !request.ends_with("live") {
            PERIOD
        } else {
            ""
        };
        let request = Request::get(format!("/v1{request}{period}"))
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or_default();
        (status, body)
    }

    async fn admin(&self) -> String {
        create_user(&self.state.pool, "admin", &self.secret, "admin")
            .await
            .unwrap();
        sign_in(&self.app, "admin", &self.secret).await
    }

    /// A write through the API that must succeed.
    async fn write(&self, cookie: &str, path: &str, body: Value) -> Value {
        let request = Request::post(format!("/v1{path}"))
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        let out: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        assert_eq!(status, StatusCode::OK, "{path}: {out}");
        out
    }

    async fn create(&self, cookie: &str, type_: &str, data: Value) -> String {
        let out = self
            .write(cookie, &format!("/entities/{type_}"), json!({"data": data}))
            .await;
        out["id"].as_str().unwrap().to_owned()
    }

    /// One waiting item of each source of the inbox that a new site can
    /// hold: a proposal, a changeset and a message draft of the CRM.
    async fn one_of_each_waiting(&self, admin: &str) {
        let agent = Ctx {
            lang: None,
            actor: Actor {
                sub: "agent:test".into(),
                username: "agent".into(),
                perms: vec!["*:*".into()],
                kind: ActorKind::Agent,
            },
            clock: self.state.clock.clone(),
            ids: self.state.ids.clone(),
            cause: None,
        };
        let question = json!({"data": {"question": "q", "answer": "a", "position": 1,
                                       "published": true}});
        self.state
            .proposals
            .propose(
                &agent,
                NewProposal {
                    origin: "assistant",
                    key: "chat-1",
                    command: "faq_item.create",
                    input: &question,
                    summary: "a new question",
                    provenance: Provenance::Untrusted,
                    effect_key: None,
                    ttl: None,
                },
            )
            .await
            .unwrap();

        let page = json!({"slug": "home", "title": "Home", "published": true,
            "doc": {"sections": [{"blocks": [
                {"id": "hero", "type": "hero", "props": {"title": "before"}}]}]}});
        let page = self.create(admin, "page", page).await;
        let change = Op {
            command: "page.set_block".into(),
            input: json!({"page_id": page, "version": 1, "block_id": "hero",
                          "props": {"title": "after"}}),
        };
        self.state
            .changesets
            .propose(&agent, "a new title", vec![change], None)
            .await
            .unwrap();

        self.create(
            admin,
            "crm_growth_asset",
            json!({"kind": "message", "title": "first", "tag": "msg-1",
                   "status": "approved", "body": "{business} {demo_link}"}),
        )
        .await;
        self.write(
            admin,
            "/commands/crm.outreach.settings_set",
            json!({"link_base": "https://example.test", "recontact_days": 0}),
        )
        .await;
        let business = self
            .create(admin, "crm_business", json!({"name": "a", "city": "b"}))
            .await;
        let opportunity = self
            .create(
                admin,
                "crm_opportunity",
                json!({"business": business, "title": "site"}),
            )
            .await;
        self.write(
            admin,
            "/commands/crm.opportunity.attach_demo",
            json!({"opportunity": opportunity, "demo_url": "https://demo.example.test"}),
        )
        .await;
        self.write(
            admin,
            "/commands/crm.outreach.draft",
            json!({"opportunity": opportunity, "asset_tag": "msg-1", "channel": "manual"}),
        )
        .await;
    }
}

#[tokio::test]
async fn the_inbox_shows_a_source_to_its_read_permission_and_no_other() {
    let site = Site::new().await;
    let admin = site.admin().await;
    site.one_of_each_waiting(&admin).await;
    let sources = |body: &Value| {
        let mut seen: Vec<String> = body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["source"].as_str().unwrap().to_owned())
            .collect();
        seen.sort();
        seen
    };
    let (_, all) = site.read("/inbox", &admin).await;
    assert_eq!(
        sources(&all),
        ["changeset", "crm_outreach_draft", "proposal"]
    );

    let nobody = site.person("nothing", &[]).await;
    let (_, none) = site.read("/inbox", &nobody).await;
    assert_eq!(none, json!({"items": [], "failed": []}));

    for source in ["changeset", "crm_outreach_draft", "proposal"] {
        let holder = site.person(source, &[&format!("{source}:read")]).await;
        let (_, body) = site.read("/inbox", &holder).await;
        assert_eq!(sources(&body), [source], "{source}:read");
        assert_eq!(body["failed"], json!([]), "{source}:read");
    }
}

#[cfg(feature = "shop")]
#[tokio::test]
async fn a_public_source_holds_only_what_the_site_publishes() {
    let site = Site::new().await;
    let admin = site.admin().await;
    for (slug, published) in [("shown", true), ("draft", false)] {
        let post = json!({"slug": slug, "title": slug, "body": slug, "published": published});
        site.create(&admin, "post", post).await;
    }
    let mut categories = Vec::new();
    for (slug, published) in [("open", true), ("hidden", false)] {
        let category = json!({"name": slug, "slug": slug, "position": 1,
                              "attributes": [], "published": published});
        categories.push(site.create(&admin, "shop_category", category).await);
    }
    for (slug, category, published) in [
        ("shown", &categories[0], true),
        ("draft", &categories[0], false),
        ("in-hidden-category", &categories[1], true),
    ] {
        let product = json!({"name": slug, "slug": slug, "category": category,
            "price_rial": 10, "in_stock": true, "published": published,
            "code": slug, "photos": [], "attributes": []});
        site.create(&admin, "shop_product", product).await;
    }

    let nobody = site.person("nothing", &[]).await;
    for source in ["/sources/site.posts", "/sources/shop.products"] {
        let (status, body) = site.read(source, &nobody).await;
        assert_eq!(status, StatusCode::OK, "{source}: {body}");
        let slugs: Vec<&str> = body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["slug"].as_str().unwrap())
            .collect();
        assert_eq!(slugs, ["shown"], "{source}");
    }

    site.write(
        &admin,
        "/commands/modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    let (status, _) = site.read("/sources/shop.products", &nobody).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The one route `/reads/{name}` serves every read a module declared, so each
/// is asked, not one example: refused without its right, not refused with it.
#[tokio::test]
async fn every_declared_read_asks_for_its_own_right() {
    let site = Site::new().await;
    let nobody = site.person("nothing", &[]).await;
    let holder = site.person("probe", &[]).await;
    let reads = site.state.modules.screen_reads().screens();
    assert!(!reads.is_empty(), "no module declares a read");
    for read in reads {
        sqlx::query("UPDATE roles SET perms = ?1 WHERE name = 'probe'")
            .bind(serde_json::to_string(&[read.right]).unwrap())
            .execute(&site.state.pool)
            .await
            .unwrap();
        let request = format!("/reads/{}", read.name);
        let (without, _) = site.read(&request, &nobody).await;
        assert_eq!(without, StatusCode::FORBIDDEN, "{request}");
        let (with, _) = site.read(&request, &holder).await;
        assert!(
            with != StatusCode::FORBIDDEN && !with.is_server_error(),
            "{request} with {}: {with}",
            read.right
        );
    }
}

#[tokio::test]
async fn the_named_permission_alone_opens_a_closed_read() {
    let site = Site::new().await;
    let nobody = site.person("nothing", &[]).await;
    let holder = site.person("probe", &[]).await;
    for &(_, request, permission) in ASKS.iter().filter(|row| built(row.1)) {
        sqlx::query("UPDATE roles SET perms = ?1 WHERE name = 'probe'")
            .bind(serde_json::to_string(&[permission]).unwrap())
            .execute(&site.state.pool)
            .await
            .unwrap();
        let (without, _) = site.read(request, &nobody).await;
        assert_eq!(
            without,
            StatusCode::FORBIDDEN,
            "{request} without {permission}"
        );
        let (with, _) = site.read(request, &holder).await;
        assert!(
            with != StatusCode::FORBIDDEN && !with.is_server_error(),
            "{request} with {permission}: {with}"
        );
    }
}

#[tokio::test]
async fn an_open_read_needs_a_sign_in_and_lists_only_what_is_permitted() {
    let site = Site::new().await;
    let nobody = site.person("nothing", &[]).await;
    let admin = {
        create_user(&site.state.pool, "admin", &site.secret, "admin")
            .await
            .unwrap();
        sign_in(&site.app, "admin", &site.secret).await
    };
    for &(route, request, ..) in TABLE {
        if !OPEN.iter().any(|row| row.0 == route) {
            continue;
        }
        let (signed_out, _) = site.read(request, "").await;
        let expected = if route == "/auth/methods" {
            StatusCode::OK
        } else {
            StatusCode::UNAUTHORIZED
        };
        assert_eq!(signed_out, expected, "{request} signed out");
    }
    for (request, list) in [
        ("/modules", ""),
        ("/commands", ""),
        ("/agent/tools", "/tools"),
        ("/daftar/tables", "/tables"),
        ("/inbox", "/items"),
        ("/bot/links", "/links"),
        ("/schema", "/groups"),
    ] {
        let (status, body) = site.read(request, &nobody).await;
        assert_eq!(status, StatusCode::OK, "{request}");
        assert_eq!(body.pointer(list), Some(&json!([])), "{request}");
        // Not empty only because the site is: the administrator's are not.
        if !["/inbox", "/bot/links"].contains(&request) {
            let (_, body) = site.read(request, &admin).await;
            assert_ne!(body.pointer(list), Some(&json!([])), "{request}");
        }
    }
}
