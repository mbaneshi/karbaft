#![cfg(feature = "leads")]

//! The S2 exit test: the owner chats, the agent proposes a changeset, the
//! owner previews and approves it, the public site changes, and the new
//! form takes a lead. No provider request ever sees the owner's phone.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{AiResponse, FakeAi, ToolCall},
    config::Config,
    eventlog,
    module::{Capabilities, Module},
};
use karb_server::{
    app::{AppState, build_app_with},
    pack,
};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> (StatusCode, String) {
    let mut req = Request::get(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    send(app, req.body(Body::empty()).unwrap()).await
}

async fn post_json(app: &Router, uri: &str, cookie: &str, body: Value) -> (StatusCode, Value) {
    let (status, text) = send(
        app,
        Request::post(uri)
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
    )
    .await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn call(id: &str, name: &str, args: Value) -> AiResponse {
    AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: id.into(),
            name: name.into(),
            arguments: args.to_string(),
        }],
        usage: None,
    }
}

async fn setup(fake: Arc<FakeAi>) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_ai(fake);
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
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
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

#[tokio::test]
async fn north_star_agent() {
    let fake = Arc::new(FakeAi::default());
    let (app, state, _dir) = setup(fake.clone()).await;
    // 1. Seed the site.
    pack::apply(
        &state,
        // The professional pack as it was before version 2 (stage 5d-2,
        // #670): the script below adds a form with the `page.add_block`
        // alias after `services`, which that alias finds only at the top of
        // a section; version 2 places `services` inside a grid.
        &pack::from_path(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/packs-before-stage5/professional"),
        )
        .expect("the frozen professional pack"),
        &pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    let page_id: String =
        sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'home'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    let old_headline: String = sqlx::query_scalar(
        "SELECT json_extract(data, '$.doc.sections[0].blocks[0].props.title') FROM site_page WHERE id = ?",
    )
    .bind(&page_id)
    .fetch_one(&state.pool)
    .await
    .unwrap();

    // 2. The owner logs in.
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success(), "login");
    let owner = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    // 3. The agent reads the page, edits the headline, adds a form, replies.
    let new_headline = "نقشه‌برداری دقیق در تهران";
    fake.script.lock().unwrap().extend([
        Ok(call("c1", "read__page", json!({"id": page_id}))),
        Ok(call(
            "c2",
            "page__set_block",
            json!({"page_id": page_id, "block_id": "hero", "props": {"title": new_headline}}),
        )),
        Ok(call(
            "c3",
            "page__add_block",
            json!({"page_id": page_id, "after": "services", "block": {
                "id": "contact-2", "type": "form",
                "props": {"title": "تماس با ما", "target": "lead", "submit_label": "ارسال"}}}),
        )),
        Ok(AiResponse {
            content: "تیتر را عوض کردم و زیر خدمات یک فرم تماس گذاشتم. پیش‌نمایش آماده است.".into(),
            tool_calls: vec![],
            usage: None,
        }),
    ]);
    let (status, body) = post_json(
        &app,
        "/v1/agent/chat",
        &owner,
        json!({"text": "تیتر را به \"نقشه‌برداری دقیق در تهران\" تغییر بده و زیر خدمات یک فرم تماس اضافه کن. شماره من ۰۹۱۲۳۴۵۶۷۸۹ است"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // 4. A Persian reply and a changeset.
    let reply = body["reply"].as_str().unwrap();
    assert!(
        reply
            .chars()
            .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
    );
    let changeset_id = body["changeset_id"]
        .as_str()
        .expect("changeset_id")
        .to_owned();

    // 5. The private preview shows both changes.
    let (status, preview) = get(
        &app,
        &format!("/v1/changesets/{changeset_id}/preview/{page_id}"),
        Some(&owner),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert!(preview.contains(new_headline), "{preview}");
    assert!(preview.contains("<form"), "{preview}");
    assert!(preview.contains("پیش‌نمایش — هنوز منتشر نشده"));

    // 6. The public site is untouched.
    let (_, home) = get(&app, "/", None).await;
    assert!(home.contains(&old_headline), "{home}");
    assert!(!home.contains(new_headline));
    assert!(!home.contains(r#"id="contact-2""#));

    // 7. The owner approves.
    let (status, body) = post_json(
        &app,
        &format!("/v1/changesets/{changeset_id}/approve"),
        &owner,
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // 8. The public site now has the new headline and the new form.
    let (_, home) = get(&app, "/", None).await;
    assert!(home.contains(new_headline), "{home}");
    assert!(!home.contains(&old_headline));
    assert!(home.contains(r#"id="contact-2""#), "{home}");

    // 9. The new form takes a lead through the S1 path.
    let peer: SocketAddr = "203.0.113.9:40000".parse().unwrap();
    let form = [
        ("name", "سارا"),
        ("phone", "+98 912 000 3344"),
        ("message", "درخواست نقشه‌برداری."),
        ("website", ""),
    ]
    .iter()
    .map(|(k, v)| format!("{k}={}", enc(v)))
    .collect::<Vec<_>>()
    .join("&");
    let res = app
        .clone()
        .oneshot(
            Request::post("/f/home/contact-2")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(form))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let leads: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'lead.created'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(leads, 1);

    // 10. The event log: who did what, in order.
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, actor_kind FROM event_log
         WHERE event IN ('agent.turn', 'changeset.proposed', 'page.updated', 'changeset.applied')
           AND actor_kind != 'system'
         ORDER BY seq",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();
    let got: Vec<(&str, &str)> = rows.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(
        got,
        vec![
            ("changeset.proposed", "agent"),
            ("agent.turn", "agent"),
            ("page.updated", "human"),
            ("page.updated", "human"),
            ("changeset.applied", "human"),
        ]
    );
    let v = eventlog::verify(&state.pool).await.unwrap();
    assert_eq!(v.first_bad_seq, None);

    // 11. The owner's phone never reached the provider.
    let seen = fake.seen.lock().unwrap();
    assert!(!seen.is_empty());
    for req in seen.iter() {
        let text = format!("{req:?}");
        assert!(!text.contains("09123456789"), "phone leaked");
        assert!(!text.contains("۰۹۱۲۳۴۵۶۷۸۹"), "phone leaked");
    }
}
