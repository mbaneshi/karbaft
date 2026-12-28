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
    // The pack names the leads module, which this build lacks (#366); a
    // pack without a module list still meets its form's missing target.
    let mut unlisted = pro.clone();
    unlisted.modules = None;
    for dry_run in [true, false] {
        let err = pack::apply(&state, &pro, &pack::PackVars::default(), dry_run)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("module leads"), "{err}");
        let err = pack::apply(&state, &unlisted, &pack::PackVars::default(), dry_run)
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

/// The mobile-shop pack with a picture on its first product and as the
/// site's logo: both fields hold the id of a stored file, not its address.
#[cfg(all(feature = "shop", feature = "leads"))]
fn shop_pack_with_a_photo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let shop = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/mobile-shop");
    // The goods are demo data: the template itself sells nothing.
    let mut base = pack::load(shop).unwrap();
    let demo = karb_server::pack_demo::Demo::of(&base).unwrap().unwrap();
    base.seed
        .extend(demo.seed.into_iter().filter(|r| r.type_ == "shop_product"));
    let mut v = serde_json::to_value(base).unwrap();
    let seed = v["seed"].as_array_mut().unwrap();
    // The pack's own product pictures stay behind: this pack carries one.
    for row in seed.iter_mut().filter(|r| r["type"] == "shop_product") {
        row["data"]["photos"] = serde_json::json!([]);
    }
    let product = seed
        .iter_mut()
        .find(|r| r["type"] == "shop_product")
        .unwrap();
    product["data"]["slug"] = "pictured".into();
    product["data"]["photos"] =
        serde_json::json!([{"image": "media/phone.png", "alt": "نمای جلوی گوشی"}]);
    v["site"]["logo_file"] = "media/phone.png".into();
    std::fs::write(dir.path().join("pack.json"), v.to_string()).unwrap();
    std::fs::create_dir(dir.path().join("media")).unwrap();
    // The pictures the pack's pages show.
    for file in std::fs::read_dir(std::path::Path::new(shop).join("media")).unwrap() {
        let file = file.unwrap();
        std::fs::copy(file.path(), dir.path().join("media").join(file.file_name())).unwrap();
    }
    let img = image::RgbImage::from_pixel(64, 64, image::Rgb([10, 120, 200]));
    img.save(dir.path().join("media/phone.png")).unwrap();
    dir
}

#[cfg(all(feature = "shop", feature = "leads"))]
async fn shop_site() -> (Router, AppState, tempfile::TempDir) {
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
    (app, state, dir)
}

/// A pack seeds a product's photo: the file is uploaded once, the product
/// holds its id, and the product page draws it.
#[cfg(all(feature = "shop", feature = "leads"))]
#[tokio::test]
async fn a_seeded_product_photo_is_stored_as_a_file_id_and_shown() {
    let (app, state, _d) = shop_site().await;
    let dir = shop_pack_with_a_photo();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let changes: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert_eq!(
        changes.iter().filter(|c| *c == "+ media phone.png").count(),
        1,
        "{changes:?}"
    );
    // This picture once, for the product and the logo, beside those of the pages.
    let stored = media_count(&state).await;
    let id: String =
        sqlx::query_scalar("SELECT id FROM storage_object WHERE filename = 'phone.png'")
            .fetch_one(&state.pool)
            .await
            .unwrap();

    let product = page_json(&state, "shop_shop_product", "pictured").await;
    let product: serde_json::Value = serde_json::from_str(&product).unwrap();
    assert_eq!(product["photos"][0]["image"], id.as_str());
    let (site, _) = state.settings.get("site").await.unwrap();
    assert_eq!(site["logo_file"], id.as_str());

    let (status, html) = get(&app, "/products/pictured").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains(&format!("/media/{id}?w=")), "{html}");
    // The address the page draws leads to the stored file.
    let (status, _) = get(&app, &format!("/media/{id}?w=640")).await;
    assert!(status.is_success() || status.is_redirection(), "{status}");

    // A second apply keeps everything and uploads nothing.
    let again: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert!(!again.iter().any(|c| c.starts_with('+')), "{again:?}");
    assert_eq!(media_count(&state).await, stored);
}

#[cfg(all(feature = "shop", feature = "leads"))]
#[tokio::test]
async fn a_seeded_product_photo_is_listed_by_the_dry_run() {
    let (_app, state, _d) = shop_site().await;
    let dir = shop_pack_with_a_photo();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    let changes: Vec<String> = pack::apply(&state, &p, &pack::PackVars::default(), true)
        .await
        .unwrap()
        .iter()
        .map(|c| c.to_string())
        .collect();
    assert_eq!(
        changes.iter().filter(|c| *c == "+ media phone.png").count(),
        1,
        "{changes:?}"
    );
    assert!(
        changes
            .iter()
            .any(|c| c == "+ seed shop_product galaxy-a55-128"),
        "{changes:?}"
    );
    assert_eq!(media_count(&state).await, 0);
}

// ---- seed rows: generic entity seeding (appointments is the first user)

#[cfg(feature = "appointments")]
mod seed {
    use super::*;
    use chrono::{DateTime, Utc};
    use karb_core::{auth::Actor, clock::FixedClock, ctx::Ctx};
    use serde_json::{Value, json};
    use std::sync::Arc;

    async fn clinic_site() -> (AppState, tempfile::TempDir) {
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        site_with(modules).await
    }

    fn fixture() -> pack::Pack {
        pack::from_path(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/clinic-pack"
        )))
        .unwrap()
    }

    fn with_seed(seed: Value) -> pack::Pack {
        let mut v = serde_json::to_value(fixture()).unwrap();
        v["seed"] = seed;
        serde_json::from_value(v).unwrap()
    }

    async fn count(state: &AppState, table: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(&state.pool)
            .await
            .unwrap()
    }

    fn lines(changes: &[pack::PackChange]) -> Vec<String> {
        changes.iter().map(|c| c.to_string()).collect()
    }

    #[tokio::test]
    async fn seed_rows_are_created_and_refs_resolved() {
        let (state, _d) = clinic_site().await;
        let changes = pack::apply(
            &state,
            &fixture(),
            &karb_server::pack::PackVars::default(),
            false,
        )
        .await
        .unwrap();
        let l = lines(&changes);
        for want in [
            "+ seed location clinic",
            "+ seed provider dr",
            "+ seed provider_service dr-visit",
            "+ seed availability_rule dr-sat-pm",
            "+ seed booking_settings site",
        ] {
            assert!(l.iter().any(|a| a == want), "{want} not in {l:?}");
        }
        assert_eq!(count(&state, "appointments_availability_rule").await, 2);
        // `@clinic` became the location's real id.
        let loc: String = sqlx::query_scalar("SELECT id FROM appointments_location")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        let at: String = sqlx::query_scalar(
            "SELECT json_extract(data, '$.location') FROM appointments_provider",
        )
        .fetch_one(&state.pool)
        .await
        .unwrap();
        assert_eq!(loc, at);
    }

    #[tokio::test]
    async fn seed_is_idempotent_on_second_apply() {
        let (state, _d) = clinic_site().await;
        pack::apply(
            &state,
            &fixture(),
            &karb_server::pack::PackVars::default(),
            false,
        )
        .await
        .unwrap();
        let again = lines(
            &pack::apply(
                &state,
                &fixture(),
                &karb_server::pack::PackVars::default(),
                false,
            )
            .await
            .unwrap(),
        );
        assert!(!again.iter().any(|a| a.starts_with('+')), "{again:?}");
        assert!(
            again
                .iter()
                .any(|a| a == "= seed availability_rule dr-sat-am")
        );
        assert!(
            again
                .iter()
                .any(|a| a == "= seed availability_rule dr-sat-pm")
        );
        for t in [
            "location",
            "provider",
            "service",
            "provider_service",
            "availability_rule",
        ] {
            let want = if t == "availability_rule" { 2 } else { 1 };
            assert_eq!(
                count(&state, &format!("appointments_{t}")).await,
                want,
                "{t}"
            );
        }
    }

    fn owner() -> Ctx {
        Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: karb_core::auth::ActorKind::Human,
        })
    }

    #[tokio::test]
    async fn owner_edits_and_deletes_survive_reapply() {
        let (state, _d) = clinic_site().await;
        pack::apply(
            &state,
            &fixture(),
            &karb_server::pack::PackVars::default(),
            false,
        )
        .await
        .unwrap();
        // The owner renames the doctor and drops the Saturday morning rule.
        let (id, data, version): (String, String, i64) =
            sqlx::query_as("SELECT id, data, version FROM appointments_provider")
                .fetch_one(&state.pool)
                .await
                .unwrap();
        let mut data: Value = serde_json::from_str(&data).unwrap();
        data["name"] = json!("دکتر تازه");
        state
            .commands
            .run(
                &owner(),
                "provider.update",
                json!({"id": id, "data": data, "version": version}),
            )
            .await
            .unwrap();
        let (am, am_version): (String, i64) = sqlx::query_as(
            "SELECT id, version FROM appointments_availability_rule WHERE json_extract(data, '$.start') = '09:00'",
        )
        .fetch_one(&state.pool)
        .await
        .unwrap();
        state
            .commands
            .run(
                &owner(),
                "availability_rule.delete",
                json!({"id": am, "version": am_version}),
            )
            .await
            .unwrap();

        for dry_run in [true, false] {
            let again = lines(
                &pack::apply(
                    &state,
                    &fixture(),
                    &karb_server::pack::PackVars::default(),
                    dry_run,
                )
                .await
                .unwrap(),
            );
            assert!(!again.iter().any(|a| a.starts_with('+')), "{again:?}");
        }
        assert_eq!(
            count(&state, "appointments_provider").await,
            1,
            "no duplicate"
        );
        let name: String =
            sqlx::query_scalar("SELECT json_extract(data, '$.name') FROM appointments_provider")
                .fetch_one(&state.pool)
                .await
                .unwrap();
        assert_eq!(name, "دکتر تازه", "the owner's edit is kept");
        assert_eq!(
            count(&state, "appointments_availability_rule").await,
            1,
            "the deleted rule is not recreated"
        );
        assert_eq!(count(&state, "appointments_provider_service").await, 1);
    }

    #[tokio::test]
    async fn sites_seeded_before_the_ledger_match_by_data() {
        let (state, _d) = clinic_site().await;
        pack::apply(
            &state,
            &fixture(),
            &karb_server::pack::PackVars::default(),
            false,
        )
        .await
        .unwrap();
        sqlx::query("DELETE FROM pack_seed")
            .execute(&state.pool)
            .await
            .unwrap();
        let again = lines(
            &pack::apply(
                &state,
                &fixture(),
                &karb_server::pack::PackVars::default(),
                false,
            )
            .await
            .unwrap(),
        );
        assert!(!again.iter().any(|a| a.starts_with('+')), "{again:?}");
        assert_eq!(count(&state, "appointments_provider").await, 1);
        // The ledger is filled in on the way.
        assert_eq!(count(&state, "pack_seed").await, 7);
    }

    #[tokio::test]
    async fn personal_data_types_cannot_be_seeded() {
        let (state, _d) = clinic_site().await;
        for t in ["booking", "lead"] {
            if state.modules.entity(t).is_none() {
                continue;
            }
            let bad = with_seed(json!([{"type": t, "key": "x", "data": {"name": "الف"}}]));
            for dry_run in [true, false] {
                let err = pack::apply(
                    &state,
                    &bad,
                    &karb_server::pack::PackVars::default(),
                    dry_run,
                )
                .await
                .unwrap_err()
                .to_string();
                assert_eq!(err, format!("pack may not seed personal data: {t}"));
            }
        }
        let (_, version) = state.settings.get("theme").await.unwrap();
        assert_eq!(version, 0, "nothing written");
    }

    #[tokio::test]
    async fn seed_dry_run_writes_nothing() {
        let (state, _d) = clinic_site().await;
        let l = lines(
            &pack::apply(
                &state,
                &fixture(),
                &karb_server::pack::PackVars::default(),
                true,
            )
            .await
            .unwrap(),
        );
        assert!(l.iter().any(|a| a == "+ seed location clinic"), "{l:?}");
        assert!(
            l.iter().any(|a| a == "+ seed availability_rule dr-sat-pm"),
            "{l:?}"
        );
        assert_eq!(count(&state, "appointments_location").await, 0);
        assert_eq!(count(&state, "appointments_availability_rule").await, 0);
        let (_, version) = state.settings.get("theme").await.unwrap();
        assert_eq!(version, 0);
    }

    #[tokio::test]
    async fn unknown_seed_ref_fails_before_any_write() {
        let (state, _d) = clinic_site().await;
        let bad = with_seed(json!([
            {"type": "location", "key": "clinic", "data": {"name": "الف"}},
            {"type": "provider", "key": "dr", "data": {"name": "ب", "location": "@nowhere"}}
        ]));
        for dry_run in [true, false] {
            let err = pack::apply(
                &state,
                &bad,
                &karb_server::pack::PackVars::default(),
                dry_run,
            )
            .await
            .unwrap_err()
            .to_string();
            assert!(err.contains("@nowhere"), "{err}");
        }
        assert_eq!(count(&state, "appointments_location").await, 0);
        let (_, version) = state.settings.get("theme").await.unwrap();
        assert_eq!(version, 0);
    }

    #[tokio::test]
    async fn seed_for_absent_module_fails_before_any_write() {
        let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
        let mut v = serde_json::to_value(fixture()).unwrap();
        v["pages"] = json!([]);
        v["chrome"] = Value::Null;
        let p: pack::Pack = serde_json::from_value(v).unwrap();
        for dry_run in [true, false] {
            let err = pack::apply(&state, &p, &karb_server::pack::PackVars::default(), dry_run)
                .await
                .unwrap_err()
                .to_string();
            assert!(err.contains("pack needs module"), "{err}");
        }
        let (_, version) = state.settings.get("theme").await.unwrap();
        assert_eq!(version, 0);
    }

    #[tokio::test]
    async fn clinic_fixture_pack_gives_bookable_slots() {
        let (state, _d) = clinic_site().await;
        pack::apply(
            &state,
            &fixture(),
            &karb_server::pack::PackVars::default(),
            false,
        )
        .await
        .unwrap();
        // Saturday 2026-12-12, 07:00 Tehran: the day before the target.
        let now: DateTime<Utc> = "2026-12-12T03:30:00Z".parse().unwrap();
        let visitor = Ctx {
            clock: Arc::new(FixedClock(now)),
            ..Ctx::system(Actor::visitor(vec!["appointment:visit".into()]))
        };
        let run = |input: Value| {
            let (state, visitor) = (state.clone(), visitor.clone());
            async move {
                state
                    .commands
                    .run(&visitor, "appointment.find_slots", input)
                    .await
                    .unwrap()
            }
        };
        let services = run(json!({})).await;
        let svc = services["services"][0]["id"].as_str().unwrap().to_owned();
        assert_eq!(services["services"][0]["name"], "ویزیت");
        let who = run(json!({"service": svc})).await;
        let dr = who["providers"][0]["id"].as_str().unwrap().to_owned();
        let day = run(json!({"service": svc, "provider": dr, "day": "2026-12-12"})).await;
        let slots = day["slots"].as_array().unwrap();
        // 09:00-13:00 and 16:00-20:00 on a 15-minute step, 30-minute visits.
        assert!(!slots.is_empty(), "{day}");
        assert!(
            slots.iter().any(|s| s["start"] == "2026-12-12T05:30:00Z"),
            "09:00"
        );
        assert!(
            slots.iter().any(|s| s["start"] == "2026-12-12T05:45:00Z"),
            "09:15"
        );
        assert!(
            slots.iter().any(|s| s["start"] == "2026-12-12T12:30:00Z"),
            "16:00"
        );
        // Friday is closed by default; Sunday has no rule here.
        let fri = run(json!({"service": svc, "provider": dr, "day": "2026-12-18"})).await;
        assert!(fri["slots"].as_array().unwrap().is_empty());
    }
}

/// The control room's module is the operator's only (#366): a site without
/// `[control_room]` boots with it off, and a pack never switches it; on the
/// control room a pack leaves it as its owner set it.
#[cfg(feature = "leads")]
#[tokio::test]
async fn fleet_is_on_only_on_the_control_room() {
    use karb_core::config::{ControlRoomConfig, FleetHost};

    // A customer site: off at boot, though nothing ever switched it.
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = karb_server::app::build_app(Config::minimal(dir.path()))
        .await
        .unwrap();
    assert!(!state.modules.is_enabled(pack::FLEET_MODULE));

    // A pack may not name it.
    let mut p = pack::by_name("professional").unwrap();
    p.modules = Some(vec!["leads".into(), "fleet".into()]);
    let err = pack::apply(&state, &p, &pack::PackVars::default(), true)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("fleet"), "{err}");

    // The control room: the professional pack switches CRM off, not fleet.
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        control_room: Some(ControlRoomConfig {
            signing_key_file: dir.path().join("unused.key"),
            poll_secs: 300,
            stale_after_secs: 900,
            hosts: vec![FleetHost {
                id: "h1".into(),
                base_url: "http://10.0.0.2:7700/".parse().unwrap(),
                transport: "http".into(),
            }],
        }),
        ..Config::minimal(dir.path())
    };
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, Capabilities::default())
        .await
        .unwrap();
    assert!(state.modules.is_enabled(pack::FLEET_MODULE));
    let changes = pack::apply(
        &state,
        &pack::by_name("professional").unwrap(),
        &pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    assert!(state.modules.is_enabled(pack::FLEET_MODULE));
    assert!(!state.modules.is_enabled("crm"));
    assert!(
        !changes.iter().any(|c| c.to_string().contains("fleet")),
        "{changes:?}"
    );
}

#[tokio::test]
async fn pack_applies_languages_before_other_text() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let dir = tempfile::tempdir().unwrap();
    let pack = serde_json::json!({
        "id": "ar", "version": 1,
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "languages": {"base": "ar", "enabled": ["en"]},
        "site": {"name": "علي", "tagline": "", "primary_color": "#16235A", "show_tagline": true},
        "pages": [], "posts": []
    });
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    let p = pack::load(dir.path().to_str().unwrap()).unwrap();
    pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap();
    let (site, _) = state.settings.get("site").await.unwrap();
    assert_eq!(site["name"], "علي");
    let (langs, _) = state.settings.get("languages").await.unwrap();
    assert_eq!(langs["base"], "ar");
}

fn language_pack(base: &str, slug: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let pack = serde_json::json!({
        "id": slug, "version": 1,
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "languages": {"base": base, "enabled": []},
        "pages": [{"slug": slug, "title": "t", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "b", "type": "text", "props": {"markdown": "x"}}]}]}}],
        "posts": []
    });
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    dir
}

async fn page_count(state: &karb_server::app::AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn pack_with_another_base_language_is_refused_once_the_site_has_content() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let fa = language_pack("fa", "one");
    let p = pack::load(fa.path().to_str().unwrap()).unwrap();
    pack::apply(&state, &p, &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert_eq!(page_count(&state).await, 1);

    let ar = language_pack("ar", "two");
    let p = pack::load(ar.path().to_str().unwrap()).unwrap();
    for dry_run in [true, false] {
        let err = pack::apply(&state, &p, &pack::PackVars::default(), dry_run)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("base language"), "{err}");
    }
    // Nothing was written: no page, and the base is still Persian.
    assert_eq!(page_count(&state).await, 1);
    let (langs, _) = state.settings.get("languages").await.unwrap();
    assert_eq!(langs["base"], "fa");
}

#[tokio::test]
async fn pack_with_the_same_base_language_applies_again() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    for slug in ["one", "two"] {
        let d = language_pack("fa", slug);
        let p = pack::load(d.path().to_str().unwrap()).unwrap();
        pack::apply(&state, &p, &pack::PackVars::default(), false)
            .await
            .unwrap();
    }
    assert_eq!(page_count(&state).await, 2);
}

/// A pack's folded phone menu is for a new site. A site at work keeps its
/// header, also when nobody ever saved the phone settings.
#[tokio::test]
async fn a_packs_phone_menu_is_for_a_new_site_only() {
    let d = language_pack("fa", "one");
    let plain = pack::load(d.path().to_str().unwrap()).unwrap();
    let mut folded = plain.clone();
    folded.phone = Some(karb_server::phone_ui::PhoneSettings {
        fold_menu: true,
        ..Default::default()
    });
    let vars = pack::PackVars::default();

    let (new, _d) = site_with(vec![Box::new(SiteModule)]).await;
    pack::apply(&new, &folded, &vars, false).await.unwrap();
    let (value, version) = new.settings.get("phone").await.unwrap();
    assert_eq!((&value["fold_menu"], version), (&true.into(), 1));

    let (at_work, _d) = site_with(vec![Box::new(SiteModule)]).await;
    pack::apply(&at_work, &plain, &vars, false).await.unwrap();
    let changes = pack::apply(&at_work, &folded, &vars, false).await.unwrap();
    let (_, version) = at_work.settings.get("phone").await.unwrap();
    assert_eq!(version, 0);
    assert!(changes.contains(&pack::PackChange::SiteAtWork {
        kind: "phone".into(),
        slug: "phone".into()
    }));
}

/// An invented pack whose `pack.json` names the header's settings group.
fn header_pack(header: serde_json::Value) -> pack::Pack {
    let d = language_pack("fa", "one");
    let file = d.path().join("pack.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["header"] = header;
    std::fs::write(&file, v.to_string()).unwrap();
    pack::load(d.path().to_str().unwrap()).unwrap()
}

/// `header` in a pack lands on a new site. A site at work keeps its look,
/// also when nobody ever saved the group, and the plan says why.
#[tokio::test]
async fn a_packs_header_settings_are_for_a_new_site_only() {
    let vars = pack::PackVars::default();
    let stays = header_pack(serde_json::json!({"stay": true}));

    let (new, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let first = pack::apply(&new, &stays, &vars, false).await.unwrap();
    assert!(first.contains(&header_change(true)), "{first:?}");
    let (value, version) = new.settings.get("header").await.unwrap();
    assert_eq!((value, version), (serde_json::json!({"stay": true}), 1));
    let again = pack::apply(&new, &stays, &vars, false).await.unwrap();
    assert!(again.contains(&header_change(false)), "{again:?}");

    let d = language_pack("fa", "one");
    let plain = pack::load(d.path().to_str().unwrap()).unwrap();
    let (at_work, _d) = site_with(vec![Box::new(SiteModule)]).await;
    pack::apply(&at_work, &plain, &vars, false).await.unwrap();
    for dry_run in [true, false] {
        let changes = pack::apply(&at_work, &stays, &vars, dry_run).await.unwrap();
        let lines: Vec<String> = changes.iter().map(ToString::to_string).collect();
        let line = "= header header (not applied, the site is already running)";
        assert!(lines.contains(&line.to_owned()), "{lines:?}");
        assert_eq!(at_work.settings.get("header").await.unwrap().1, 0);
    }
}

fn header_change(added: bool) -> pack::PackChange {
    let (kind, slug) = ("header".to_owned(), "header".to_owned());
    match added {
        true => pack::PackChange::Added { kind, slug },
        false => pack::PackChange::Kept { kind, slug },
    }
}

/// The owner's saved choice wins, also when it is "off", which is stored as
/// an empty group.
#[tokio::test]
async fn a_pack_never_overwrites_the_owners_header_settings() {
    let (site, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let mut owner = karb_core::auth::Actor::system();
    owner.perms = vec!["settings:write".into()];
    let ctx = karb_core::ctx::Ctx::system(owner);
    let off = serde_json::json!({"group": "header", "value": {"stay": false}, "version": 0});
    site.commands
        .run(&ctx, "settings.update", off)
        .await
        .unwrap();
    let before = site.settings.get("header").await.unwrap();
    assert_eq!(before.1, 1);
    let stays = header_pack(serde_json::json!({"stay": true}));
    for dry_run in [true, false] {
        let changes = pack::apply(&site, &stays, &pack::PackVars::default(), dry_run)
            .await
            .unwrap();
        assert!(changes.contains(&header_change(false)), "{changes:?}");
        assert_eq!(site.settings.get("header").await.unwrap(), before);
    }
}

#[tokio::test]
async fn a_dry_run_names_the_header_settings_and_writes_nothing() {
    let (site, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let stays = header_pack(serde_json::json!({"stay": true}));
    let changes = pack::apply(&site, &stays, &pack::PackVars::default(), true)
        .await
        .unwrap();
    assert!(changes.contains(&header_change(true)), "{changes:?}");
    assert_eq!(site.settings.get("header").await.unwrap().1, 0);
}

/// A pack from before the field loads, says nothing of the header, leaves
/// the group unset, and is written back without the key. A wrong key inside
/// the group is refused when the pack is read.
#[tokio::test]
async fn a_pack_without_header_settings_works_as_before() {
    let d = language_pack("fa", "one");
    let old = pack::load(d.path().to_str().unwrap()).unwrap();
    assert!(old.header.is_none());
    assert!(serde_json::to_value(&old).unwrap().get("header").is_none());
    let (site, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let changes = pack::apply(&site, &old, &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert!(!changes.contains(&header_change(true)) && !changes.contains(&header_change(false)));
    assert_eq!(site.settings.get("header").await.unwrap().1, 0);

    let file = d.path().join("pack.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["header"] = serde_json::json!({"stays": true});
    std::fs::write(&file, v.to_string()).unwrap();
    let err = format!("{:#}", pack::load(d.path().to_str().unwrap()).unwrap_err());
    assert!(err.contains("stays"), "{err}");
}

/// The first-contact texts (one per trade) are data: each loads, and none
/// names a price or promises anything about AI.
#[tokio::test]
async fn the_first_contact_texts_apply_and_name_no_price() {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (state, _d) = site_with(modules).await;
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../sites/first-contact");
    let texts = pack::load(dir).unwrap();
    assert!(texts.seed.len() >= 9);
    for row in &texts.seed {
        let body = row.data["body"].as_str().unwrap();
        assert!(
            body.contains("{business}") && body.contains("{finding}"),
            "{}",
            row.key
        );
        for word in ["تومان", "ریال", "قیمت", "هوش مصنوعی"] {
            assert!(!body.contains(word), "{}: {word}", row.key);
        }
    }
    pack::apply(&state, &texts, &pack::PackVars::default(), false)
        .await
        .unwrap();
}

/// A shop pack opens no ordering by itself; its sample does, on a new site
/// only. Applying either again, or for the first time on a shop already at
/// work, switches neither ordering nor a way to pay on.
#[cfg(feature = "shop")]
#[tokio::test]
async fn a_pack_never_switches_ordering_on_for_a_shop_at_work() {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/mobile-shop");
    let client = pack::load(dir.to_str().unwrap()).unwrap();
    let demo = karb_server::pack_demo::Demo::from_dir(&dir)
        .unwrap()
        .unwrap();
    let pack = karb_server::pack_demo::effective(&client, &demo).unwrap();
    let count = async |state: &AppState, table: &str| -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(&state.pool)
            .await
            .unwrap()
    };
    let apply = async |state: &AppState| {
        pack::apply(state, &pack, &pack::PackVars::default(), false)
            .await
            .unwrap()
    };

    // A new shop from the template alone takes no orders yet.
    let (state, _d) = site_with(modules).await;
    pack::apply(&state, &client, &pack::PackVars::default(), false)
        .await
        .unwrap();
    assert_eq!(count(&state, "shop_shop_settings").await, 0);
    assert_eq!(count(&state, "shop_shop_delivery_method").await, 0);

    // A new sample site: delivery and payment on delivery, no card.
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (state, _d) = site_with(modules).await;
    apply(&state).await;
    assert_eq!(count(&state, "shop_shop_delivery_method").await, 3);
    let settings: String = sqlx::query_scalar("SELECT data FROM shop_shop_settings")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
    assert_eq!(settings["card"], false);
    assert_eq!(settings["on_delivery"], true);

    // The owner's real number is kept by a second apply.
    sqlx::query(
        "UPDATE shop_shop_settings
         SET data = json_set(data, '$.card', json('true'), '$.card_number', '6037 9975 9999 9993')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    apply(&state).await;
    let number: String =
        sqlx::query_scalar("SELECT json_extract(data, '$.card_number') FROM shop_shop_settings")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(number, "6037 9975 9999 9993");

    // A shop with ordering off (no payment row, no delivery method) stays
    // off when the pack is applied again.
    for table in ["shop_shop_settings", "shop_shop_delivery_method"] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {table}")))
            .execute(&state.pool)
            .await
            .unwrap();
    }
    sqlx::query("DELETE FROM pack_seed WHERE key LIKE 'delivery-%' OR key = 'shop-settings'")
        .execute(&state.pool)
        .await
        .unwrap();
    apply(&state).await;
    assert_eq!(count(&state, "shop_shop_settings").await, 0);
    assert_eq!(count(&state, "shop_shop_delivery_method").await, 0);

    // And so does a shop already at work that takes the pack for the first
    // time.
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (state, _d) = site_with(modules).await;
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec!["shop_category:write".into()];
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: std::sync::Arc::new(karb_core::clock::SystemClock),
        ids: std::sync::Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    state
        .commands
        .run(
            &ctx,
            "shop_category.create",
            serde_json::json!({"data": {"name": "دستی", "slug": "by-hand", "position": 1,
                "attributes": [], "published": true}}),
        )
        .await
        .unwrap();
    apply(&state).await;
    assert_eq!(count(&state, "shop_shop_settings").await, 0);
    assert_eq!(count(&state, "shop_shop_delivery_method").await, 0);
}
