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
