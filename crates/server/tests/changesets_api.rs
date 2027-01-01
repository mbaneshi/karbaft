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
};
use karb_server::app::{AppState, build_app};
use karb_site::changeset::Op;
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    page_id: String,
    changeset_id: String,
    _dir: tempfile::TempDir,
}

const BANNER: &str = "پیش‌نمایش — هنوز منتشر نشده";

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

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, String) {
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
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    let user = create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]}]}});
    let (status, _, body) = call(
        &app,
        "POST",
        "/v1/entities/page",
        Some(&admin),
        Some(json!({"data": page})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let page_id = serde_json::from_str::<Value>(&body).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let agent = Ctx::system(Actor {
        sub: format!("agent:{}", user.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    let changeset_id = state
        .changesets
        .propose(
            &agent,
            "تیتر تازه",
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": page_id, "version": 1, "block_id": "hero",
                              "props": {"title": "تیتر تازه"}}),
            }],
            None,
        )
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        page_id,
        changeset_id,
        _dir: dir,
    }
}

#[tokio::test]
async fn preview_renders_after_with_banner_and_noindex() {
    let t = setup().await;
    let uri = format!("/v1/changesets/{}/preview/{}", t.changeset_id, t.page_id);
    let (status, headers, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("تیتر تازه"), "{body}");
    assert!(body.contains(BANNER));
    assert_eq!(headers["x-robots-tag"], "noindex");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    // A form in the preview sends nothing: the live page would take it.
    assert_eq!(
        headers[header::CONTENT_SECURITY_POLICY],
        "form-action 'none'"
    );

    let (status, headers, body) = call(&t.app, "GET", "/", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("تیتر قدیمی"));
    assert!(!body.contains("تیتر تازه"));
    assert!(!body.contains(BANNER));
    assert!(headers.get("x-robots-tag").is_none());

    let uri = format!("/v1/changesets/{}/preview/other", t.changeset_id);
    let (status, _, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["code"],
        "changeset.not_found"
    );
}

#[tokio::test]
async fn preview_requires_session() {
    let t = setup().await;
    let uri = format!("/v1/changesets/{}/preview/{}", t.changeset_id, t.page_id);
    let (status, _, _) = call(&t.app, "GET", &uri, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reader_cannot_approve() {
    let t = setup().await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?, 'reader', ?)")
        .bind("00000000-0000-7000-8000-0000000000aa")
        .bind(json!(["page:read", "changeset:read"]).to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "reader", "pw-123456", "reader")
        .await
        .unwrap();
    let reader = login(&t.app, "reader").await;
    let (status, _, body) = call(&t.app, "GET", "/v1/changesets", Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for action in ["approve", "reject"] {
        let uri = format!("/v1/changesets/{}/{action}", t.changeset_id);
        let (status, _, body) = call(&t.app, "POST", &uri, Some(&reader), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap()["code"],
            "auth.forbidden"
        );
    }
}

#[tokio::test]
async fn list_read_approve_over_http() {
    let t = setup().await;
    let (status, _, body) = call(
        &t.app,
        "GET",
        "/v1/changesets?status=proposed",
        Some(&t.admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = serde_json::from_str::<Value>(&body).unwrap()["items"].clone();
    assert_eq!(items.as_array().unwrap().len(), 1);
    assert_eq!(items[0]["changes"][0]["page_id"], t.page_id.as_str());
    assert_eq!(
        items[0]["changes"][0]["after"]["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "تیتر تازه"
    );

    let uri = format!("/v1/changesets/{}/approve", t.changeset_id);
    let (status, _, body) = call(&t.app, "POST", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _, body) = call(&t.app, "POST", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["code"],
        "changeset.decided"
    );

    let uri = format!("/v1/changesets/{}", t.changeset_id);
    let (status, _, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["status"],
        "applied"
    );
    let (_, _, body) = call(&t.app, "GET", "/", None, None).await;
    assert!(body.contains("تیتر تازه"));

    let (status, _, body) = call(&t.app, "GET", "/v1/changesets/nope", Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["code"],
        "changeset.not_found"
    );
}

#[tokio::test]
async fn stale_approve_is_409() {
    let t = setup().await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "ویرایش انسان"}}]}]}});
    let uri = format!("/v1/entities/page/{}", t.page_id);
    let (status, _, _) = call(
        &t.app,
        "PUT",
        &uri,
        Some(&t.admin),
        Some(json!({"data": page, "version": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let uri = format!("/v1/changesets/{}/approve", t.changeset_id);
    let (status, _, body) = call(&t.app, "POST", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["code"],
        "changeset.stale"
    );
}

#[tokio::test]
async fn a_page_change_previews_the_moved_block() {
    let t = setup().await;
    let agent = Ctx::system(Actor {
        sub: "agent:x".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    let id = t
        .state
        .changesets
        .propose(
            &agent,
            "جابه‌جایی",
            vec![Op {
                command: "page.change".into(),
                input: json!({"page_id": t.page_id, "version": 1, "ops": [
                    {"op": "add", "parent": "section-1", "after": "hero",
                     "node": {"id": "note", "type": "text", "props": {"markdown": "بند جابه‌جاشده"}}},
                    {"op": "move", "id": "note", "parent": "section-1", "after": null}
                ]}),
            }],
            None,
        )
        .await
        .unwrap();
    let uri = format!("/v1/changesets/{id}/preview/{}", t.page_id);
    let (status, headers, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let moved = body.find("بند جابه‌جاشده").expect("the moved block renders");
    let hero = body.find("تیتر قدیمی").expect("the hero renders");
    assert!(moved < hero, "the moved block comes first");
    assert!(body.contains(BANNER));
    assert_eq!(headers["x-robots-tag"], "noindex");
}

/// A page that says two things of one key is one nobody can read: a change of one piece
/// would write over the whole of it, so all three refuse and it stays as it
/// was. A person writes the whole page anew.
#[tokio::test]
async fn a_change_of_one_piece_never_writes_over_a_page_nobody_can_read() {
    let t = setup().await;
    let stored = || async {
        sqlx::query_scalar::<_, String>("SELECT data FROM site_page WHERE id = ?")
            .bind(&t.page_id)
            .fetch_one(&t.state.pool)
            .await
            .unwrap()
    };
    let sound = stored().await;
    let twice = sound.replacen('{', r#"{"title":"other","#, 1);
    sqlx::query("UPDATE site_page SET data = ? WHERE id = ?")
        .bind(&twice)
        .bind(&t.page_id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (id, props) = (&t.page_id, json!({"title": "نو"}));
    for (command, input) in [
        (
            "page.change",
            json!({"page_id": id, "version": 1,
                   "ops": [{"op": "set", "id": "hero", "props": props}]}),
        ),
        (
            "page.set_block",
            json!({"page_id": id, "version": 1, "block_id": "hero", "props": props}),
        ),
        (
            "page.add_block",
            json!({"page_id": id, "version": 1, "after": null,
                   "block": {"id": "more", "type": "hero", "props": props}}),
        ),
    ] {
        let uri = format!("/v1/commands/{command}");
        let (status, _, body) = call(&t.app, "POST", &uri, Some(&t.admin), Some(input)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{command} {body}");
        assert!(body.contains("record.two_values"), "{command} {body}");
        assert_eq!(stored().await, twice, "{command}");
    }
    let whole: Value = serde_json::from_str(&sound).unwrap();
    let input = json!({"id": id, "version": 1, "data": whole});
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/commands/page.update",
        Some(&t.admin),
        Some(input),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let now: Value = serde_json::from_str(&stored().await).unwrap();
    assert_eq!(now["title"], whole["title"]);
}
