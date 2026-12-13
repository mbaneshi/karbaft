//! A pack may not seed a form that this build cannot accept (issue #22):
//! in a build without the leads module, the professional pack's contact
//! forms would render but never store anything.

use karb_core::{
    config::Config,
    module::{Capabilities, Module},
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack,
};
#[cfg(feature = "leads")]
use {
    axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
    },
    http_body_util::BodyExt,
    tower::ServiceExt,
};

async fn site_with(modules: Vec<Box<dyn Module>>) -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (_app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    (state, dir)
}

#[tokio::test]
async fn pack_with_a_form_for_a_missing_entity_is_refused_before_writing() {
    // No leads module: nothing can accept the professional pack's forms.
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let pro = pack::by_name("professional").unwrap();
    for dry_run in [true, false] {
        let err = pack::apply(&state, &pro, &pack::PackVars::default(), dry_run)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("lead"), "{err}");
        assert!(err.contains("form"), "{err}");
    }
    // Nothing was written: the theme is still unset.
    let (_, version) = state.settings.get("theme").await.unwrap();
    assert_eq!(version, 0);
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn pack_with_forms_applies_when_the_target_exists() {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (state, _d) = site_with(modules).await;
    let pro = pack::by_name("professional").unwrap();
    pack::apply(&state, &pro, &pack::PackVars::default(), false)
        .await
        .unwrap();
}

/// karbaft.ir takes leads (the dental page's form), so its pack needs the
/// leads module; without it the whole pack is refused before writing.
#[tokio::test]
async fn karbaft_pack_is_refused_without_the_leads_module() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../sites/karbaft.ir");
    let kb = pack::load(dir).unwrap();
    let err = pack::apply(&state, &kb, &pack::PackVars::default(), true)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("lead"), "{err}");
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn karbaft_pack_applies_by_path() {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (state, _d) = site_with(modules).await;
    // Our own site is a customer (FD-24): its pack is not in the binary.
    assert!(pack::by_name("karbaft").is_none());
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../sites/karbaft.ir");
    let kb = pack::load(dir).unwrap();
    let changes = pack::apply(&state, &kb, &pack::PackVars::default(), false)
        .await
        .unwrap();
    let added: Vec<String> = changes.iter().map(|c| c.to_string()).collect();
    for want in [
        "+ theme theme",
        "+ page home",
        "+ page about",
        "+ page contact",
        "+ post karbaft-goes-live",
        "+ page terms",
        "+ page refund",
        "+ page services",
        "+ page dandanpezeshki",
        "+ chrome chrome",
        "+ plan consult-session",
        "+ plan basic-site-deposit",
    ] {
        assert!(added.iter().any(|a| a == want), "{want} not in {added:?}");
    }
    // Draft legal text and placeholder prices: nothing goes public or on
    // sale until the owner reviews it.
    for slug in ["privacy", "terms", "refund", "services", "dandanpezeshki"] {
        let published: bool = sqlx::query_scalar(
            "SELECT json_extract(data, '$.published') FROM site_page WHERE json_extract(data, '$.slug') = ?",
        )
        .bind(slug)
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert!(!published, "{slug} must be seeded as a draft");
    }
    let all = karb_core::plans::list_plans(&state.pool, true)
        .await
        .unwrap();
    assert_eq!(all.len(), 6);
    assert!(all.iter().all(|p| !p.active), "seeded plans are archived");
    // No draft marker a visitor could ever see (FD row of 2026-12-14); the
    // dental prices were locked by the founder.
    for p in &all {
        assert!(!p.description.contains("پیش‌نویس"), "{}", p.slug);
        let locked = p.description.contains("قفل‌شده");
        assert_eq!(locked, p.slug.starts_with("dental-"), "{}", p.slug);
    }
    // The blog posts wait for the founder's read before going live.
    for slug in ["clinic-website-cost-1405", "seven-patient-questions"] {
        let published: bool = sqlx::query_scalar(
            "SELECT json_extract(data, '$.published') FROM site_post WHERE json_extract(data, '$.slug') = ?",
        )
        .bind(slug)
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert!(!published, "{slug} must be seeded as a draft");
    }
    assert!(
        karb_core::plans::list_plans(&state.pool, false)
            .await
            .unwrap()
            .is_empty()
    );
    // Applying again keeps the plans as they are (the owner owns them).
    let again = pack::apply(&state, &kb, &pack::PackVars::default(), false)
        .await
        .unwrap();
    let again: Vec<String> = again.iter().map(|c| c.to_string()).collect();
    assert!(
        again.iter().any(|a| a == "= plan consult-session"),
        "{again:?}"
    );
    assert!(!again.iter().any(|a| a.starts_with('+')), "{again:?}");
}

/// A site with every module and karbaft.ir's pack applied.
#[cfg(feature = "leads")]
async fn karbaft_site() -> (Router, AppState, tempfile::TempDir) {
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
    let site = concat!(env!("CARGO_MANIFEST_DIR"), "/../../sites/karbaft.ir");
    pack::apply(
        &state,
        &pack::load(site).unwrap(),
        &pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    (app, state, dir)
}

#[cfg(feature = "leads")]
async fn get(app: &Router, path: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// karbaft.ir's home page is the landing page (#195, design §9.1): composed
/// from catalogue blocks in the design's order, with the sign-up strip
/// (lead intake, consent asked) right under the opening.
#[cfg(feature = "leads")]
#[tokio::test]
async fn karbaft_home_is_the_landing_page() {
    let (app, _state, _dir) = karbaft_site().await;
    let (status, html) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    let html = html.as_str();

    assert_eq!(html.matches("<h1").count(), 1, "one h1");
    assert!(html.contains("lead lead-compact"), "the compact form");
    assert!(html.contains("action=\"/f/home/start\""), "posts to intake");
    assert!(html.contains("name=\"consent\""), "asks for consent");
    assert!(html.contains("cards-strip"), "the trust strip");

    // The blocks, in the design's order.
    let ids = [
        "hero",
        "start",
        "trust",
        "suite",
        "industries",
        "steps",
        "plans",
        "manifesto",
        "roadmap",
        "academy",
        "faq",
    ];
    let mut at = Vec::new();
    let mut from = 0;
    for id in ids {
        let needle = format!("id=\"{id}\"");
        let found = html[from..]
            .find(&needle)
            .unwrap_or_else(|| panic!("{needle} is missing or out of order"));
        from += found + needle.len();
        at.push(from);
    }
    // While every plan is a draft, the plans block sends the visitor to the
    // sign-up form, not to the empty plans page; the academy entry to the blog.
    let between = |a: &str, b: &str| {
        let i = ids.iter().position(|x| *x == a).unwrap();
        let j = ids.iter().position(|x| *x == b).unwrap();
        &html[at[i]..at[j]]
    };
    assert!(between("plans", "manifesto").contains("href=\"#start\""));
    assert!(!between("plans", "manifesto").contains("href=\"/plans\""));
    assert!(between("academy", "faq").contains("href=\"/blog\""));
}

/// The page may not send a visitor to prices that are not there: while every
/// seeded plan is still a draft, `/plans` is empty, so the home page must
/// not say the prices are on it.
#[cfg(feature = "leads")]
#[tokio::test]
async fn the_landing_page_promises_no_prices_while_no_plan_is_on_sale() {
    let (app, _state, _dir) = karbaft_site().await;
    let (status, plans) = get(&app, "/plans").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        plans.contains("هنوز طرحی برای فروش نیست."),
        "the seeded plans are drafts"
    );
    let (_, home) = get(&app, "/").await;
    for claim in ["قیمت‌ها در صفحهٔ", "آنچه به کارتان می‌آید انتخاب کنید"]
    {
        assert!(!home.contains(claim), "the home page claims: {claim}");
    }
}

/// A directory pack with one page that uses `media/hero.png` twice (a prop
/// and a markdown image) and one post that uses it again.
fn media_pack(with_file: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let pack = serde_json::json!({
        "id": "m", "version": 1,
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": [{"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "t", "image_src": "media/hero.png", "image_alt": "a"}}]},
            {"blocks": [{"id": "body", "type": "text", "props": {"markdown": "![x](media/hero.png) and media/hero.png stays"}}]}
        ]}}],
        "posts": [{"slug": "p", "title": "p", "published": true, "published_at": null, "body": "![y](media/hero.png)"}]
    });
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    if with_file {
        std::fs::create_dir(dir.path().join("media")).unwrap();
        let img = image::RgbImage::from_pixel(64, 32, image::Rgb([10, 120, 200]));
        img.save(dir.path().join("media/hero.png")).unwrap();
    }
    dir
}

async fn media_count(state: &karb_server::app::AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM storage_object")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn page_json(state: &karb_server::app::AppState, table: &str, slug: &str) -> String {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT data FROM {table} WHERE json_extract(data, '$.slug') = ?"
    )))
    .bind(slug)
    .fetch_one(&state.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn pack_media_is_uploaded_once_and_rewritten() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let dir = media_pack(true);
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let changes: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert_eq!(
        changes.iter().filter(|c| *c == "+ media hero.png").count(),
        1,
        "{changes:?}"
    );
    assert_eq!(media_count(&state).await, 1);
    let home = page_json(&state, "site_page", "home").await;
    assert!(!home.contains("\"media/hero.png\""), "{home}");
    assert!(!home.contains("](media/"), "{home}");
    assert!(home.contains("\"/media/"), "{home}");
    assert!(home.contains("](/media/"), "{home}");
    assert!(
        home.contains("and media/hero.png stays"),
        "plain prose is untouched: {home}"
    );
    let post = page_json(&state, "site_post", "p").await;
    assert!(post.contains("](/media/"), "{post}");

    // A second apply keeps everything and uploads nothing.
    let again: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert!(!again.iter().any(|c| c.starts_with('+')), "{again:?}");
    assert_eq!(media_count(&state).await, 1);
}

#[tokio::test]
async fn pack_media_dry_run_reports_and_writes_nothing() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let dir = media_pack(true);
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let changes: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), true)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert!(
        changes.iter().any(|c| c == "+ media hero.png"),
        "{changes:?}"
    );
    assert_eq!(media_count(&state).await, 0);
}

#[tokio::test]
async fn missing_pack_media_fails_before_any_write() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let dir = media_pack(false);
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    for dry_run in [true, false] {
        let err = pack::apply(&state, &p, &pack::PackVars::default(), dry_run)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("hero.png"), "{err}");
    }
    let (_, version) = state.settings.get("theme").await.unwrap();
    assert_eq!(version, 0, "nothing written");
    assert_eq!(media_count(&state).await, 0);
}
