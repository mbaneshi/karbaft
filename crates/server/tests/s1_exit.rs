#![cfg(feature = "leads")]

//! The S1 exit test: a site seeded from the professional-services pack
//! takes a lead through the public form, the owner is notified on the
//! linked chat, and the event log still verifies.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{Capabilities, FakeMessenger, Update},
    clock::SystemClock,
    config::Config,
    ctx::Ctx,
    eventlog,
    module::Module,
    notify::{self, NotifySettings},
    outbox,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackChange},
};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    caps: Capabilities,
    fake: Arc<FakeMessenger>,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let fake = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default().with_messenger(fake.clone());
    let (app, state) = build_app_with(config, modules, caps.clone()).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    T {
        app,
        state,
        caps,
        fake,
        _dir: dir,
    }
}

async fn login(app: &Router) -> String {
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
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    send(app, Request::get(uri).body(Body::empty()).unwrap()).await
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

async fn page_count(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

fn professional() -> pack::Pack {
    pack::by_name("professional")
        .unwrap()
        .expect("the professional pack is built in")
}

#[tokio::test]
async fn pack_apply_is_idempotent() {
    let t = setup().await;
    let first = pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    let added = |kind: &str| {
        first
            .iter()
            .filter(|c| matches!(c, PackChange::Added { kind: k, .. } if k == kind))
            .count()
    };
    assert_eq!(added("page"), 4, "{first:?}");
    assert_eq!(added("post"), 1, "{first:?}");
    assert_eq!(page_count(&t).await, 4);

    let second = pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert_eq!(second.len(), first.len());
    assert!(
        second.iter().all(|c| matches!(c, PackChange::Kept { .. })),
        "{second:?}"
    );
    assert_eq!(page_count(&t).await, 4);
    // Every write went through a command as the system actor.
    let kinds: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT actor_kind FROM event_log WHERE entity_type IN ('page', 'post', 'settings')",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(kinds, vec!["system".to_owned()]);
}

#[tokio::test]
async fn pack_dry_run_writes_nothing() {
    let t = setup().await;
    let events = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM event_log")
            .fetch_one(&t.state.pool)
            .await
            .unwrap()
    };
    let before = events().await;
    let changes = pack::apply(&t.state, &professional(), &pack::PackVars::default(), true)
        .await
        .unwrap();
    // Module switches (#366) are reported but not counted here.
    let content: Vec<_> = changes
        .iter()
        .filter(|c| !matches!(c, PackChange::Added { kind, .. } | PackChange::Kept { kind, .. } if kind == "module"))
        .collect();
    // Seven, plus the page builder switch that version 2 of the pack seeds
    // (UI primitives stage 5d-2), the folded phone menu, and the site's name
    // and line.
    assert_eq!(content.len(), 10, "{changes:?}");
    assert!(changes.contains(&PackChange::Added {
        kind: "layout".into(),
        slug: "layout".into()
    }));
    assert!(
        content
            .iter()
            .all(|c| matches!(c, PackChange::Added { .. })),
        "{changes:?}"
    );
    // Every module but leads (and the kernel) would go off; nothing did.
    assert!(changes.contains(&PackChange::Added {
        kind: "module".into(),
        slug: "crm off".into()
    }));
    assert!(t.state.modules.is_enabled("crm"));
    assert_eq!(page_count(&t).await, 0);
    assert_eq!(events().await, before);
}

#[tokio::test]
async fn pack_keeps_an_owner_edited_page_and_theme() {
    let t = setup().await;
    let admin = login(&t.app).await;
    let page = json!({"slug": "about", "title": "دربارهٔ من", "published": true,
        "doc": {"sections": []}});
    let (status, _) = send(
        &t.app,
        Request::post("/v1/entities/page")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({"data": page}).to_string()))
            .unwrap(),
    )
    .await;
    assert!(status.is_success());
    let theme = json!({"group": "theme", "version": 0,
        "value": {"primary": "#000000", "accent": "#FFFFFF", "radius": 0, "scale": 1.0}});
    let (status, body) = send(
        &t.app,
        Request::post("/v1/commands/settings.update")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(theme.to_string()))
            .unwrap(),
    )
    .await;
    assert!(status.is_success(), "{body}");

    let changes = pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert!(changes.contains(&PackChange::Kept {
        kind: "page".into(),
        slug: "about".into()
    }));
    assert!(changes.contains(&PackChange::Kept {
        kind: "theme".into(),
        slug: "theme".into()
    }));
    let title: String = sqlx::query_scalar(
        "SELECT json_extract(data, '$.title') FROM site_page WHERE json_extract(data, '$.slug') = 'about'",
    )
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(title, "دربارهٔ من");
    let (_, body) = get(&t.app, "/").await;
    assert!(body.contains("#000000"), "owner theme kept");
}

#[tokio::test]
async fn pack_seeds_brain_once() {
    let t = setup().await;
    // The name as seeded: the pack's `{{business_name|…}}` filled with no vars.
    let filled = pack::fill(&professional(), &pack::PackVars::default()).unwrap();
    let brain = filled.brain.expect("pack has a brain");
    let name = brain["name"].as_str().unwrap().to_owned();
    assert!(!name.is_empty() && !name.contains("{{"), "{name}");
    pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    let (v, version) = t.state.settings.get("brain").await.unwrap();
    assert_eq!(v["name"], name.as_str());

    let admin = login(&t.app).await;
    let mut edited = v.clone();
    edited["name"] = json!("نام تازه");
    let (status, body) = send(
        &t.app,
        Request::post("/v1/commands/settings.update")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"group": "brain", "value": edited, "version": version}).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert!(status.is_success(), "{body}");

    let changes = pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert!(changes.contains(&PackChange::Kept {
        kind: "brain".into(),
        slug: "brain".into()
    }));
    let (v, _) = t.state.settings.get("brain").await.unwrap();
    assert_eq!(v["name"], "نام تازه");
}

#[tokio::test]
async fn north_star_slice() {
    let t = setup().await;
    // 1. Seed the site.
    pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();

    // 2. Link the owner's chat: a code from the dashboard command, sent to the bot.
    let admin = login(&t.app).await;
    let (status, body) = send(
        &t.app,
        Request::post("/v1/commands/notify.link_code")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let code = serde_json::from_str::<Value>(&body).unwrap()["code"]
        .as_str()
        .unwrap()
        .to_owned();
    t.fake.inbox.lock().unwrap().push(Update {
        update_id: 1,
        chat_id: "777".into(),
        text: code,
        ..Default::default()
    });
    // The background poller may get there first; either way the chat is linked.
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let mut offset = 0;
    notify::poll_links(&t.state.settings, &t.caps, &ctx, &mut offset)
        .await
        .unwrap();
    let linked = t
        .state
        .settings
        .get_typed::<NotifySettings>()
        .await
        .unwrap();
    assert_eq!(linked.bale_chat_id.as_deref(), Some("777"));

    // 3. The home page from the pack.
    let (status, home) = get(&t.app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(home.contains("دفتر مشاوره"), "{home}");
    // The hero's `#contact` button lands on the form.
    assert!(home.contains(r##"href="#contact""##), "{home}");
    assert!(home.contains(r#"id="contact""#), "{home}");
    assert!(home.contains('\u{200c}'), "ZWNJ kept");

    // 4–5. A visitor submits the contact form without JavaScript.
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let form = [
        ("name", "مریم"),
        ("phone", "+98 912 000 1122"),
        ("message", "برای نقشه‌برداری یک زمین تماس بگیرید."),
        ("website", ""),
    ]
    .iter()
    .map(|(k, v)| format!("{k}={}", enc(v)))
    .collect::<Vec<_>>()
    .join("&");
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post("/f/home/contact")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(form))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    // Back to the page, scrolled to the form's thank-you note.
    assert_eq!(
        res.headers().get(header::LOCATION).unwrap(),
        "/?sent=1#contact"
    );

    // 6. The owner sees the lead, phone normalised.
    let (status, body) = send(
        &t.app,
        Request::get("/v1/entities/lead")
            .header(header::COOKIE, &admin)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list: Value = serde_json::from_str(&body).unwrap();
    let lead = &list["items"][0]["data"];
    assert_eq!(lead["name"], "مریم", "{body}");
    assert_eq!(lead["phone"], "09120001122", "{body}");

    // 7–8. One outbox run delivers the notification. The background worker
    // may deliver it instead, so wait (bounded) for the message itself.
    outbox::run_due(&t.state.pool, &t.caps, &SystemClock, 20)
        .await
        .unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let found = t
            .fake
            .sent
            .lock()
            .unwrap()
            .iter()
            .any(|(chat, text)| chat == "777" && text.contains("سرنخ تازه"));
        if found {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "no lead notification: {:?}",
            t.fake.sent.lock().unwrap()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // 9. Logged as the visitor's act.
    let kind: String =
        sqlx::query_scalar("SELECT actor_kind FROM event_log WHERE event = 'lead.created'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(kind, "visitor");

    // 10. The hash chain holds.
    let v = eventlog::verify(&t.state.pool).await.unwrap();
    assert_eq!(v.first_bad_seq, None);
}

#[tokio::test]
async fn blog_post_from_pack_renders() {
    let t = setup().await;
    pack::apply(&t.state, &professional(), &pack::PackVars::default(), false)
        .await
        .unwrap();
    let (status, body) = get(&t.app, "/blog/welcome").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = get(&t.app, "/contact").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = get(&t.app, "/about").await;
    assert_eq!(status, StatusCode::OK);
}

#[test]
fn unknown_pack_is_none() {
    assert!(pack::by_name("nope").unwrap().is_none());
}
