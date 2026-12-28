//! Every directory pack under `packs/` applies cleanly on the demo build
//! (`leads`, `appointments`, `shop`; #340), the way the job runner applies
//! it: from its directory, filled with a business name and a city. A second
//! apply adds nothing, so re-running a demo job is safe.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{config::Config, module::Capabilities, module::Module, site::SiteModule};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackChange, PackVars},
};
use std::path::{Path, PathBuf};

#[path = "common/packs_here.rs"]
mod packs_here;

#[path = "common/thin_packs.rs"]
mod thin_packs;

/// A pack as the content tests apply it: a demonstration pack is taken
/// without its demo data here (`pack_demo.rs` holds the rule).
fn from_path(dir: &Path) -> anyhow::Result<pack::Pack> {
    let mut p = pack::from_path(dir)?;
    p.demo_only = false;
    Ok(p)
}

async fn demo_site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    (state, dir)
}

fn pack_dirs() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .filter(|p| packs_here::for_this_build(p))
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no packs under {}", root.display());
    dirs
}

/// The tests that go through every pack skip those of a module left out of the
/// build (`packs_here`). With every such module in, they must skip none.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[test]
fn a_full_build_leaves_no_pack_out() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut all: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    all.sort();
    assert_eq!(pack_dirs(), all);
    // `brand_cli` applies this one and skips it by the same rule.
    let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sites/first-contact");
    assert!(packs_here::for_this_build(&site));
}

/// The ids of the enabled modules, sorted.
fn enabled_modules(state: &AppState) -> Vec<String> {
    let mut on: Vec<String> = state
        .modules
        .list()
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["enabled"] == true)
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    on.sort();
    on
}

/// The entity menu entries as `(type, section, advanced)`: what the dashboard
/// builds from `GET /v1/modules` (`routes/e/menu.ts`): the entities of the
/// enabled modules, less those whose schema says `x-menu: false`.
fn menu_entities(state: &AppState) -> Vec<(String, String, bool)> {
    state
        .modules
        .list()
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["enabled"] == true)
        .flat_map(|m| m["entities"].as_array().unwrap().clone())
        .filter(|e| e["schema"]["x-menu"] != false)
        .map(|e| {
            let s = &e["schema"];
            (
                e["type"].as_str().unwrap().to_owned(),
                s["x-section"].as_str().unwrap_or("content").to_owned(),
                s["x-menu-advanced"] == true,
            )
        })
        .collect()
}

/// Seeded rows of an entity type for a pack, from the seed ledger.
async fn seeded(state: &AppState, pack_id: &str, entity_type: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM pack_seed WHERE pack_id = ? AND entity_type = ?")
        .bind(pack_id)
        .bind(entity_type)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn every_pack_applies_on_the_demo_build_and_twice_adds_nothing() {
    let vars = PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let p = from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let (state, _d) = demo_site().await;

        let preview = pack::apply(&state, &p, &vars, true)
            .await
            .unwrap_or_else(|e| panic!("{name} (dry run): {e:#}"));
        let first = pack::apply(&state, &p, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:#}"));
        assert_eq!(
            preview, first,
            "{name}: the dry run must report what the apply does"
        );

        let second = pack::apply(&state, &p, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("{name} (second apply): {e:#}"));
        let added: Vec<_> = second
            .iter()
            .filter(|c| matches!(c, PackChange::Added { .. }))
            .collect();
        assert!(added.is_empty(), "{name}: a second apply added {added:?}");

        // The pack decides the owner's menu (#366): exactly its modules are
        // on (the kernel's always), the control room never, and every other
        // module's screens are gone.
        let wanted = p
            .modules
            .clone()
            .unwrap_or_else(|| panic!("{name}: a pack in packs/ must list its modules"));
        let on = enabled_modules(&state);
        let mut want: Vec<String> = wanted.clone();
        want.push("site".into());
        want.sort();
        assert_eq!(on, want, "{name}: enabled modules");
        assert!(!state.modules.is_enabled("fleet"), "{name}: fleet is on");
        let menu = menu_entities(&state);
        let types: Vec<&str> = menu.iter().map(|(t, ..)| t.as_str()).collect();
        // A module's screens are in the menu only when the pack lists it
        // (the showcase pack lists them all); the control room's never.
        for (prefix, module) in [
            ("fleet_", "fleet"),
            ("crm_", "crm"),
            ("kb_", "knowledge"),
            ("faq_", "faq"),
        ] {
            assert_eq!(
                types.iter().any(|t| t.starts_with(prefix)),
                wanted.iter().any(|m| m == module),
                "{name}: {prefix}* in the menu: {types:?}"
            );
        }
        // What a pack's own modules put under «محتوا» beside pages and posts.
        let lists = |m: &str| wanted.iter().any(|w| w == m);
        let in_content = |t: &str| {
            ["page", "post"].contains(&t)
                || t.starts_with("shop_")
                || (t.starts_with("faq_") && lists("faq"))
                || (t.starts_with("kb_") && lists("knowledge"))
                || (t.starts_with("seo_") && lists("seo"))
                || (t == "redirects_rule" && lists("redirects"))
                || (t == "alias" && lists("aliases"))
        };
        let shop = wanted.iter().any(|m| m == "shop");
        assert_eq!(
            types.iter().any(|t| t.starts_with("shop_")),
            shop,
            "{name}: shop screens {types:?}"
        );
        assert!(types.contains(&"lead"), "{name}: no leads {types:?}");
        // Booking: one «نوبت‌دهی» section; doctors, services and hours up
        // front, the rest folded; the bookings and the switches are reached
        // from the day view, not listed again.
        let booking: Vec<_> = menu.iter().filter(|(_, s, _)| s == "booking").collect();
        if wanted.iter().any(|m| m == "appointments") {
            let up_front: Vec<&str> = booking
                .iter()
                .filter(|(.., a)| !a)
                .map(|(t, ..)| t.as_str())
                .collect();
            assert_eq!(
                up_front,
                ["service", "provider", "availability_rule"],
                "{name}: booking up front"
            );
            assert!(booking.iter().any(|(t, _, a)| t == "resource_unit" && *a));
            assert!(!types.contains(&"booking") && !types.contains(&"booking_settings"));
            assert!(
                !menu
                    .iter()
                    .any(|(t, s, _)| s == "content" && !in_content(t)),
                "{name}: booking screens under content: {menu:?}"
            );
        } else {
            assert!(booking.is_empty(), "{name}: booking screens {booking:?}");
        }
        // A second apply switches nothing back.
        assert!(
            second
                .iter()
                .all(|c| !matches!(c, PackChange::Added { kind, .. } if kind == "module")),
            "{name}: {second:?}"
        );

        // Every seed row landed.
        let mut want: std::collections::BTreeMap<&str, i64> = Default::default();
        for row in &p.seed {
            *want.entry(row.type_.as_str()).or_default() += 1;
        }
        for (ty, n) in want {
            assert_eq!(seeded(&state, &p.id, ty).await, n, "{name}: {ty} rows");
        }
    }
}

/// The eight packs as sites applied them before stage 5d-2 (#670), frozen.
fn frozen_pack_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/packs-before-stage5")
        .join(name)
}

/// Every page row as stored, `(id, version, data, updated_at)`, by id.
async fn page_rows(state: &AppState) -> Vec<(String, i64, String, String)> {
    sqlx::query_as("SELECT id, version, data, updated_at FROM site_page ORDER BY id")
        .fetch_all(&state.pool)
        .await
        .unwrap()
}

async fn html(app: &axum::Router, slug: &str) -> (u16, String) {
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    let uri = if slug == "home" {
        "/".to_owned()
    } else {
        format!("/{slug}")
    };
    let res = app
        .clone()
        .oneshot(
            axum::http::Request::get(uri)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Manifests seed (UI primitives stage 5d-2): version 2 of a pack on a site
/// that applied version 1 keeps every page as it is, row and render. It
/// only seeds the page builder switch, which a version 1 site never saved.
#[tokio::test]
async fn pack_v2_applied_on_a_v1_site_changes_no_page() {
    let vars = PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        // A pack added after stage 5d-2 has no version 1 to come from.
        if !frozen_pack_dir(&name).is_dir() {
            continue;
        }
        let v1 = from_path(&frozen_pack_dir(&name)).unwrap();
        let v2 = from_path(&dir).unwrap();
        // Version 3 of the dental pack (its full version) keeps the slugs of
        // version 1, so the same holds for it.
        assert_eq!(v1.version, 1, "{name}");
        assert!(v2.version >= 2, "{name}");
        let d = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app, state) =
            build_app_with(Config::minimal(d.path()), modules, Capabilities::default())
                .await
                .unwrap();
        pack::apply(&state, &v1, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("{name} v1: {e:#}"));
        let rows = page_rows(&state).await;
        let mut pages = vec![];
        for p in &v1.pages {
            pages.push((p.slug.clone(), html(&app, &p.slug).await));
        }

        let changes = pack::apply(&state, &v2, &vars, false)
            .await
            .unwrap_or_else(|e| panic!("{name} v2: {e:#}"));
        // A pack may have gained demo rows since version 1 (shop step 1 gave
        // the handicrafts shop two more products, with their pictures): a
        // new seed row and its media are added, and touch no page.
        let added: Vec<String> = changes
            .iter()
            .filter(|c| {
                matches!(c, PackChange::Added { kind, .. } if kind != "seed" && kind != "media")
            })
            .map(ToString::to_string)
            .collect();
        assert_eq!(added, ["+ layout layout"], "{name}: {changes:?}");
        for p in &v2.pages {
            let kept = PackChange::Kept {
                kind: "page".into(),
                slug: p.slug.clone(),
            };
            assert!(changes.contains(&kept), "{name}/{}: {changes:?}", p.slug);
        }
        assert_eq!(page_rows(&state).await, rows, "{name}: every row as it was");
        for (slug, before) in pages {
            let after = html(&app, &slug).await;
            if slug == "nobat" || slug == "rezerv" {
                // A booking page reads its free times from the clock: only
                // its status is compared; its row is compared above.
                assert_eq!(after.0, before.0, "{name}/{slug}");
                continue;
            }
            assert_eq!(after, before, "{name}/{slug}: the same page");
        }
        let pieces: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_composition")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert_eq!(pieces, 0, "{name}: no piece row");
    }
}

/// Every string of a JSON value, in order.
fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// `packs/dental-leads` is the dental pack for a build without the
/// appointments module (#613): the same look, pages and pictures, with no
/// booking page, no booking rows and no link to one.
#[test]
fn dental_leads_is_the_dental_pack_without_booking() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let full = from_path(&root.join("dental")).unwrap();
    let leads = from_path(&root.join("dental-leads")).unwrap();
    assert_eq!(leads.id, "dental-leads");
    assert_eq!(leads.modules.as_deref(), Some(&["leads".to_owned()][..]));
    assert!(
        leads.seed.is_empty(),
        "no rows of a module it does not list"
    );
    assert_eq!(
        serde_json::to_value(&leads.theme).unwrap(),
        serde_json::to_value(&full.theme).unwrap()
    );
    let slugs =
        |p: &pack::Pack| -> Vec<String> { p.pages.iter().map(|pg| pg.slug.clone()).collect() };
    let mut want = slugs(&full);
    want.retain(|s| s != "nobat");
    assert_eq!(slugs(&leads), want);

    let mut all = vec![];
    strings(&serde_json::to_value(&leads).unwrap(), &mut all);
    for s in &all {
        assert!(!s.contains("/nobat"), "a link to the booking page: {s}");
    }
    let blocks = std::fs::read_to_string(root.join("dental-leads/pack.json")).unwrap();
    assert!(!blocks.contains("\"type\": \"booking\""));
    // The same pictures, file for file.
    let files = |dir: &str| -> Vec<(String, Vec<u8>)> {
        let mut f: Vec<_> = std::fs::read_dir(root.join(dir).join("media"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .map(|p| {
                (
                    p.file_name().unwrap().to_string_lossy().into_owned(),
                    std::fs::read(&p).unwrap(),
                )
            })
            .collect();
        f.sort();
        f
    };
    assert_eq!(files("dental-leads"), files("dental"));
}

/// Item 6 of the dentist brief: every direction a pack ships applies on a
/// fresh site (so its theme and every variant it names are valid), lands the
/// direction's theme, and keeps the pack's words. The dental and engineering
/// packs each ship two beside `default`.
#[tokio::test]
async fn every_direction_of_every_pack_applies() {
    let mut shipped = std::collections::BTreeMap::new();
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let thin = thin_packs::thin(&dir);
        let p = from_path(thin.path()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let choices = pack::directions(&p);
        assert_eq!(choices[0].id, pack::DEFAULT_DIRECTION, "{name}");
        shipped.insert(name.clone(), choices.len() - 1);
        let mut written = vec![];
        strings(&serde_json::to_value(&p.pages).unwrap(), &mut written);
        for choice in &choices[1..] {
            let id = choice.id.as_str();
            assert!(
                !choice.label.is_empty() && !choice.about.is_empty(),
                "{name} {id}"
            );
            let directed =
                pack::directed(&p, Some(id)).unwrap_or_else(|e| panic!("{name} {id}: {e:#}"));
            assert_ne!(
                serde_json::to_value(&directed.theme).unwrap(),
                serde_json::to_value(&p.theme).unwrap(),
                "{name} {id}: the pack's own theme"
            );
            let (state, _d) = demo_site().await;
            pack::apply(&state, &directed, &PackVars::default(), false)
                .await
                .unwrap_or_else(|e| panic!("{name} {id}: {e:#}"));
            let (theme, _) = state.settings.get("theme").await.unwrap();
            assert_eq!(
                theme["primary"],
                serde_json::to_value(&directed.theme).unwrap()["primary"],
                "{name} {id}"
            );
            // Only variants differ in the pages: every string the pack wrote is still there.
            let mut now = vec![];
            strings(&serde_json::to_value(&directed.pages).unwrap(), &mut now);
            for s in &written {
                assert!(now.contains(s) || s.len() < 12, "{name} {id}: lost {s:?}");
            }
        }
    }
    for name in ["dental", "dental-leads", "engineering"] {
        assert_eq!(shipped[name], 2, "{name}");
    }
}

/// "Manifests seed, the dashboard owns": after the first apply the owner's
/// module switches stand. A second apply keeps a module the owner switched
/// on, says so in the dry run, switches back on a listed module the owner
/// switched off, and never switches one off.
#[tokio::test]
async fn a_second_apply_keeps_the_modules_the_owner_switched_on() {
    use karb_core::{
        auth::{Actor, ActorKind},
        ctx::Ctx,
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental");
    let p = from_path(&root).unwrap();
    let (state, _dir) = demo_site().await;
    pack::apply(&state, &p, &PackVars::default(), false)
        .await
        .unwrap();
    assert!(
        !state.modules.is_enabled("crm"),
        "the first apply sets the list"
    );
    assert!(state.modules.is_enabled("leads"));

    // The owner, in the dashboard: the full CRM on, the request form off.
    let owner = Ctx::system(Actor {
        sub: "user:owner".to_owned(),
        username: "owner".to_owned(),
        perms: vec!["modules:write".to_owned()],
        kind: ActorKind::Human,
    });
    for (module, enabled) in [("crm", true), ("leads", false)] {
        let input = serde_json::json!({"module": module, "enabled": enabled});
        state
            .commands
            .run(&owner, "modules.set_enabled", input)
            .await
            .unwrap();
    }

    let change = |kept: bool, slug: &str| {
        let (kind, slug) = ("module".to_owned(), slug.to_owned());
        if kept {
            PackChange::Kept { kind, slug }
        } else {
            PackChange::Added { kind, slug }
        }
    };
    let preview = pack::apply(&state, &p, &PackVars::default(), true)
        .await
        .unwrap();
    assert!(
        preview.contains(&change(true, "crm on (not in the pack's list)")),
        "{preview:?}"
    );
    assert!(preview.contains(&change(false, "leads on")), "{preview:?}");
    assert!(state.modules.is_enabled("crm") && !state.modules.is_enabled("leads"));

    let second = pack::apply(&state, &p, &PackVars::default(), false)
        .await
        .unwrap();
    assert_eq!(second, preview, "the dry run reports what the apply does");
    assert!(
        state.modules.is_enabled("crm"),
        "the owner's module is still on"
    );
    assert!(
        state.modules.is_enabled("leads"),
        "a listed module is back on"
    );
    assert!(
        !second
            .iter()
            .any(|c| matches!(c, PackChange::Added { slug, .. } if slug.ends_with(" off"))),
        "a second apply switched a module off: {second:?}"
    );
}

/// The three shop demo packs sell by «درخواست خرید» (shop step 1 has no
/// cart, payment or order): none of their shop rows (a category, a product,
/// its description, attributes and the alt text of its pictures) says
/// otherwise, and each pack's demo shows at least twelve products. The
/// products are demo data: a client's shop starts empty.
#[test]
fn the_shop_rows_of_the_demo_packs_speak_of_no_cart_or_order() {
    for name in ["mobile-shop", "handicrafts", "restaurant"] {
        let dir = pack_dirs()
            .into_iter()
            .find(|d| d.file_name().is_some_and(|f| f == name))
            .unwrap_or_else(|| panic!("no pack {name}"));
        let read = |file: &str| -> serde_json::Value {
            serde_json::from_str(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap()
        };
        let (pack, demo) = (read("pack.json"), read("demo.json"));
        let rows: Vec<&serde_json::Value> = [&pack, &demo]
            .into_iter()
            .flat_map(|file| file["seed"].as_array().unwrap())
            .filter(|r| r["type"] == "shop_category" || r["type"] == "shop_product")
            .collect();
        let products = rows.iter().filter(|r| r["type"] == "shop_product").count();
        assert!(products >= 12, "{name}: {products} products");
        let english = ["cart", "basket", "checkout", "payment", "order", "orders"];
        for row in rows {
            let text = row["data"].to_string();
            for stem in ["سبد", "پرداخت", "سفارش", "تسویه"] {
                assert!(!text.contains(stem), "{name}: «{stem}» in {text}");
            }
            let found: Vec<&str> = text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| english.contains(&w.to_lowercase().as_str()))
                .collect();
            assert_eq!(found, [""; 0], "{name}: {text}");
        }
    }
}
