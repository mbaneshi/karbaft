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
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no packs under {}", root.display());
    dirs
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
    };
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let p = pack::from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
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
        for prefix in ["fleet_", "crm_", "kb_", "faq_"] {
            assert!(
                !types.iter().any(|t| t.starts_with(prefix)),
                "{name}: {prefix}* in the menu: {types:?}"
            );
        }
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
                !menu.iter().any(|(t, s, _)| s == "content"
                    && !["page", "post"].contains(&t.as_str())
                    && !t.starts_with("shop_")),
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
