//! Pack imports and demo data (`karb pack apply --demo`): the showcase pack
//! turns every business module on with data in each; sample CRM rows live in
//! `demo.json`, reach a site only on request, are made up on their face, and
//! never alert the site's owner.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use assert_cmd::Command;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use karb_core::{
    auth::Actor, config::Config, ctx::Ctx, module::Capabilities, module::Module, site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackChange, PackVars},
    pack_demo::{
        self, DEMO_NAME_WORD, DEMO_PHONE_KEYS, DEMO_REFUSED_KEYS, DEMO_TYPES, Demo, demo_phone_ok,
    },
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

/// The showcase pack lists modules that only the default build has.
const SHOWCASE_BUILD: bool = cfg!(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
));

/// The demo type that holds a sample person.
const PERSON_TYPES: [&str; 1] = ["crm_contact"];
/// The types that hold a visitor: never sample data, creating one notifies
/// the owner.
const VISITOR_TYPES: [&str; 2] = ["lead", "shop_request"];

async fn demo_site() -> (axum::Router, AppState, tempfile::TempDir) {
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

fn packs_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

/// Every pack folder this build can apply, by name.
fn pack_dirs() -> Vec<(String, PathBuf)> {
    let mut dirs: Vec<(String, PathBuf)> = std::fs::read_dir(packs_root())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), p))
        .filter(|(name, _)| SHOWCASE_BUILD || name != "showcase")
        .collect();
    dirs.sort();
    assert!(dirs.len() >= 9, "{} packs found", dirs.len());
    dirs
}

fn vars() -> PackVars {
    PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    }
}

fn added(changes: &[PackChange]) -> Vec<String> {
    changes
        .iter()
        .filter(|c| matches!(c, PackChange::Added { .. }))
        .map(ToString::to_string)
        .collect()
}

/// Rows of an entity type; 0 when this build has no such type.
async fn rows(state: &AppState, entity_type: &str) -> i64 {
    let Some(def) = state.modules.entity(entity_type) else {
        return 0;
    };
    // The table name comes from the module registry.
    let sql = format!("SELECT COUNT(*) FROM {}", def.table);
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

/// Rows of every demo type (the CRM's) and of the visitor types.
async fn people(state: &AppState) -> i64 {
    let mut n = 0;
    for t in DEMO_TYPES.into_iter().chain(VISITOR_TYPES) {
        n += rows(state, t).await;
    }
    n
}

async fn outbox_rows(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM outbox")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

/// The pack folders that ship a `demo.json`, by name, whatever the build.
fn demo_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(packs_root())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("demo.json").is_file())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Option<String>, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        location,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

/// A directory pack made of `pack` and, when given, a `demo.json`.
fn pack_dir(pack: &Value, demo: Option<&Value>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    if let Some(demo) = demo {
        std::fs::write(dir.path().join("demo.json"), demo.to_string()).unwrap();
    }
    dir
}

/// A small pack with the leads module and a contact page.
fn small_pack() -> Value {
    json!({
        "id": "small", "version": 1, "modules": ["leads"],
        "theme": {"preset": "custom", "primary": "#0F766E", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1},
        "pages": [{"slug": "contact", "title": "تماس", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "t", "type": "text", "props": {"markdown": "سلام"}}]}]}}],
        "posts": []
    })
}

/// [`small_pack`] with the CRM on, so a demo row can land.
fn crm_pack() -> Value {
    let mut pack = small_pack();
    pack["modules"] = json!(["leads", "crm"]);
    pack
}

fn sample_lead(key: &str, phone: &str) -> Value {
    json!({"type": "lead", "key": key,
        "data": {"name": "مریم نمونه", "phone": phone, "page": "contact"}})
}

fn sample_contact(key: &str, phone: &str) -> Value {
    json!({"type": "crm_contact", "key": key,
        "data": {"name": "مریم نمونه", "phone": phone, "role": "مدیر"}})
}

fn sample_business(key: &str) -> Value {
    json!({"type": "crm_business", "key": key,
        "data": {"name": "دفتر نمونه", "notes": "کسب‌وکار ساختگی برای نمایش."}})
}

/// The showcase pack on a fresh site: every module it lists is on, every
/// module's public page answers, and a second apply adds nothing.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn the_showcase_pack_fills_every_module_and_its_pages_answer() {
    let p = pack::from_path(&packs_root().join("showcase")).unwrap();
    let (app, state, _d) = demo_site().await;
    let preview = pack::apply(&state, &p, &vars(), true).await.unwrap();
    let first = pack::apply(&state, &p, &vars(), false).await.unwrap();
    assert_eq!(preview, first, "the dry run reports what the apply does");
    assert!(
        added(&first).contains(&"+ import licence-catalogue".to_owned()),
        "{first:?}"
    );

    // Every default business module, and each is on.
    let listed: BTreeSet<&str> = p
        .modules
        .as_ref()
        .unwrap()
        .iter()
        .map(String::as_str)
        .collect();
    let all: BTreeSet<String> = state
        .modules
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .filter(|id| id != "site" && id != "fleet" && id != "cad")
        .collect();
    assert_eq!(
        listed,
        all.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        "every business module of the default build"
    );
    for m in &listed {
        assert!(state.modules.is_enabled(m), "{m} is off");
    }

    // Data in each module.
    for (ty, at_least) in [
        ("shop_category", 3),
        ("shop_product", 8),
        ("service", 2),
        ("faq_item", 6),
        ("kb_source", 4),
        ("seo_meta", 3),
        ("seo_site", 1),
        ("redirects_rule", 2),
        ("alias", 2),
    ] {
        assert!(rows(&state, ty).await >= at_least, "{ty} rows");
    }
    let count = |sql: &'static str| {
        let pool = state.pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    assert_eq!(count("SELECT COUNT(*) FROM licenses_license").await, 10);
    // Derived with the import: three families and a base kit.
    assert_eq!(
        count("SELECT COUNT(*) FROM licenses_family WHERE size > 1").await,
        3
    );
    assert_eq!(
        count("SELECT COUNT(*) FROM licenses_check WHERE is_base_kit = 1").await,
        4
    );
    assert_eq!(people(&state).await, 0, "no sample person without --demo");

    // Each module's public page.
    for uri in [
        "/",
        "/products",
        "/products/bowl-turquoise",
        "/nobat",
        "/blog",
        "/blog/site-tour",
        "/licenses",
        "/licenses/nemooneh-01",
        "/assessment?l=nemooneh-01",
        "/roadmap?l=nemooneh-01&who=person",
        "/contact",
        // Aliases: an old address serving a page, and one serving a post.
        "/%D8%AF%D8%B1%D8%A8%D8%A7%D8%B1%D9%87-%D9%85%D8%A7",
        "/articles/site-tour",
    ] {
        let (status, _, body) = get(&app, uri).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{uri}: {}",
            &body[..body.len().min(300)]
        );
    }
    let (_, _, roadmap) = get(&app, "/roadmap?l=nemooneh-01&who=person").await;
    assert!(
        roadmap.contains("استعلام هویت متقاضی"),
        "the journey's items"
    );
    let (_, _, list) = get(&app, "/licenses").await;
    assert!(list.contains("مجوز نمونهٔ رستوران"));
    // Redirects: an exact rule and a prefix rule.
    for (from, to) in [("/shop", "/products"), ("/news/old-item", "/blog")] {
        let (status, location, _) = get(&app, from).await;
        assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{from}");
        assert_eq!(location.as_deref(), Some(to), "{from}");
    }
    // SEO: the owner's title for the shop.
    let (_, _, shop) = get(&app, "/products").await;
    assert!(shop.contains("<title>فروشگاه نمونه"), "the seo title");

    let second = pack::apply(&state, &p, &vars(), false).await.unwrap();
    assert_eq!(added(&second), Vec::<String>::new());
    assert!(second.contains(&PackChange::Kept {
        kind: "import".into(),
        slug: "licence-catalogue".into()
    }));
}

/// An import runs once: what the owner did to the catalogue afterwards is
/// not overwritten by applying the pack again.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn an_import_is_not_run_again() {
    let p = pack::from_path(&packs_root().join("showcase")).unwrap();
    let (_app, state, _d) = demo_site().await;
    pack::apply(&state, &p, &vars(), false).await.unwrap();
    sqlx::query("DELETE FROM licenses_license WHERE id = 'nemooneh-02'")
        .execute(&state.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE licenses_license SET title = 'عنوان صاحب سایت' WHERE id = 'nemooneh-01'")
        .execute(&state.pool)
        .await
        .unwrap();
    pack::apply(&state, &p, &vars(), false).await.unwrap();
    let titles: Vec<String> = sqlx::query_scalar("SELECT title FROM licenses_license ORDER BY id")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(titles.len(), 9);
    assert_eq!(titles[0], "عنوان صاحب سایت");
}

/// Without `--demo` no pack leaves a sample row on the site.
#[tokio::test]
async fn no_pack_seeds_a_person_without_the_demo_flag() {
    for (name, dir) in pack_dirs() {
        let p = pack::from_path(&dir).unwrap();
        let (_app, state, _d) = demo_site().await;
        let changes = pack_demo::apply(&state, &p, &vars(), None, false)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:#}"));
        assert!(
            !changes.iter().any(|c| c.to_string().contains(" demo ")),
            "{name}: {changes:?}"
        );
        assert_eq!(people(&state).await, 0, "{name}");
    }
}

/// With `--demo` the showcase pack's CRM rows land, the dry run says so
/// first, and a second apply adds nothing. No enquiry and no purchase
/// request is made.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn demo_rows_land_once() {
    let p = pack::from_path(&packs_root().join("showcase")).unwrap();
    let demo = Demo::of(&p).unwrap().expect("a demo.json");
    let (_app, state, _d) = demo_site().await;
    let preview = pack_demo::apply(&state, &p, &vars(), Some(&demo), true)
        .await
        .unwrap_or_else(|e| panic!("dry run: {e:#}"));
    assert_eq!(people(&state).await, 0, "a dry run writes nothing");
    let first = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap_or_else(|e| panic!("{e:#}"));
    assert_eq!(preview, first, "the dry run reports the apply");

    let mut want: BTreeMap<&str, i64> = BTreeMap::new();
    for row in &demo.seed {
        *want.entry(row.type_.as_str()).or_default() += 1;
        let line = format!("+ demo {} {}", row.type_, row.key);
        assert!(added(&first).contains(&line), "no {line:?}");
    }
    for (ty, n) in [
        ("crm_business", 3),
        ("crm_contact", 3),
        ("crm_opportunity", 3),
        ("crm_activity", 4),
        ("crm_growth_asset", 2),
        ("crm_outreach_draft", 2),
    ] {
        assert_eq!(want[ty], n, "{ty} in the file");
        assert_eq!(rows(&state, ty).await, n, "{ty} rows");
    }
    assert_eq!(want.len(), 6, "{want:?}");
    for ty in VISITOR_TYPES {
        assert_eq!(rows(&state, ty).await, 0, "{ty} rows");
    }

    let before = people(&state).await;
    let second = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap_or_else(|e| panic!("second apply: {e:#}"));
    assert_eq!(added(&second), Vec::<String>::new());
    assert_eq!(people(&state).await, before);
}

/// A demo site never alerts an owner: with the owner's Bale chat and SMS
/// number set, applying the showcase pack with its demo rows queues no
/// message, also after the due jobs have run. An enquiry on the same site
/// does queue one, so the empty outbox is not for want of a channel.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn demo_rows_queue_no_notice_to_the_owner() {
    let p = pack::from_path(&packs_root().join("showcase")).unwrap();
    let demo = Demo::of(&p).unwrap().expect("a demo.json");
    let (_app, state, _d) = demo_site().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777","sms_phone":"09700000900"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();

    let changes = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap_or_else(|e| panic!("{e:#}"));
    assert!(
        added(&changes).contains(&"+ demo crm_opportunity demo-opp-3".to_owned()),
        "{changes:?}"
    );
    assert_eq!(outbox_rows(&state).await, 0, "after the apply");
    // What the new rows set off (a won opportunity's referral wait) sends
    // nothing either.
    for _ in 0..3 {
        state.jobs.run_due().await.unwrap();
    }
    assert_eq!(outbox_rows(&state).await, 0, "after the due jobs");

    // The control: a real enquiry reaches both channels.
    let mut actor = Actor::system();
    actor.perms = vec!["lead:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    state
        .commands
        .run(
            &ctx,
            "lead.create",
            json!({"data": {"name": "مریم نمونه", "phone": "09700000901",
                "consent": true, "page": "contact"}}),
        )
        .await
        .unwrap();
    let channels: BTreeSet<String> = sqlx::query_scalar("SELECT channel FROM outbox")
        .fetch_all(&state.pool)
        .await
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(
        channels,
        BTreeSet::from(["bale".to_owned(), "sms".to_owned()])
    );
}

/// A demo row the owner deleted is not brought back.
#[tokio::test]
async fn a_deleted_demo_row_stays_deleted() {
    let demo = json!({"seed": [sample_business("demo-biz-1"), sample_business("demo-biz-2")]});
    let dir = pack_dir(&crm_pack(), Some(&demo));
    let p = pack::from_path(dir.path()).unwrap();
    let demo = Demo::of(&p).unwrap().unwrap();
    let (_app, state, _d) = demo_site().await;
    pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap();
    let table = state.modules.entity("crm_business").unwrap().table.clone();
    assert_eq!(rows(&state, "crm_business").await, 2);
    let sql = format!(
        "DELETE FROM {table} WHERE id = (SELECT entity_id FROM pack_seed WHERE key = 'demo-biz-1')"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&state.pool)
        .await
        .unwrap();
    let again = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap();
    assert_eq!(added(&again), Vec::<String>::new());
    assert_eq!(rows(&state, "crm_business").await, 1);
}

/// Every value under one of `keys` anywhere in `v`, whatever it holds.
fn values_of<'a>(v: &'a Value, keys: &[&str], out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                match keys.contains(&k.as_str()) {
                    true => out.push(x),
                    false => values_of(x, keys, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| values_of(x, keys, out)),
        _ => {}
    }
}

/// The made-up rules over every `packs/*/demo.json`, read as plain JSON:
/// every row is of a demo type (a CRM type), every name holds «نمونه», every
/// phone and mobile is a demo number used once, no row has an email, a Bale
/// id or a website, and every sample person has a name and a phone. Only the
/// showcase pack ships a demo file.
#[test]
fn every_demo_row_is_made_up_on_its_face() {
    assert_eq!(demo_files(), ["showcase"]);
    for name in demo_files() {
        let dir = packs_root().join(&name);
        let text = std::fs::read_to_string(dir.join("demo.json")).unwrap();
        let demo: Value = serde_json::from_str(&text).unwrap();
        let seed = demo["seed"].as_array().unwrap();
        assert!(!seed.is_empty(), "{name}");
        let mut phones = BTreeSet::new();
        for row in seed {
            let id = row["key"].as_str().unwrap();
            let type_ = row["type"].as_str().unwrap();
            assert!(
                DEMO_TYPES.contains(&type_),
                "{name}/{id}: {type_} is not a demo type"
            );
            let (mut names, mut numbers, mut refused) = (vec![], vec![], vec![]);
            values_of(&row["data"], &["name"], &mut names);
            values_of(&row["data"], &DEMO_PHONE_KEYS, &mut numbers);
            values_of(&row["data"], &DEMO_REFUSED_KEYS, &mut refused);
            assert!(
                refused.is_empty(),
                "{name}/{id}: a way to reach someone (an email, a Bale id or a website)"
            );
            for n in &names {
                assert!(
                    n.as_str().is_some_and(|s| s.contains(DEMO_NAME_WORD)),
                    "{name}/{id}: a name without «نمونه»"
                );
            }
            for n in &numbers {
                let text = n.as_str().unwrap_or_default();
                assert!(demo_phone_ok(text), "{name}/{id}: not a demo number");
                assert!(
                    phones.insert(text.to_owned()),
                    "{name}/{id}: a number used twice"
                );
            }
            if PERSON_TYPES.contains(&type_) {
                assert_eq!((names.len(), numbers.len()), (1, 1), "{name}/{id}");
            }
            assert!(id.starts_with("demo-"), "{name}/{id}: a demo key says so");
        }
        // The loader agrees.
        Demo::from_dir(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    }
}

/// A `demo.json` with an unknown key, a real-looking phone or mobile, a name
/// that does not say it is a sample, an email or a row of another type (an
/// enquiry, a purchase request, a booking) is refused when it is read.
#[test]
fn a_bad_demo_file_is_refused() {
    let unknown = json!({"seed": [], "people": []});
    let real_phone = json!({"seed": [sample_contact("demo-a", "09121234567")]});
    let mut plain_name = json!({"seed": [sample_contact("demo-a", "09700000001")]});
    plain_name["seed"][0]["data"]["name"] = json!("مریم");
    let extra_row_key =
        json!({"seed": [{"type": "crm_contact", "key": "demo-a", "data": {}, "note": "x"}]});
    let with = |field: &str, value: Value| {
        let mut demo = json!({"seed": [sample_contact("demo-a", "09700000001")]});
        demo["seed"][0]["data"][field] = value;
        demo
    };
    let booking = json!({"seed": [{"type": "booking", "key": "demo-a",
        "data": {"name": "مریم نمونه", "phone": "09700000001"}}]});
    let lead = json!({"seed": [sample_lead("demo-a", "09700000001")]});
    let request = json!({"seed": [{"type": "shop_request", "key": "demo-a",
        "data": {"name": "مریم نمونه", "phone": "09700000001"}}]});
    for (demo, want) in [
        (unknown, "unknown field"),
        (real_phone, "`phone`"),
        (plain_name, "name"),
        (extra_row_key, "unknown field"),
        (booking, "type `booking` is not a demo type"),
        (lead, "type `lead` is not a demo type"),
        (request, "type `shop_request` is not a demo type"),
        (with("mobile", json!("09121234567")), "`mobile`"),
        (with("mobile", json!(9121234567u64)), "`mobile`"),
        (with("phone", json!(9121234567u64)), "`phone`"),
        (with("email", json!("someone@example.org")), "`email`"),
        (with("bale_id", json!("someone")), "`bale_id`"),
        (
            with("links", json!([{"website": "example.org"}])),
            "`website`",
        ),
    ] {
        let dir = pack_dir(&small_pack(), Some(&demo));
        let err = format!("{:#}", Demo::from_dir(dir.path()).unwrap_err());
        assert!(err.contains(want), "{want}: {err}");
        for part in ["912", "example", "someone"] {
            assert!(!err.contains(part), "the value is not echoed: {err}");
        }
    }
    // No file is no demo, not an error.
    let dir = pack_dir(&small_pack(), None);
    assert!(Demo::from_dir(dir.path()).unwrap().is_none());
}

/// `pack.json` still may not seed a personal type, and a demo row that
/// cannot land stops the apply before anything is written.
#[tokio::test]
async fn personal_rows_are_refused_outside_demo_and_checked_before_any_write() {
    let (_app, state, _d) = demo_site().await;

    let mut personal = small_pack();
    personal["seed"] = json!([sample_lead("a", "09700000001")]);
    let dir = pack_dir(&personal, None);
    let p = pack::from_path(dir.path()).unwrap();
    let err = pack::apply(&state, &p, &vars(), false)
        .await
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("pack may not seed personal data: lead"),
        "{err}"
    );

    for (rows, want) in [
        // A type of a module the pack leaves off.
        (
            json!([{"type": "crm_business", "key": "demo-b", "data": {"name": "دفتر نمونه"}}]),
            "pack needs module crm",
        ),
        (
            json!([sample_business("demo-a"), sample_business("demo-a")]),
            "used twice",
        ),
        (
            json!([{"type": "crm_contact", "key": "demo-a", "data": {"name": "مریم نمونه",
                "phone": "09700000001", "business": "@nowhere"}}]),
            "names no earlier seed row",
        ),
    ] {
        let mut pack = small_pack();
        if want != "pack needs module crm" {
            pack = crm_pack();
        }
        let dir = pack_dir(&pack, Some(&json!({ "seed": rows })));
        let p = pack::from_path(dir.path()).unwrap();
        let demo = Demo::of(&p).unwrap().unwrap();
        let err = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{want}: {err}");
    }
    // A type outside the demo list is refused when the rows are checked,
    // even when the file was not read from a folder.
    let dir = pack_dir(&small_pack(), None);
    let p = pack::from_path(dir.path()).unwrap();
    let demo: Demo = serde_json::from_value(json!({"seed": [
        {"type": "booking", "key": "demo-b", "data": {"name": "مریم نمونه"}}]}))
    .unwrap();
    let err = pack_demo::apply(&state, &p, &vars(), Some(&demo), false)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("type `booking` is not a demo type"), "{err}");

    let pages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(pages, 0, "a refused apply wrote a page");
    assert_eq!(people(&state).await, 0);
}

/// An enquiry or a purchase request in a demo file is refused before any
/// write: the file is not read from a folder, and rows handed to the apply
/// directly stop it with nothing written and nothing queued for the owner.
#[tokio::test]
async fn a_visitor_row_in_demo_is_refused_before_any_write() {
    let (_app, state, _d) = demo_site().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777","sms_phone":"09700000900"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let request = json!({"type": "shop_request", "key": "demo-r",
        "data": {"name": "لیلا نمونه", "phone": "09700000002", "page": "contact"}});
    for (row, type_) in [
        (sample_lead("demo-a", "09700000001"), "lead"),
        (request, "shop_request"),
    ] {
        let want = format!("type `{type_}` is not a demo type");
        // A CRM row first: it must not land either.
        let rows = json!({"seed": [sample_business("demo-b"), row]});
        let dir = pack_dir(&crm_pack(), Some(&rows));
        let err = format!("{:#}", Demo::from_dir(dir.path()).unwrap_err());
        assert!(err.contains(&want), "{err}");

        let p = pack::from_path(dir.path()).unwrap();
        assert!(Demo::of(&p).is_err(), "{type_}");
        let demo: Demo = serde_json::from_value(rows).unwrap();
        for dry_run in [true, false] {
            let err = pack_demo::apply(&state, &p, &vars(), Some(&demo), dry_run)
                .await
                .unwrap_err()
                .to_string();
            assert!(err.contains(&want), "{err}");
        }
    }
    let pages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(pages, 0, "a refused apply wrote a page");
    assert_eq!(people(&state).await, 0);
    assert_eq!(outbox_rows(&state).await, 0);
}

/// A pack may not import into a module that holds personal data. The check
/// comes before the command is looked up, so it does not depend on the
/// module having an import command.
#[tokio::test]
async fn an_import_into_a_personal_data_module_is_refused() {
    let (_app, state, _d) = demo_site().await;
    for (module, modules) in [
        ("leads", json!(["leads"])),
        ("shop", json!(["leads", "shop"])),
        // Refused whether or not the pack turns the module on.
        ("appointments", json!(["leads"])),
    ] {
        let mut pack = small_pack();
        pack["modules"] = modules;
        pack["imports"] = json!([{"key": "a", "command": format!("{module}.import"),
            "input": {"rows": [{"name": "مریم نمونه", "phone": "09700000001"}]}}]);
        let dir = pack_dir(&pack, None);
        let p = pack::from_path(dir.path()).unwrap();
        let err = pack::apply(&state, &p, &vars(), false)
            .await
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            format!("pack may not import personal data: {module}"),
            "{module}"
        );
    }
    let pages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(pages, 0, "a refused apply wrote a page");
    assert_eq!(rows(&state, "lead").await, 0);
}

/// Only a `<module>.import` command of a module the pack has on may be
/// listed under `imports`, and a refused import writes nothing.
#[cfg(feature = "licenses")]
#[tokio::test]
async fn only_an_import_command_runs_from_a_pack() {
    let (_app, state, _d) = demo_site().await;
    let on = json!(["leads", "licenses"]);
    for (import, modules, want) in [
        (
            json!({"key": "a", "command": "licenses.derive", "input": {}}),
            on.clone(),
            "not an import command",
        ),
        (
            json!({"key": "a", "command": "nope.import", "input": {}}),
            on.clone(),
            "no command nope.import",
        ),
        (
            json!({"key": "a", "command": "licenses.import", "input": []}),
            on.clone(),
            "input must be an object",
        ),
        // A module the pack leaves off.
        (
            json!({"key": "a", "command": "licenses.import", "input": {"licenses": []}}),
            json!(["leads"]),
            "pack needs module licenses",
        ),
    ] {
        let mut pack = small_pack();
        pack["modules"] = modules;
        pack["imports"] = json!([import]);
        let dir = pack_dir(&pack, None);
        let p = pack::from_path(dir.path()).unwrap();
        let err = pack::apply(&state, &p, &vars(), false)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{want}: {err}");
    }
    let pages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_page")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(pages, 0);
}

fn write_config(dir: &Path) -> PathBuf {
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.join("data")
        ),
    )
    .unwrap();
    path
}

/// The command line: `--demo` is off by default, and a dry run prints the
/// demo rows as `+ demo <type> <key>`.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[test]
fn the_demo_flag_is_off_by_default() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let run = |demo: bool| {
        let mut cmd = Command::cargo_bin("karb").unwrap();
        cmd.args(["pack", "apply", "--dry-run", "--config"])
            .arg(&cfg)
            .arg("--pack")
            .arg(packs_root().join("showcase"));
        if demo {
            cmd.arg("--demo");
        }
        let out = cmd.assert().success().get_output().clone();
        String::from_utf8(out.stdout).unwrap()
    };
    let plain = run(false);
    assert!(plain.contains("+ page home"), "{plain}");
    assert!(!plain.contains("+ demo "), "{plain}");
    let with_demo = run(true);
    for want in [
        "+ demo crm_business demo-biz-1",
        "+ demo crm_contact demo-contact-1",
        "+ demo crm_outreach_draft demo-draft-2",
    ] {
        assert!(with_demo.contains(want), "no {want:?} in:\n{with_demo}");
    }
    for visitor in ["demo lead", "demo shop_request"] {
        assert!(!with_demo.contains(visitor), "{with_demo}");
    }
}

/// The built-in pack has no demo rows: with `--demo` it applies as usual
/// and says so in one line.
#[test]
fn the_built_in_pack_has_no_demo_data() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args([
            "pack",
            "apply",
            "--pack",
            "professional",
            "--demo",
            "--config",
        ])
        .arg(&cfg)
        .assert()
        .success()
        .get_output()
        .clone();
    let out = String::from_utf8(out.stdout).unwrap();
    let said: Vec<&str> = out.lines().filter(|l| l.contains("no demo data")).collect();
    assert_eq!(said, ["pack professional has no demo data"], "{out}");
    assert!(out.contains("+ page home"), "{out}");
    assert!(!out.contains("+ demo "), "{out}");
}

/// A pack folder without `demo.json` applies with `--demo` and says in one
/// line that it has no demo data.
#[test]
fn the_demo_flag_on_a_pack_without_demo_data_says_so() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path());
    let dir = pack_dir(&small_pack(), None);
    let run = |demo: bool| {
        let mut cmd = Command::cargo_bin("karb").unwrap();
        cmd.args(["pack", "apply", "--dry-run", "--config"])
            .arg(&cfg)
            .arg("--pack")
            .arg(dir.path());
        if demo {
            cmd.arg("--demo");
        }
        let out = cmd.assert().success().get_output().clone();
        String::from_utf8(out.stdout).unwrap()
    };
    let with_demo = run(true);
    let said: Vec<&str> = with_demo
        .lines()
        .filter(|l| l.contains("no demo data"))
        .collect();
    assert_eq!(said, ["pack small has no demo data"], "{with_demo}");
    assert!(with_demo.contains("+ page contact"), "{with_demo}");
    assert!(!run(false).contains("no demo data"));
}
