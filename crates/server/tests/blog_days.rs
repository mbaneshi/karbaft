//! What the blog says about a post (#449, #924): the day is the site's own,
//! only a first line that begins with the excerpt mark is left out of the
//! article, and a pack's post without a date gets none from the import.

use axum::{Router, body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::{
    app::{AppState, build_app},
    pack::{self, PackVars},
};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    setup_in("Asia/Tehran").await
}

async fn setup_in(zone: &str) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.timezone = zone.to_owned();
    let (app, state) = build_app(config).await.unwrap();
    (app, state, dir)
}

async fn get(app: &Router, uri: &str) -> String {
    let req = Request::get(uri).body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert!(res.status().is_success(), "{uri}: {}", res.status());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

async fn create(state: &AppState, command: &str, data: Value) {
    let owner = Actor {
        sub: "u1".into(),
        username: "admin".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    };
    let ctx = Ctx::system(owner);
    let input = json!({ "data": data });
    if let Err(e) = state.commands.run(&ctx, command, input).await {
        panic!("{command}: {e:?}");
    }
}

async fn post(state: &AppState, slug: &str, body: &str, at: Option<&str>) {
    let data = json!({"slug": slug, "title": slug, "body": body,
                      "published": true, "published_at": at});
    create(state, "post.create", data).await;
}

/// 22:00 UTC is 01:30 of the next day in Tehran.
const LATE: &str = "2026-11-26T22:00:00.000Z";
const LATE_DAY: &str = r#"<time datetime="2026-11-27">۶ آذر ۱۴۰۵</time>"#;
const DAY: &str = r#"<time datetime="2026-11-26">۵ آذر ۱۴۰۵</time>"#;

#[tokio::test]
async fn a_post_shows_the_sites_own_day() {
    let (app, state, _dir) = setup().await;
    post(&state, "late", "متن", Some(LATE)).await;
    let block = |id: &str, variant: &str| json!({"id": id, "type": "posts", "variant": variant, "props": {"count": 3}});
    let doc = json!({"sections": [{"blocks": [block("a", "cards"), block("b", "list")]}]});
    let page = json!({"slug": "news", "title": "خبر", "published": true, "doc": doc});
    create(&state, "page.create", page).await;

    for uri in ["/blog", "/blog/late"] {
        let html = get(&app, uri).await;
        assert!(html.contains(LATE_DAY), "{uri}: {html}");
    }
    let html = get(&app, "/news").await;
    assert_eq!(html.matches(LATE_DAY).count(), 2, "{html}");
    // What a search engine reads says the same day as the page.
    #[cfg(feature = "seo")]
    {
        let site = json!({"name": "وبلاگ", "defaults": true});
        create(&state, "seo_site.create", site).await;
        let html = get(&app, "/blog/late").await;
        assert!(html.contains(r#""datePublished":"2026-11-27""#), "{html}");
    }
}

/// 21:00 UTC is 00:30 in Tehran: 7 Dey, not 6.
#[tokio::test]
async fn half_past_midnight_in_tehran_is_the_new_day() {
    let (app, state, _dir) = setup().await;
    post(&state, "dey", "متن", Some("2026-12-27T21:00:00Z")).await;
    let day = r#"<time datetime="2026-12-28">۷ دی ۱۴۰۵</time>"#;
    for uri in ["/blog", "/blog/dey"] {
        let html = get(&app, uri).await;
        assert!(html.contains(day), "{uri}: {html}");
    }
}

/// Lisbon is on UTC in winter and an hour ahead in summer.
#[tokio::test]
async fn a_site_in_lisbon_shows_lisbons_day() {
    let (app, state, _dir) = setup_in("Europe/Lisbon").await;
    for (slug, at, day) in [
        ("winter", "2026-12-27T21:00:00Z", "2026-12-27"),
        ("winter-late", "2026-12-27T23:30:00Z", "2026-12-27"),
        ("summer", "2026-07-14T21:00:00Z", "2026-07-14"),
        // 00:30 of the next day there.
        ("summer-late", "2026-07-14T23:30:00Z", "2026-07-15"),
    ] {
        post(&state, slug, "texto", Some(at)).await;
        let html = get(&app, &format!("/blog/{slug}")).await;
        let time = format!(r#"<time datetime="{day}">"#);
        assert!(html.contains(&time), "{slug}: {html}");
    }
    let html = get(&app, "/blog").await;
    for (day, posts) in [("2026-12-27", 2), ("2026-07-14", 1), ("2026-07-15", 1)] {
        let time = format!(r#"<time datetime="{day}">"#);
        assert_eq!(html.matches(&time).count(), posts, "{day}: {html}");
    }
}

/// A time in the day, a time with no zone (UTC, as the feed reads it) and a
/// bare day, which is a day already and no instant.
#[tokio::test]
async fn a_day_that_was_right_stays() {
    let (app, state, _dir) = setup().await;
    for (slug, at) in [
        ("noon", "2026-11-26T09:00:00.000Z"),
        ("no-zone", "2026-11-26T09:00:00"),
        ("bare", "2026-11-26"),
    ] {
        post(&state, slug, "متن", Some(at)).await;
        let html = get(&app, &format!("/blog/{slug}")).await;
        assert!(html.contains(DAY), "{slug}: {html}");
    }
    assert_eq!(get(&app, "/blog").await.matches(DAY).count(), 3);
}

#[tokio::test]
async fn only_a_first_line_that_begins_with_the_mark_is_left_out() {
    let (app, state, _dir) = setup().await;
    post(&state, "marked", "<!--excerpt: کوتاه -->\nمتن کامل", None).await;
    let how = "راهنما: نشان <!--excerpt: ... --> در سطر اول می‌آید.\nسطر دوم";
    post(&state, "guide", how, None).await;

    let html = get(&app, "/blog/marked").await;
    assert!(html.contains("متن کامل"), "{html}");
    assert!(!html.contains("کوتاه"), "{html}");
    let html = get(&app, "/blog/guide").await;
    assert!(html.contains("راهنما: نشان"), "{html}");
    assert!(html.contains("سطر دوم"), "{html}");
}

/// The day of the import is not the day the post was written.
#[tokio::test]
async fn a_packs_post_without_a_date_stays_without_one() {
    let (app, state, dir) = setup().await;
    let pack = json!({
        "id": "v", "version": 1,
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": [],
        "posts": [
            {"slug": "undated", "title": "بی‌تاریخ", "published": true, "published_at": null, "body": "متن"},
            {"slug": "dated", "title": "باتاریخ", "published": true, "published_at": "2026-11-26", "body": "متن"}
        ]
    });
    let from = dir.path().join("pack");
    std::fs::create_dir(&from).unwrap();
    std::fs::write(from.join("pack.json"), pack.to_string()).unwrap();
    let pack = pack::load(from.to_str().unwrap()).unwrap();
    pack::apply(&state, &pack, &PackVars::default(), false)
        .await
        .unwrap();

    assert!(!get(&app, "/blog/undated").await.contains("<time"));
    let html = get(&app, "/blog").await;
    assert_eq!(html.matches("<time").count(), 1, "{html}");
    // Dated posts come first; one without a date is still listed.
    let at = |slug: &str| html.find(&format!("/blog/{slug}\"")).unwrap();
    assert!(at("dated") < at("undated"), "{html}");
}
