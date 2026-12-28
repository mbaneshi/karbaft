//! `GET /v1/onboarding` is the owner's first-steps checklist. Owner only,
//! read-only, yes/no per step: it never carries a chat id, a phone number or
//! an address.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    config::{BaleConfig, Config},
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use tower::ServiceExt;

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[path = "common/thin_packs.rs"]
mod thin_packs;

const CHAT_ID: &str = "123456789";
const PHONE: &str = "07112345678";
const ADDRESS: &str = "شیراز، معالی‌آباد";

/// A site with its own Bale bot (`[bale]` in its config) unless `bot` is false.
async fn setup_with(bot: bool) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(
        Config {
            bale: bot.then(|| BaleConfig {
                token: "1:SECRET".into(),
                api_base: "https://tapi.bale.ai/".parse().unwrap(),
            }),
            ..Config::minimal(dir.path())
        },
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "editor", pw(), "editor")
        .await
        .unwrap();
    (app, state, dir)
}

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    setup_with(true).await
}

/// The test users' password, made at run time (no literal secret in the tests).
fn pw() -> &'static str {
    static PW: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PW.get_or_init(|| {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        format!("pw-{}-{now}", std::process::id())
    })
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": pw()}).to_string(),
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

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn get(app: &Router, cookie: Option<&str>) -> (StatusCode, Value, String) {
    call(app, "GET", "/v1/onboarding", cookie, None).await
}

/// Merges `patch` into a settings group as the owner.
async fn set(app: &Router, cookie: &str, group: &str, patch: Value) {
    let uri = format!("/v1/settings/{group}");
    let (_, got, _) = call(app, "GET", &uri, Some(cookie), None).await;
    let mut value = got["value"].clone();
    for (k, v) in patch.as_object().unwrap() {
        value[k] = v.clone();
    }
    let (status, _, text) = call(
        app,
        "PUT",
        &uri,
        Some(cookie),
        Some(json!({"value": value, "version": got["version"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "set {group}: {text}");
}

/// Creates an entity as the logged-in person; returns its row id.
async fn create(app: &Router, cookie: &str, kind: &str, data: Value) -> String {
    let (status, got, text) = call(
        app,
        "POST",
        &format!("/v1/entities/{kind}"),
        Some(cookie),
        Some(json!({"data": data})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "create {kind}: {text}");
    got["id"].as_str().unwrap().to_owned()
}

fn page(slug: &str, published: bool, blocks: Vec<Value>) -> Value {
    json!({"slug": slug, "title": "صفحه", "published": published,
        "doc": {"sections": [{"blocks": blocks}]}})
}

fn contact(props: Value) -> Value {
    json!({"id": "contact-1", "type": "contact", "props": props})
}

fn post(slug: &str, published: bool) -> Value {
    json!({"slug": slug, "title": "نوشته", "body": "متن", "published": published,
        "published_at": "2026-12-01T08:00:00.000Z"})
}

fn step<'a>(body: &'a Value, key: &str) -> &'a Value {
    body["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == key)
        .unwrap_or_else(|| panic!("no step {key}: {body}"))
}

#[tokio::test]
async fn a_blank_site_shows_six_open_steps() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let (status, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 6);
    assert_eq!(body["done"], 0);
    let steps = body["steps"].as_array().unwrap();
    let keys: Vec<&str> = steps.iter().map(|s| s["key"].as_str().unwrap()).collect();
    assert_eq!(
        keys,
        ["name", "contact", "logo", "privacy", "bale", "first_post"]
    );
    let hrefs: Vec<&str> = steps.iter().map(|s| s["href"].as_str().unwrap()).collect();
    assert_eq!(
        hrefs,
        [
            "/settings/site",
            "/e/page/new",
            "/settings/site",
            "/e/page/new",
            "/settings/notify",
            "/e/post/new"
        ]
    );
    for s in steps {
        assert_eq!(s["done"], false, "{s}");
        assert_eq!(s["skippable"], s["key"] == "first_post", "{s}");
    }
}

/// `POST /v1/onboarding/confirm/{step}` ("keep as is").
async fn confirm(app: &Router, cookie: &str, key: &str) -> (StatusCode, Value, String) {
    call(
        app,
        "POST",
        &format!("/v1/onboarding/confirm/{key}"),
        Some(cookie),
        None,
    )
    .await
}

/// Sets every step's state as the owner; returns the contact page's id.
async fn finish_everything(app: &Router, owner: &str) -> String {
    set(
        app,
        owner,
        "site",
        json!({"name": "دفتر نمونه", "logo_file": "logo-1"}),
    )
    .await;
    set(app, owner, "notify", json!({"bale_chat_id": CHAT_ID})).await;
    let contact_page = create(
        app,
        owner,
        "page",
        page(
            "contact",
            true,
            vec![contact(json!({"phone": PHONE, "address": ADDRESS}))],
        ),
    )
    .await;
    create(app, owner, "page", page("privacy", true, vec![])).await;
    // The privacy text ticks only on the owner's explicit word (#365).
    let (status, _, text) = confirm(app, owner, "privacy").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    create(app, owner, "post", post("first", true)).await;
    contact_page
}

#[tokio::test]
async fn each_step_ticks_from_the_sites_own_state() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let contact_page = finish_everything(&app, &owner).await;
    let (status, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["done"], 6, "{body}");
    for s in body["steps"].as_array().unwrap() {
        assert_eq!(s["done"], true, "{s}");
    }
    assert_eq!(
        step(&body, "contact")["href"],
        format!("/e/page/{contact_page}")
    );
}

#[tokio::test]
async fn what_the_system_seeded_does_not_tick_the_first_post() {
    let (app, state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    // A post seeded by the system actor, as a starter pack writes it.
    sqlx::query(
        "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at, \
         created_by, updated_by) VALUES ('seed-post', ?, 1, 'seed', \
         '2026-12-01T08:00:00.000Z', '2026-12-01T08:00:00.000Z', 'system', 'system')",
    )
    .bind(post("seeded", true).to_string())
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "first_post")["done"], false, "{body}");

    let (status, _, text) = call(
        &app,
        "PUT",
        "/v1/entities/post/seed-post",
        Some(&owner),
        Some(json!({"data": post("seeded", true), "version": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "first_post")["done"], true, "{body}");
}

#[tokio::test]
async fn a_contact_block_with_nothing_in_it_does_not_count() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let id = create(
        &app,
        &owner,
        "page",
        page("contact", true, vec![contact(json!({"title": "تماس"}))]),
    )
    .await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "contact");
    assert_eq!(s["done"], false, "{body}");
    assert!(s["href"].as_str().unwrap().ends_with(&id), "{s}");
}

#[tokio::test]
async fn unpublishing_the_privacy_page_reopens_the_step() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let id = create(&app, &owner, "page", page("privacy", true, vec![])).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    // Published, even by the owner, it still waits for the explicit word.
    assert_eq!(step(&body, "privacy")["done"], false);
    assert_eq!(step(&body, "privacy")["review"], true);
    let (status, body, _) = confirm(&app, &owner, "privacy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(step(&body, "privacy")["done"], true);

    let (status, _, text) = call(
        &app,
        "PUT",
        &format!("/v1/entities/page/{id}"),
        Some(&owner),
        Some(json!({"data": page("privacy", false, vec![]), "version": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "privacy");
    assert_eq!(s["done"], false);
    assert_eq!(s["href"], format!("/e/page/{id}"));
}

#[tokio::test]
async fn a_page_that_cannot_be_read_is_skipped() {
    let (app, state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at) \
         VALUES ('broken', ?, 1, 'broken', '2026-12-01T08:00:00.000Z', '2026-12-01T08:00:00.000Z')",
    )
    .bind(r#"{"slug":"broken"}"#)
    .execute(&state.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at) \
         VALUES ('garbled', '{\"title\":\"no slug\"}', 1, 'garbled', '2026-12-01T08:00:01.000Z', '2026-12-01T08:00:01.000Z')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (status, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["steps"].as_array().unwrap().len(), 6);
    assert_eq!(body["done"], 0);
}

#[tokio::test]
async fn only_the_owner_may_read_it() {
    let (app, _state, _dir) = setup().await;
    assert_eq!(get(&app, None).await.0, StatusCode::UNAUTHORIZED);
    let editor = login(&app, "editor").await;
    assert_eq!(get(&app, Some(&editor)).await.0, StatusCode::FORBIDDEN);
    let owner = login(&app, "owner").await;
    assert_eq!(get(&app, Some(&owner)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_answer_carries_no_personal_data() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    finish_everything(&app, &owner).await;
    let (status, _, text) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    for secret in [CHAT_ID, PHONE, ADDRESS] {
        assert!(!text.contains(secret), "leaked {secret}: {text}");
    }
}

#[tokio::test]
async fn a_default_name_with_spaces_around_it_is_still_not_done() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    // The default name with a trailing space: the name is compared trimmed.
    set(&app, &owner, "site", json!({"name": "سایت من "})).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "name")["done"], false, "{body}");
}

#[tokio::test]
async fn the_contact_button_falls_back_to_the_contact_page_then_home() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let home = create(&app, &owner, "page", page("home", true, vec![])).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let href = step(&body, "contact")["href"].as_str().unwrap().to_owned();
    assert!(href.ends_with(&home), "{href}");

    let contact_page = create(&app, &owner, "page", page("contact", true, vec![])).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let href = step(&body, "contact")["href"].as_str().unwrap().to_owned();
    assert!(href.ends_with(&contact_page), "{href}");
}

#[tokio::test]
async fn an_unpublished_page_does_not_tick_the_contact_step() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    create(
        &app,
        &owner,
        "page",
        page(
            "contact",
            false,
            vec![contact(json!({"phone": PHONE, "address": ADDRESS}))],
        ),
    )
    .await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "contact")["done"], false, "{body}");
}

/// A site built from the starter pack, as `karb pack apply professional` does.
#[cfg(feature = "leads")]
async fn setup_from_pack() -> (Router, AppState, tempfile::TempDir) {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let pro = karb_server::pack::by_name("professional").unwrap();
    karb_server::pack::apply(&state, &pro, &karb_server::pack::PackVars::default(), false)
        .await
        .unwrap();
    (app, state, dir)
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn a_site_built_from_the_starter_pack_shows_its_steps_all_open() {
    let (app, state, _dir) = setup_from_pack().await;
    let owner = login(&app, "owner").await;
    let (status, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["done"], 0, "{body}");
    // No `[bale]` in this config: five steps, and the pack's sample text.
    assert_eq!(body["total"], 6, "{body}");
    // The welcome post is published, but the system wrote it.
    let published: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM site_post WHERE json_extract(data, '$.published') = 1",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert!(published > 0);
    assert_eq!(step(&body, "first_post")["done"], false, "{body}");
    let id: String = sqlx::query_scalar(
        "SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'privacy'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let href = step(&body, "privacy")["href"].as_str().unwrap().to_owned();
    assert!(href.ends_with(&id), "{href}");
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn the_privacy_draft_is_not_public_until_the_owner_publishes_it() {
    let (app, state, _dir) = setup_from_pack().await;
    let owner = login(&app, "owner").await;
    let (status, _, _) = call(&app, "GET", "/privacy", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (id, data, version): (String, String, i64) = sqlx::query_as(
        "SELECT id, data, version FROM site_page WHERE json_extract(data, '$.slug') = 'privacy'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["published"] = json!(true);
    let (status, _, text) = call(
        &app,
        "PUT",
        &format!("/v1/entities/page/{id}"),
        Some(&owner),
        Some(json!({"data": data, "version": version})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");

    let (status, _, html) = call(&app, "GET", "/privacy", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("پس از ۳۰ روز پاک می‌شوند"), "{html}");
    assert!(html.contains("<h2"), "{html}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "privacy")["review"], true, "{body}");
    let (status, body, _) = confirm(&app, &owner, "privacy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(step(&body, "privacy")["done"], true, "{body}");
}

#[tokio::test]
async fn a_site_without_its_own_bot_has_no_bale_step() {
    let (app, _state, _dir) = setup_with(false).await;
    let owner = login(&app, "owner").await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(body["total"], 5, "{body}");
    let keys: Vec<&str> = body["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["name", "contact", "logo", "privacy", "first_post"]);

    // Every other step done: the list can reach done == total.
    set(
        &app,
        &owner,
        "site",
        json!({"name": "دفتر نمونه", "logo_file": "logo-1"}),
    )
    .await;
    create(
        &app,
        &owner,
        "page",
        page(
            "contact",
            true,
            vec![contact(json!({"phone": PHONE, "address": ADDRESS}))],
        ),
    )
    .await;
    create(&app, &owner, "page", page("privacy", true, vec![])).await;
    confirm(&app, &owner, "privacy").await;
    create(&app, &owner, "post", post("first", true)).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(body["done"], 5, "{body}");
    assert_eq!(body["total"], 5, "{body}");
}

/// #321: no own bot, but the site takes requests: the list sends the owner
/// to the Notifications page until an alert target is set.
#[tokio::test]
async fn a_site_that_takes_requests_without_a_bot_gets_an_alerts_step() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("kavenegar.key");
    std::fs::write(&key, "KEY").unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(
        Config {
            sms: vec![karb_core::config::SmsConfig {
                provider: "kavenegar".into(),
                key_file: key,
                api_base: None,
                sender: None,
                user: None,
                daily_cap: None,
                cooldown_secs: None,
                template: None,
                timeout_secs: 10,
            }],
            ..Config::minimal(dir.path())
        },
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    // Nothing takes requests yet: no step.
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert!(
        body["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["key"] != "alerts"),
        "{body}"
    );
    sqlx::query(
        "INSERT INTO site_modules (module, enabled, updated_at) VALUES ('leads', 1, '2026-12-14T00:00:00.000Z')
         ON CONFLICT(module) DO UPDATE SET enabled = 1",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "alerts");
    assert_eq!(s["done"], false, "{body}");
    assert_eq!(s["href"], "/settings/notify", "{body}");

    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":null,"sms_phone":"09121234567"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "alerts")["done"], true, "{body}");
}

#[tokio::test]
async fn deleting_the_only_post_reopens_the_first_post_step() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    let id = create(&app, &owner, "post", post("first", true)).await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "first_post")["done"], true, "{body}");
    let (status, _, text) = call(
        &app,
        "DELETE",
        &format!("/v1/entities/post/{id}?version=1"),
        Some(&owner),
        None,
    )
    .await;
    assert!(status.is_success(), "{status}: {text}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "first_post")["done"], false, "{body}");
}

#[tokio::test]
async fn confirming_needs_something_to_confirm_and_a_write_grant() {
    let (app, _state, _dir) = setup().await;
    let owner = login(&app, "owner").await;
    // Nothing there yet: nothing to keep.
    let (status, _, _) = confirm(&app, &owner, "privacy").await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _, _) = confirm(&app, &owner, "no-such-step").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    create(&app, &owner, "page", page("privacy", true, vec![])).await;
    let editor = login(&app, "editor").await;
    let (status, _, _) = confirm(&app, &editor, "privacy").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = call(&app, "POST", "/v1/onboarding/confirm/privacy", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// #365: a site freshly built from any pack in `packs/` (the demo build, the
/// job runner's vars) shows nothing ticked: what the pack seeded is "review"
/// and ticks on the owner's "keep as is", or on the owner's own save.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn a_site_from_any_pack_starts_at_zero_and_each_sample_ticks_on_confirm() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut dirs: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
    let vars = karb_server::pack::PackVars {
        business_name: Some("کلینیک تابان".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        // The demo build's modules, as `karb serve` has them.
        let tmp = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app2, state2) = build_app_with(
            Config::minimal(tmp.path()),
            modules,
            Capabilities::default(),
        )
        .await
        .unwrap();
        create_user(&state2.pool, "owner", pw(), "admin")
            .await
            .unwrap();
        let thin = thin_packs::thin(&dir);
        let mut p = karb_server::pack::from_path(thin.path()).unwrap();
        // A demonstration pack is checked here without its demo data.
        p.demo_only = false;
        karb_server::pack::apply(&state2, &p, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let owner = login(&app2, "owner").await;
        let (_, body, _) = get(&app2, Some(&owner)).await;
        assert_eq!(body["done"], 0, "{name}: {body}");
        let review: Vec<String> = body["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["review"] == true)
            .map(|s| s["key"].as_str().unwrap().to_owned())
            .collect();
        for key in &review {
            let (status, after, text) = confirm(&app2, &owner, key).await;
            assert_eq!(status, StatusCode::OK, "{name} {key}: {text}");
            assert_eq!(step(&after, key)["done"], true, "{name} {key}: {after}");
            assert_eq!(step(&after, key)["review"], false, "{name} {key}");
        }
        let (_, body, _) = get(&app2, Some(&owner)).await;
        assert_eq!(body["done"], review.len(), "{name}: {body}");

        // An owner's own save ticks too: a fresh name on a second site.
        let tmp = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app3, state3) = build_app_with(
            Config::minimal(tmp.path()),
            modules,
            Capabilities::default(),
        )
        .await
        .unwrap();
        create_user(&state3.pool, "owner", pw(), "admin")
            .await
            .unwrap();
        karb_server::pack::apply(&state3, &p, &vars, false)
            .await
            .unwrap();
        let owner = login(&app3, "owner").await;
        let (_, body, _) = get(&app3, Some(&owner)).await;
        if step(&body, "name")["review"] == true {
            set(&app3, &owner, "site", json!({"name": "کلینیک دکتر تابان"})).await;
            let (_, body, _) = get(&app3, Some(&owner)).await;
            assert_eq!(step(&body, "name")["done"], true, "{name}: {body}");
        }
    }
}

/// A shop takes orders with a way to deliver and a way to pay, and is asked
/// until it has both, whatever products it already holds.
#[cfg(feature = "shop")]
#[tokio::test]
async fn a_shop_is_asked_for_a_delivery_method_and_a_way_to_pay() {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "delivery");
    assert_eq!(s["done"], false, "{body}");
    assert_eq!(s["skippable"], true, "{body}");
    assert_eq!(s["href"], "/shop/delivery", "{body}");
    create(
        &app,
        &owner,
        "shop_delivery_method",
        json!({"name": "تحویل حضوری", "price_rial": 0, "position": 1, "active": true}),
    )
    .await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "delivery");
    assert_eq!(s["done"], false, "no way to pay yet: {body}");
    assert_eq!(s["href"], "/shop/settings", "{body}");
    create(
        &app,
        &owner,
        "shop_settings",
        json!({"key": "site", "on_delivery": true, "card": false, "card_number": "",
            "card_holder": "", "after_note": ""}),
    )
    .await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "delivery")["done"], true, "{body}");
}

/// #192: where the site can send SMS, the owner is asked to add a phone
/// for code sign-in; the step is done once the viewer's phone is verified.
#[tokio::test]
async fn the_phone_step_asks_for_a_sign_in_phone_where_sms_works() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let caps = Capabilities::default().with_sms(std::sync::Arc::new(
        karb_core::capability::FakeSms::default(),
    ));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let keys: Vec<&str> = body["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys,
        ["name", "contact", "logo", "privacy", "phone", "first_post"]
    );
    assert_eq!(step(&body, "phone")["done"], false);
    assert_eq!(step(&body, "phone")["href"], "/account");
    karb_core::phone_signin::set_phone(&state.pool, "owner", "09121234567")
        .await
        .unwrap();
    let (_, body, raw) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "phone")["done"], true);
    assert!(!raw.contains("4567"), "no number in the checklist: {raw}");
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn sample_text_is_listed_page_by_page_until_the_owner_replaces_or_keeps_it() {
    let (app, state, _dir) = setup_from_pack().await;
    let owner = login(&app, "owner").await;
    let hrefs = |body: &Value| -> Vec<String> {
        step(body, "sample_text")["places"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| p["href"].as_str().unwrap().to_owned())
            .collect()
    };
    let (id, data, version): (String, String, i64) = sqlx::query_as(
        "SELECT id, data, version FROM site_page WHERE json_extract(data, '$.slug') = 'contact'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let here = format!("/e/page/{id}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert_eq!(step(&body, "sample_text")["review"], true, "{body}");
    assert!(hrefs(&body).contains(&here), "{body}");

    // The owner's own words take the page off the list.
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["doc"] = json!({"sections": [{"blocks": [contact(json!({"address": ADDRESS}))]}]});
    let (status, _, text) = call(
        &app,
        "PUT",
        &format!("/v1/entities/page/{id}"),
        Some(&owner),
        Some(json!({"data": data, "version": version})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let (_, body, _) = get(&app, Some(&owner)).await;
    assert!(!hrefs(&body).contains(&here), "{body}");
    assert!(!hrefs(&body).is_empty(), "other pages remain: {body}");

    let (status, body, _) = confirm(&app, &owner, "sample_text").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(step(&body, "sample_text")["done"], true, "{body}");
    assert!(hrefs(&body).is_empty(), "{body}");
}

/// A sample shown to others (`--demo`) keeps its sample text; once it stops
/// being a sample, its owner is shown what is left.
#[cfg(feature = "leads")]
#[tokio::test]
async fn a_sample_site_asks_for_its_sample_text_only_once_it_is_no_longer_one() {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let pro = karb_server::pack::by_name("professional").unwrap();
    let demo = karb_server::pack_demo::Demo::of(&pro).unwrap().unwrap();
    karb_server::pack_demo::apply(
        &state,
        &pro,
        &karb_server::pack::PackVars::default(),
        Some(&demo),
        false,
    )
    .await
    .unwrap();
    let owner = login(&app, "owner").await;
    let (_, body, _) = get(&app, Some(&owner)).await;
    let steps = body["steps"].as_array().unwrap();
    assert!(steps.iter().all(|s| s["key"] != "sample_text"), "{body}");

    // The same site becomes the client's: the mark goes, and the log still
    // holds that demo rows were once written.
    std::fs::remove_file(dir.path().join(karb_server::sample_site::FILE)).unwrap();
    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "sample_text");
    assert_eq!(s["review"], true, "{body}");
    assert!(!s["places"].as_array().unwrap().is_empty(), "{body}");
}

/// A pack's hours take bookings from the first minute: the owner is asked to
/// check them until they are saved or confirmed; a sample site is not.
/// Providers with no hours at all (a customer's site whose hours nobody
/// gave): the owner is asked to set them.
#[cfg(all(feature = "leads", feature = "appointments"))]
#[tokio::test]
async fn providers_with_no_hours_leave_the_step_open() {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let mut pack = karb_server::pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/dental"
    )))
    .unwrap();
    assert!(karb_server::pack::without_sample_hours(&mut pack));
    karb_server::pack::apply(
        &state,
        &pack,
        &karb_server::pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    let owner = login(&app, "owner").await;

    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "booking_hours");
    assert_eq!(s["done"], false, "{body}");
    assert_eq!(s["href"], "/appointments/settings");
}

#[cfg(all(feature = "leads", feature = "appointments"))]
#[tokio::test]
async fn a_packs_booking_hours_are_to_be_checked_by_the_owner() {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let pack = karb_server::pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/dental"
    )))
    .unwrap();
    karb_server::pack::apply(
        &state,
        &pack,
        &karb_server::pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    let owner = login(&app, "owner").await;

    let (_, body, _) = get(&app, Some(&owner)).await;
    let s = step(&body, "booking_hours");
    assert_eq!(s["review"], true, "{body}");
    assert_eq!(s["href"], "/appointments/settings");

    let mark = dir.path().join(karb_server::sample_site::FILE);
    std::fs::write(&mark, "x").unwrap();
    let (_, body, _) = get(&app, Some(&owner)).await;
    let steps = body["steps"].as_array().unwrap();
    assert!(steps.iter().all(|s| s["key"] != "booking_hours"), "{body}");
    std::fs::remove_file(&mark).unwrap();

    let (status, body, _) = confirm(&app, &owner, "booking_hours").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(step(&body, "booking_hours")["done"], true, "{body}");
}

/// Every module, the owner signed in.
async fn every_module() -> (Router, AppState, String, tempfile::TempDir) {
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
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    (app, state, owner, dir)
}

/// The whole list as `key done review href skippable`, one line each.
async fn listed(app: &Router, owner: &str) -> Vec<String> {
    let (status, body, text) = get(app, Some(owner)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let steps = body["steps"].as_array().unwrap();
    steps
        .iter()
        .map(|s| {
            format!(
                "{} {} {} {} {}",
                s["key"].as_str().unwrap(),
                s["done"],
                s["review"],
                s["href"].as_str().unwrap(),
                s["skippable"]
            )
        })
        .collect()
}

/// The list of a blank crafts site without the shop's two steps.
const WITHOUT_SHOP: [&str; 6] = [
    "name false false /settings/site false",
    "contact false false /e/page/new false",
    "logo false false /settings/site false",
    "privacy false false /e/page/new false",
    "craft_facts false true /e/page false",
    "first_post false false /e/post/new true",
];

/// A crafts site, so that a step of the server's own stands between the two
/// the shop answers.
async fn crafts(app: &Router, owner: &str) {
    let industry = json!({"industry": "صنایع دستی و کسب‌وکار خانگی"});
    set(app, owner, "brain", industry).await;
}

/// The whole list, in order, with the shop's steps at their two places: open,
/// done, and gone with the module switched off.
#[cfg(feature = "shop")]
#[tokio::test]
async fn the_shops_steps_keep_their_places_on_and_off() {
    let (app, state, owner, _dir) = every_module().await;
    crafts(&app, &owner).await;
    let with = |first: &'static str, delivery: &'static str| {
        let mut all = WITHOUT_SHOP.to_vec();
        all.insert(4, first);
        all.insert(6, delivery);
        all
    };
    assert_eq!(
        listed(&app, &owner).await,
        with(
            "first_product false false /shop/products/new true",
            "delivery false false /shop/delivery true",
        )
    );
    create(
        &app,
        &owner,
        "shop_settings",
        json!({"key": "site", "on_delivery": true, "card": false, "card_number": "",
            "card_holder": "", "after_note": ""}),
    )
    .await;
    let category = json!({"name": "نان", "slug": "bread", "position": 1,
        "attributes": [], "published": true});
    let category = create(&app, &owner, "shop_category", category).await;
    let product = json!({"name": "نان سنگک", "slug": "sangak", "code": "S1",
        "category": category, "price_rial": 100_000, "in_stock": true,
        "photos": [], "description": "", "attributes": [], "published": true});
    create(&app, &owner, "shop_product", product).await;
    // Paid but nothing delivers: still the delivery methods.
    assert_eq!(
        listed(&app, &owner).await,
        with(
            "first_product true false /shop/products/new true",
            "delivery false false /shop/delivery true",
        )
    );
    create(
        &app,
        &owner,
        "shop_delivery_method",
        json!({"name": "تحویل حضوری", "price_rial": 0, "position": 1, "active": true}),
    )
    .await;
    assert_eq!(
        listed(&app, &owner).await,
        with(
            "first_product true false /shop/products/new true",
            "delivery true false /shop/delivery true",
        )
    );
    // A row written by another process, the live switch not yet told: the
    // product step follows the row, the delivery step the live switch.
    let row = "UPDATE site_modules SET enabled = ? WHERE module = 'shop'";
    sqlx::query(row).bind(0).execute(&state.pool).await.unwrap();
    let mut live_only = WITHOUT_SHOP.to_vec();
    live_only.insert(5, "delivery true false /shop/delivery true");
    assert_eq!(listed(&app, &owner).await, live_only);
    sqlx::query(row).bind(1).execute(&state.pool).await.unwrap();
    switch_shop_off(&state).await;
    assert_eq!(listed(&app, &owner).await, WITHOUT_SHOP);
}

#[cfg(not(feature = "shop"))]
#[tokio::test]
async fn a_build_without_the_shop_lists_no_step_of_it() {
    let (app, _state, owner, _dir) = every_module().await;
    crafts(&app, &owner).await;
    assert_eq!(listed(&app, &owner).await, WITHOUT_SHOP);
}

/// The delivery check reads the site's own rows, then booking's, then the
/// shop's categories and products, whether the shop is on or off.
#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn the_delivery_check_reads_the_same_rows_in_the_same_order() {
    let (app, state, owner, _dir) = every_module().await;
    let category = json!({"name": "فنی نمونه", "slug": "bread", "position": 1,
        "attributes": [], "published": true});
    let category = create(&app, &owner, "shop_category", category).await;
    let product = json!({"name": "فنی نمونه", "slug": "sangak", "code": "S1",
        "category": category, "price_rial": 100_000, "in_stock": true,
        "photos": [], "description": "", "attributes": [], "published": true});
    create(&app, &owner, "shop_product", product).await;
    let location = json!({"name": "فنی نمونه", "timezone": "Asia/Tehran"});
    create(&app, &owner, "location", location).await;
    let expected = [
        "  location فنی نمونه: فنی نمونه",
        "  category bread: فنی نمونه",
        "  product sangak: فنی نمونه",
    ];
    for enabled in [1, 0] {
        sqlx::query("UPDATE site_modules SET enabled = ? WHERE module = 'shop'")
            .bind(enabled)
            .execute(&state.pool)
            .await
            .unwrap();
        let lines = karb_server::pack::sample_strings(&state).await.unwrap();
        assert_eq!(lines, expected);
    }
}

/// The owner's switch, through the command (the row and the live state).
#[cfg(feature = "shop")]
async fn switch_shop_off(state: &AppState) {
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec!["modules:write".into()];
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let input = json!({"module": "shop", "enabled": false});
    state
        .commands
        .run(&ctx, "modules.set_enabled", input)
        .await
        .unwrap();
}

/// The test that stood in the server's file for the shop, with its name and
/// expectation: in a build without the shop no module answers for it.
#[cfg(not(feature = "shop"))]
#[tokio::test]
async fn a_build_without_the_shop_answers_nothing_to_every_question() {
    let (_app, state, _owner, _dir) = every_module().await;
    for (module, answers) in state.modules.readiness() {
        assert!(answers.setup_steps().await.unwrap().is_empty(), "{module}");
        assert!(answers.sample_rows().await.unwrap().is_empty(), "{module}");
    }
}
