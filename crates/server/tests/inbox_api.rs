//! `GET /v1/inbox` through the real server: one list of what waits for a
//! person, from the kernel's proposals and changesets and from modules.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
    proposal::{NewProposal, Provenance},
};
use karb_server::app::{AppState, build_app};
use karb_site::changeset::Op;
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": test_password()}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

fn ctx(t: &T, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    }
}

fn agent() -> Actor {
    Actor {
        sub: "agent:test".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    }
}

/// A queued proposal, filed the way the engine files one.
async fn a_proposal(t: &T) -> String {
    let input = json!({"data": {"question": "پرسش", "answer": "پاسخ", "position": 1,
                                "published": true}});
    t.state
        .proposals
        .propose(
            &ctx(t, agent()),
            NewProposal {
                origin: "assistant",
                key: "chat-1",
                command: "faq_item.create",
                input: &input,
                summary: "یک پرسش تازه",
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap()
}

/// A proposed changeset on a page that exists.
async fn a_changeset(t: &T) -> String {
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]}]}});
    let (status, out) = call(
        &t.app,
        "POST",
        "/v1/entities/page",
        Some(&t.admin),
        Some(json!({"data": page})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let page_id = out["id"].as_str().unwrap().to_owned();
    t.state
        .changesets
        .propose(
            &ctx(t, agent()),
            "تیتر تازه",
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": page_id, "version": 1, "block_id": "hero",
                              "props": {"title": "تیتر تازه"}}),
            }],
            None,
        )
        .await
        .unwrap()
}

async fn inbox(t: &T, cookie: &str) -> Value {
    let (status, out) = call(&t.app, "GET", "/v1/inbox", Some(cookie), None).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    out
}

fn item<'a>(view: &'a Value, source: &str, id: &str) -> Option<&'a Value> {
    view["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["source"] == source && i["id"] == id)
}

#[tokio::test]
async fn a_signed_out_caller_gets_401() {
    let t = setup().await;
    let (status, _) = call(&t.app, "GET", "/v1/inbox", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_owner_sees_a_proposal_and_a_changeset() {
    let t = setup().await;
    let proposal = a_proposal(&t).await;
    let changeset = a_changeset(&t).await;
    let view = inbox(&t, &t.admin).await;
    assert_eq!(view["failed"], json!([]), "{view}");
    assert!(item(&view, "proposal", &proposal).is_some(), "{view}");
    assert!(item(&view, "changeset", &changeset).is_some(), "{view}");
    // The response is the view and nothing else: no total.
    let keys: Vec<&String> = view.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["failed", "items"], "{view}");
}

#[tokio::test]
async fn deciding_through_the_commands_route_empties_the_inbox() {
    let t = setup().await;
    let proposal = a_proposal(&t).await;
    let changeset = a_changeset(&t).await;
    for (source, id, decision) in [
        ("proposal", &proposal, "approve"),
        ("changeset", &changeset, "reject"),
    ] {
        let view = inbox(&t, &t.admin).await;
        let call_ = &item(&view, source, id).unwrap_or_else(|| panic!("{source} {view}"))[decision];
        let command = call_["command"].as_str().unwrap();
        let (status, out) = call(
            &t.app,
            "POST",
            &format!("/v1/commands/{command}"),
            Some(&t.admin),
            Some(call_["input"].clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{source}: {out}");
        let after = inbox(&t, &t.admin).await;
        assert!(item(&after, source, id).is_none(), "{source} {after}");
    }
}

#[tokio::test]
async fn a_crm_draft_is_listed_over_http() {
    let t = setup().await;
    let c = &t.admin;
    let create = |type_: &'static str, data: Value| {
        let (app, c) = (t.app.clone(), c.clone());
        async move {
            let (s, out) = call(
                &app,
                "POST",
                &format!("/v1/entities/{type_}"),
                Some(&c),
                Some(json!({"data": data})),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{type_}: {out}");
            out["id"].as_str().unwrap().to_owned()
        }
    };
    create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام اول", "tag": "dental-msg-1",
               "status": "approved", "body": "سلام {business}، نمونهٔ سایت شما: {demo_link}"}),
    )
    .await;
    let (s, out) = call(
        &t.app,
        "POST",
        "/v1/commands/crm.outreach.settings_set",
        Some(c),
        Some(json!({"link_base": "https://karbaft.ir", "recontact_days": 0})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let biz = create("crm_business", json!({"name": "کلینیک ۱", "city": "شیراز"})).await;
    let opp = create("crm_opportunity", json!({"business": biz, "title": "سایت"})).await;
    let (s, out) = call(
        &t.app,
        "POST",
        "/v1/commands/crm.opportunity.attach_demo",
        Some(c),
        Some(json!({"opportunity": opp, "demo_url": "https://d1.karbaft.ir"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let (s, out) = call(
        &t.app,
        "POST",
        "/v1/commands/crm.outreach.draft",
        Some(c),
        Some(json!({"opportunity": opp, "asset_tag": "dental-msg-1", "channel": "manual"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let draft = out["id"].as_str().unwrap();
    let view = inbox(&t, c).await;
    let listed = item(&view, "crm_outreach_draft", draft).unwrap_or_else(|| panic!("{view}"));
    assert_eq!(listed["approve"]["command"], "crm.outreach.approve");
    assert_eq!(listed["reject"]["command"], "crm.outreach.reject");
}

/// The count behind the later notice job is not permission-gated; the route
/// must never carry it, and a person who may read nothing sees nothing.
#[tokio::test]
async fn a_signed_in_user_without_the_permissions_sees_an_empty_inbox() {
    let t = setup().await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('role-viewer', 'viewer', '[\"site_page:read\"]')")
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "viewer", &test_password(), "viewer")
        .await
        .unwrap();
    let viewer = login(&t.app, "viewer").await;
    a_proposal(&t).await;
    a_changeset(&t).await;
    assert!(
        !inbox(&t, &t.admin).await["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let view = inbox(&t, &viewer).await;
    assert_eq!(view, json!({"items": [], "failed": []}));
}

#[tokio::test]
async fn the_inbox_response_is_not_cacheable() {
    let t = setup().await;
    let res = t
        .app
        .clone()
        .oneshot(
            Request::get("/v1/inbox")
                .header(header::COOKIE, &t.admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
}
