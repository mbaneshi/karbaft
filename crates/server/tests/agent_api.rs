use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{AiResponse, CapabilityError, FakeAi, ToolCall},
    config::Config,
    ctx::Ctx,
    module::Capabilities,
};
use karb_files::{Kind, SITE_SUBJECT};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    owner: String,
    page_id: String,
    _dir: tempfile::TempDir,
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": "pw-123456"}).to_string(),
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

/// Signs in with a password the test made at run time.
async fn login_with(app: &Router, username: &str, password: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": password}).to_string(),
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

async fn setup(caps: Capabilities) -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, vec![Box::new(SiteModule)], caps)
        .await
        .unwrap();
    // `assistant_parity` runs this file again with the site's switch on.
    if module_path!().starts_with("assistant_parity") {
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at)
             VALUES ('assistant', 1, 'test', '2026-12-22T00:00:00.000Z')",
        )
        .execute(&state.pool)
        .await
        .unwrap();
    }
    create_user(&state.pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let owner = login(&app, "owner").await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]}]}});
    let (status, body) = call(
        &app,
        "POST",
        "/v1/entities/page",
        Some(&owner),
        Some(json!({"data": page})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    T {
        app,
        state,
        owner,
        page_id: body["id"].as_str().unwrap().to_owned(),
        _dir: dir,
    }
}

fn fake(script: Vec<Result<AiResponse, CapabilityError>>) -> Arc<FakeAi> {
    let f = FakeAi::default();
    f.script.lock().unwrap().extend(script);
    Arc::new(f)
}

#[tokio::test]
async fn chat_requires_session() {
    let t = setup(Capabilities::default().with_ai(fake(vec![]))).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        None,
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "auth.unauthenticated");
    let (status, _) = call(&t.app, "GET", "/v1/agent/conversations/x", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn chat_without_ai_is_capability_missing() {
    let t = setup(Capabilities::default()).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "capability.missing");
}

#[tokio::test]
async fn chat_on_a_site_with_ai_off_is_refused_and_asks_no_model() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    let (status, body) = call(
        &t.app,
        "PUT",
        "/v1/settings/ai",
        Some(&t.owner),
        Some(json!({"value": {"mode": "off"}, "version": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "ai.off");
    assert!(f.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn chat_on_a_local_only_site_without_a_local_model_says_so() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    let (status, body) = call(
        &t.app,
        "PUT",
        "/v1/settings/ai",
        Some(&t.owner),
        Some(json!({"value": {"mode": "local_only"}, "version": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["code"], "ai.no_local_model");
    assert!(f.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn chat_ai_down_is_agent_unavailable() {
    let f = fake(vec![Err(CapabilityError::Unavailable("down".into()))]);
    let t = setup(Capabilities::default().with_ai(f)).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "agent.unavailable");
}

#[tokio::test]
async fn chat_text_length_is_validated() {
    let t = setup(Capabilities::default().with_ai(fake(vec![]))).await;
    for text in [String::new(), "ب".repeat(2001)] {
        let (status, body) = call(
            &t.app,
            "POST",
            "/v1/agent/chat",
            Some(&t.owner),
            Some(json!({"text": text})),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["errors"].get("/text").is_some(), "{body}");
    }
}

#[tokio::test]
async fn chat_roundtrip_returns_reply_and_changeset() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    f.script.lock().unwrap().extend([
        Ok(AiResponse {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "c1".into(),
                name: "page__set_block".into(),
                arguments: json!({"page_id": t.page_id, "block_id": "hero",
                                  "props": {"title": "تیتر تازه"}})
                .to_string(),
            }],
            usage: None,
        }),
        Ok(AiResponse {
            content: "تیتر را عوض کردم.".into(),
            tool_calls: vec![],
            usage: None,
        }),
    ]);
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "تیتر را عوض کن"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "تیتر را عوض کردم.");
    let conversation_id = body["conversation_id"].as_str().unwrap();
    let changeset_id = body["changeset_id"].as_str().unwrap();

    // Proposed by the owner's agent, not applied.
    let view = t.state.changesets.get(changeset_id).await.unwrap().unwrap();
    assert_eq!(view.status, "proposed");
    assert!(view.proposed_by.starts_with("agent:"));
    let (_, page) = call(
        &t.app,
        "GET",
        &format!("/v1/entities/page/{}", t.page_id),
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(
        page["data"]["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "تیتر قدیمی"
    );

    let (status, history) = call(
        &t.app,
        "GET",
        &format!("/v1/agent/conversations/{conversation_id}"),
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let messages = history["messages"].as_array().unwrap();
    assert!(messages.iter().all(|m| m["role"] != "tool"));
    assert_eq!(messages.first().unwrap()["role"], "user");
    assert_eq!(messages.first().unwrap()["content"], "تیتر را عوض کن");
    assert_eq!(messages.last().unwrap()["content"], "تیتر را عوض کردم.");
}

#[tokio::test]
async fn chat_without_agent_chat_permission_is_forbidden() {
    let t = setup(Capabilities::default().with_ai(fake(vec![]))).await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-reader', 'reader', '[\"page:read\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    create_user(&t.state.pool, "reader", "pw-123456", "reader")
        .await
        .unwrap();
    let reader = login(&t.app, "reader").await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&reader),
        Some(json!({"text": "سلام"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "auth.forbidden");
}

#[tokio::test]
async fn conversations_are_private_to_their_owner() {
    let f = fake(vec![Ok(AiResponse {
        content: "سلام صاحب.".into(),
        tool_calls: vec![],
        usage: None,
    })]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "شمارهٔ من ۰۹۱۲۳۴۵۶۷۸۹ است"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let id = body["conversation_id"].as_str().unwrap().to_owned();

    create_user(&t.state.pool, "other", "pw-123456", "admin")
        .await
        .unwrap();
    let other = login(&t.app, "other").await;
    let uri = format!("/v1/agent/conversations/{id}");
    let (status, body) = call(&t.app, "GET", &uri, Some(&other), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "agent.conversation_not_found");
    assert!(!body.to_string().contains("۰۹۱۲"));

    for conversation_id in [id.as_str(), "made-up"] {
        let (status, body) = call(
            &t.app,
            "POST",
            "/v1/agent/chat",
            Some(&other),
            Some(json!({"conversation_id": conversation_id, "text": "ادامه"})),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["code"], "agent.conversation_not_found");
    }
    assert_eq!(f.seen.lock().unwrap().len(), 1);

    // The owner still has it, untouched.
    let (status, body) = call(&t.app, "GET", &uri, Some(&t.owner), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["messages"].as_array().unwrap().len(), 2);
    let (status, _) = call(
        &t.app,
        "GET",
        "/v1/agent/conversations/made-up",
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_page_context_reaches_the_model_and_stays_out_of_history() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    f.script.lock().unwrap().push_back(Ok(AiResponse {
        content: "این صفحه را دیدم.".into(),
        tool_calls: vec![],
        usage: None,
    }));
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "تیتر این صفحه را کوتاه کن",
                    "context": {"type": "page", "id": t.page_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The model sees one context line naming the page, then the text.
    {
        let seen = f.seen.lock().unwrap();
        let last_user = seen[0]
            .messages
            .iter()
            .rev()
            .find(|m| m.role == karb_core::capability::Role::User)
            .unwrap();
        let (line, text) = last_user.content.split_once('\n').unwrap();
        assert!(line.starts_with("[context] "), "{line}");
        assert!(
            line.contains(&t.page_id) && line.contains("/home") && line.contains("خانه"),
            "{line}"
        );
        assert_eq!(text, "تیتر این صفحه را کوتاه کن");
    }

    // The person's history shows only what they wrote.
    let id = body["conversation_id"].as_str().unwrap();
    let (_, history) = call(
        &t.app,
        "GET",
        &format!("/v1/agent/conversations/{id}"),
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(
        history["messages"][0]["content"],
        "تیتر این صفحه را کوتاه کن"
    );
}

#[tokio::test]
async fn a_page_context_is_checked() {
    let t = setup(Capabilities::default().with_ai(fake(vec![]))).await;
    // No such page.
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام", "context": {"type": "page", "id": "nope"}})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["code"], "entity.not_found");
    // An unknown kind of context is refused before any model call.
    let (status, _) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "سلام", "context": {"type": "post", "id": t.page_id}})),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
    // A person who may chat but not read pages gets no page context.
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-chat', 'chatter', '[\"agent:chat\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    // A password made at run time: the test needs a second person, not a fixed secret.
    let password = format!("pw-{}", t.page_id);
    create_user(&t.state.pool, "chatter", &password, "chatter")
        .await
        .unwrap();
    let chatter = login_with(&t.app, "chatter", &password).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&chatter),
        Some(json!({"text": "سلام", "context": {"type": "page", "id": t.page_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "auth.forbidden");
}

/// One stored message, as a turn would have left it.
async fn stored(t: &T, id: &str, owner: &str, seq: i64, role: &str, content: &str, at: &str) {
    sqlx::query(
        "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(owner)
    .bind(seq)
    .bind(role)
    .bind(
        json!({"role": role, "content": content, "tool_calls": [], "tool_call_id": null})
            .to_string(),
    )
    .bind(at)
    .execute(&t.state.pool)
    .await
    .unwrap();
}

async fn sub_of(t: &T, username: &str) -> String {
    sqlx::query_scalar("SELECT id FROM users WHERE username = ?")
        .bind(username)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_conversation_list_is_the_persons_own_newest_twenty() {
    let t = setup(Capabilities::default()).await;
    let owner = sub_of(&t, "owner").await;
    let uri = "/v1/agent/conversations";
    let (status, body) = call(&t.app, "GET", uri, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    let (status, body) = call(&t.app, "GET", uri, Some(&t.owner), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({"conversations": []}));

    for n in 1..=21 {
        let id = format!("c{n:02}");
        let at = format!("2026-01-{n:02}T00:00:00.000Z");
        stored(&t, &id, &owner, 1, "user", &format!("پرسش {n}"), &at).await;
    }
    // The oldest is written in again: the last message's time orders it.
    let late = "2026-02-01T00:00:00.000Z";
    stored(&t, "c01", &owner, 2, "assistant", "پاسخ", late).await;
    stored(&t, "c01", &owner, 3, "user", "ادامه", late).await;
    // Somebody else's, and one with two owners, are never listed.
    let newest = "2026-03-01T00:00:00.000Z";
    stored(&t, "theirs", "somebody", 1, "user", "۰۹۱۲", newest).await;
    stored(&t, "mixed", &owner, 1, "user", "۰۹۱۳", newest).await;
    stored(&t, "mixed", "somebody", 2, "user", "۰۹۱۴", newest).await;

    let (status, body) = call(&t.app, "GET", uri, Some(&t.owner), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let list = body["conversations"].as_array().unwrap();
    let ids: Vec<&str> = list.iter().map(|c| c["id"].as_str().unwrap()).collect();
    let mut expected = vec!["c01".to_owned()];
    expected.extend((3..=21).rev().map(|n| format!("c{n:02}")));
    assert_eq!(ids, expected);
    assert_eq!(
        list[0],
        json!({"id": "c01", "title": "پرسش 1", "updated_at": late})
    );
    assert!(!body.to_string().contains("۰۹۱"));
}

#[tokio::test]
async fn a_conversation_title_is_the_typed_words_cut_to_sixty_characters() {
    let t = setup(Capabilities::default()).await;
    let owner = sub_of(&t, "owner").await;
    let long = "ی".repeat(80);
    let with_context = "[context] The owner is editing a page.\nتیتر را\nکوتاه کن";
    for (day, id, content) in [
        (4, "long", long.as_str()),
        (3, "context", with_context),
        (2, "only-context", "[context] The owner is editing a page."),
        (1, "empty", ""),
    ] {
        let at = format!("2026-01-0{day}T00:00:00.000Z");
        stored(&t, id, &owner, 1, "user", content, &at).await;
        // A later message never gives the title.
        stored(&t, id, &owner, 2, "user", "بعدی", &at).await;
    }
    let (status, body) = call(
        &t.app,
        "GET",
        "/v1/agent/conversations",
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let titles: Vec<&str> = body["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        titles,
        ["ی".repeat(60).as_str(), "تیتر را کوتاه کن", "", ""]
    );
}

#[tokio::test]
async fn a_chat_shows_in_its_persons_list_only_with_the_right_to_chat() {
    let f = fake(vec![Ok(AiResponse {
        content: "سلام.".into(),
        tool_calls: vec![],
        usage: None,
    })]);
    let t = setup(Capabilities::default().with_ai(f)).await;
    let (status, sent) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "تیتر را کوتاه کن",
                    "context": {"type": "page", "id": t.page_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    let uri = "/v1/agent/conversations";
    let (_, body) = call(&t.app, "GET", uri, Some(&t.owner), None).await;
    let list = body["conversations"].as_array().unwrap();
    assert_eq!(list.len(), 1, "{body}");
    assert_eq!(list[0]["id"], sent["conversation_id"]);
    assert_eq!(list[0]["title"], "تیتر را کوتاه کن");
    assert!(list[0]["updated_at"].as_str().unwrap().ends_with('Z'));

    // Made at run time: no secret literal in the source.
    let password = format!("pw-{:016x}", rand::random::<u64>());
    create_user(&t.state.pool, "other", &password, "admin")
        .await
        .unwrap();
    let other = login_with(&t.app, "other", &password).await;
    let (_, body) = call(&t.app, "GET", uri, Some(&other), None).await;
    assert_eq!(body, json!({"conversations": []}));

    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    create_user(&t.state.pool, "editor", &password, "editor")
        .await
        .unwrap();
    let editor = login_with(&t.app, "editor", &password).await;
    let (by_id, _) = call(&t.app, "GET", &format!("{uri}/x"), Some(&editor), None).await;
    let (listed, _) = call(&t.app, "GET", uri, Some(&editor), None).await;
    assert_eq!(
        listed == StatusCode::FORBIDDEN,
        by_id == StatusCode::FORBIDDEN
    );
}

/// A 2000 x 100 picture kept as `subject`'s private file.
async fn stored_picture(t: &T, subject: &str) -> (String, Vec<u8>) {
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2000, 100)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let png = png.into_inner();
    let file = t
        .state
        .files
        .storage
        .put_small(
            &Ctx::system(Actor::system()),
            subject,
            Kind::File,
            "prices.png",
            "image/png",
            png.clone(),
        )
        .await
        .unwrap();
    (file.id, png)
}

async fn switch_pictures_on(t: &T) {
    let (status, body) = call(
        &t.app,
        "PUT",
        "/v1/settings/ai",
        Some(&t.owner),
        Some(json!({"value": {"mode": "online", "pictures": true}, "version": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

async fn ask_about(t: &T, files: &[&str]) -> (StatusCode, Value) {
    call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "قیمت‌ها را بخوان", "attachments": files})),
    )
    .await
}

#[tokio::test]
async fn a_picture_is_refused_by_default_and_no_model_is_asked() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    let (file, _) = stored_picture(&t, SITE_SUBJECT).await;
    let (status, body) = ask_about(&t, &[&file]).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "ai.pictures_off");
    assert!(f.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_picture_goes_as_a_smaller_copy_and_history_keeps_its_id() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    switch_pictures_on(&t).await;
    let (file, original) = stored_picture(&t, SITE_SUBJECT).await;
    let (status, body) = ask_about(&t, &[&file]).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    {
        let seen = f.seen.lock().unwrap();
        let sent = &seen[0].messages.last().unwrap().pictures;
        assert_eq!(sent.len(), 1);
        assert_ne!(sent[0].bytes, original);
        let copy = image::load_from_memory(&sent[0].bytes).unwrap();
        assert_eq!((copy.width(), copy.height()), (1280, 64));
    }
    let images: Vec<i64> = sqlx::query_scalar("SELECT images FROM ai_invocation")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(images, [1]);
    let stored: String =
        sqlx::query_scalar("SELECT content FROM agent_message WHERE role = 'user'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    let stored: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(stored["pictures"], json!([{"file": file}]));

    let id = body["conversation_id"].as_str().unwrap();
    let (status, body) = call(
        &t.app,
        "GET",
        &format!("/v1/agent/conversations/{id}"),
        Some(&t.owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["messages"][0]["pictures"], json!([file]));
}

/// A picture uploaded in the person's own chat is read like one of the
/// site's own.
#[tokio::test]
async fn a_picture_of_one_s_own_chat_is_attached() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    switch_pictures_on(&t).await;
    let me: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let (file, _) = stored_picture(&t, &format!("chat:{me}")).await;
    let (status, body) = ask_about(&t, &[&file]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        f.seen.lock().unwrap()[0]
            .messages
            .last()
            .unwrap()
            .pictures
            .len(),
        1
    );
}

/// The assistant screen asks for views with every turn: its pictures must
/// reach the model on that path too, on either engine.
#[tokio::test]
async fn a_picture_goes_with_a_turn_that_can_draw_a_view() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    switch_pictures_on(&t).await;
    let (file, _) = stored_picture(&t, SITE_SUBJECT).await;
    let (status, body) = call(
        &t.app,
        "POST",
        "/v1/agent/chat",
        Some(&t.owner),
        Some(json!({"text": "قیمت‌ها را بخوان", "attachments": [file], "views": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let seen = f.seen.lock().unwrap();
    assert!(seen[0].tools.iter().any(|t| t.name == "view__show"));
    assert_eq!(seen[0].messages.last().unwrap().pictures.len(), 1);
}

#[tokio::test]
async fn only_a_file_of_the_site_can_be_attached() {
    let f = fake(vec![]);
    let t = setup(Capabilities::default().with_ai(f.clone())).await;
    switch_pictures_on(&t).await;
    let (theirs, _) = stored_picture(&t, "member-1").await;
    let (status, body) = ask_about(&t, &[&theirs]).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (status, body) = ask_about(&t, &["a", "b", "c"]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(f.seen.lock().unwrap().is_empty());
}
