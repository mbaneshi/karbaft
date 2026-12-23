//! Every folder under `showcases/` applies to an empty site, with and without
//! its demo data, and the home page then renders.
//!
//! `karb pack apply` does not read `demo.json` yet, and a pack may not seed a
//! personal type, so the demo rows are created here through `<type>.create`,
//! in file order, with `@key` resolved from the seed ledger.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{
    auth::Actor, config::Config, ctx::Ctx, module::Capabilities, module::Module, site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn showcase_dirs() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../showcases");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("{}: {e}", root.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no showcases under {}", root.display());
    dirs
}

/// Replaces each string `@<key>` with the id the pack seeded under that key.
async fn resolve(state: &AppState, pack_id: &str, v: &mut Value) {
    match v {
        Value::String(s) => {
            if let Some(key) = s.strip_prefix('@') {
                *s = sqlx::query_scalar(
                    "SELECT entity_id FROM pack_seed WHERE pack_id = ? AND key = ?",
                )
                .bind(pack_id)
                .bind(key)
                .fetch_one(&state.pool)
                .await
                .unwrap_or_else(|e| panic!("{pack_id}: no seeded row @{key}: {e}"));
            }
        }
        Value::Array(a) => {
            for x in a {
                Box::pin(resolve(state, pack_id, x)).await;
            }
        }
        Value::Object(o) => {
            for x in o.values_mut() {
                Box::pin(resolve(state, pack_id, x)).await;
            }
        }
        _ => {}
    }
}

async fn add_demo_rows(state: &AppState, dir: &Path, pack_id: &str) {
    let file = dir.join("demo.json");
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let demo: Value = serde_json::from_str(&text).unwrap();
    let rows = demo["seed"].as_array().expect("demo.json: `seed`");
    assert!(!rows.is_empty(), "{}: no demo rows", file.display());
    for row in rows {
        let ty = row["type"].as_str().expect("demo row: `type`");
        let mut data = row["data"].clone();
        resolve(state, pack_id, &mut data).await;
        let mut actor = Actor::system();
        actor.perms = vec![format!("{ty}:write")];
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
                &format!("{ty}.create"),
                serde_json::json!({ "data": data }),
            )
            .await
            .unwrap_or_else(|e| panic!("{pack_id}: demo row {}: {e}", row["key"]));
    }
}

async fn home(app: &axum::Router) -> (u16, String) {
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    let req = axum::http::Request::get("/")
        .body(axum::body::Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn every_showcase_applies_with_and_without_demo_data() {
    // A showcase that does not apply is noted and the rest still run.
    let mut refused = vec![];
    for dir in showcase_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let p = match pack::from_path(&dir) {
            Ok(p) => p,
            Err(e) => {
                refused.push(format!("{name}: {e:#}"));
                continue;
            }
        };
        for with_demo in [false, true] {
            let what = format!("{name} (demo: {with_demo})");
            let data = tempfile::tempdir().unwrap();
            let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
            modules.extend(karb_modules::all());
            let (app, state) = build_app_with(
                Config::minimal(data.path()),
                modules,
                Capabilities::default(),
            )
            .await
            .unwrap();
            if let Err(e) = pack::apply(&state, &p, &PackVars::default(), false).await {
                refused.push(format!("{what}: {e:#}"));
                continue;
            }
            if with_demo {
                add_demo_rows(&state, &dir, &p.id).await;
            }
            let (status, html) = home(&app).await;
            assert_eq!(status, 200, "{what}: {html}");
            assert!(html.contains("</html>"), "{what}: not a whole page");
            assert!(!html.contains("{{"), "{what}: an unfilled placeholder");
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
