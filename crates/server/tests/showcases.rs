//! Every folder under `showcases/` applies to an empty site, and the home page
//! then renders. A showcase that ships a `demo.json` is applied a second time
//! with it, through the same loader as `karb pack apply --demo`; one without
//! (the Portuguese one) is applied once, and that is not a failure.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{
    config::Config,
    module::{Capabilities, Module},
};
use karb_server::{
    app::build_app_with,
    pack::{self, PackVars},
    pack_demo::{self, Demo},
};
use karb_site::SiteModule;
use std::path::{Path, PathBuf};

#[path = "common/thin_packs.rs"]
mod thin_packs;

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
async fn every_showcase_applies_and_renders() {
    karb_server::brand::install_own().unwrap();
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
        let demo = match Demo::from_dir(&dir) {
            Ok(d) => d,
            Err(e) => {
                refused.push(format!("{name}: demo.json: {e:#}"));
                continue;
            }
        };
        // Without demo rows, then (if the showcase has them) with.
        let runs = if demo.is_some() {
            vec![false, true]
        } else {
            vec![false]
        };
        for with_demo in runs {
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
            let rows = demo.as_ref().filter(|_| with_demo);
            // The run before the demo one takes tiny pictures; the demo run,
            // or the only run, takes the real ones.
            let thin = (demo.is_some() && !with_demo).then(|| thin_packs::thin(&dir));
            let small = thin.as_ref().map(|t| pack::from_path(t.path()).unwrap());
            let p = small.as_ref().unwrap_or(&p);
            if let Err(e) = pack_demo::apply(&state, p, &PackVars::default(), rows, false).await {
                refused.push(format!("{what}: {e:#}"));
                continue;
            }
            let (status, html) = home(&app).await;
            assert_eq!(status, 200, "{what}: {html}");
            assert!(html.contains("</html>"), "{what}: not a whole page");
            assert!(!html.contains("{{"), "{what}: an unfilled placeholder");
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
