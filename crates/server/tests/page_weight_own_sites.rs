//! What our own pages weigh: the ground for `PAGE_BYTES`. A report, not a
//! check: a fresh site and every pack under `packs/` on an invented business,
//! crawled from the home page, plus the golden pages. Run by hand:
//! `cargo test -p karb-server --test page_weight_own_sites -- --ignored --nocapture`
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{Router, body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::{config::Config, module::Capabilities, module::Module, site::SiteModule};
use karb_server::{
    app::build_app_with,
    pack::{self, PackVars},
    page_weight::{Kind, Stored, Weight, judge, weigh, weigh_with_uploads},
    render::Renderer,
};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::Path;
use tower::ServiceExt;

/// Body and content type of a `200`.
async fn get(app: &Router, url: &str) -> Option<(Vec<u8>, String)> {
    let request = Request::get(url).body(Body::empty()).ok()?;
    let res = app.clone().oneshot(request).await.ok()?;
    if res.status() != 200 {
        return None;
    }
    let kind = res.headers().get("content-type")?.to_str().ok()?.to_owned();
    let body = res.into_body().collect().await.ok()?.to_bytes().to_vec();
    Some((body, kind))
}

fn kib(w: &Weight, kind: Kind) -> u64 {
    w.parts
        .iter()
        .filter(|p| p.kind == kind)
        .map(|p| p.bytes)
        .sum::<u64>()
        / 1024
}

fn row(site: &str, page: &str, w: &Weight) {
    println!(
        "| {site} | {page} | {} | {} | {} | {} | {} | {} | {} | {} |",
        w.total() / 1024,
        kib(w, Kind::Html),
        kib(w, Kind::Css),
        kib(w, Kind::Script),
        kib(w, Kind::Font),
        kib(w, Kind::Picture),
        kib(w, Kind::Video),
        w.unknown.len(),
    );
    assert!(judge(None, w).len() <= 1);
}

async fn site(name: &str, pack_dir: Option<&Path>) {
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
    if let Some(dir) = pack_dir {
        let mut p = pack::from_path(dir).unwrap();
        p.demo_only = false;
        let vars = PackVars {
            business_name: Some("نمونهٔ کاربافت".into()),
            city: Some("شیراز".into()),
            ..Default::default()
        };
        pack::apply(&state, &p, &vars, false).await.unwrap();
    }
    let mut queue = VecDeque::from(["/".to_owned()]);
    let mut seen = BTreeSet::from(["/".to_owned()]);
    let mut files: HashMap<String, Option<(u64, Option<String>)>> = HashMap::new();
    let mut pages = 0;
    while let Some(url) = queue.pop_front() {
        let Some((body, kind)) = get(&app, &url).await else {
            continue;
        };
        if !kind.starts_with("text/html") || pages == 60 {
            continue;
        }
        pages += 1;
        let html = String::from_utf8(body).unwrap();
        for after in html.split("href=\"").skip(1) {
            let link = after.split(['"', '#', '?']).next().unwrap_or_default();
            let ours = link.starts_with('/')
                && !link.starts_with("//")
                && !["/admin", "/static", "/media"]
                    .iter()
                    .any(|p| link.starts_with(p));
            if ours && seen.insert(link.to_owned()) {
                queue.push_back(link.to_owned());
            }
        }
        // Fetch what the page names, and what its stylesheets name in turn.
        let w = loop {
            let known = |u: &str| {
                files
                    .get(u)
                    .cloned()
                    .flatten()
                    .map(|(bytes, text)| Stored { bytes, text })
            };
            let w = weigh_with_uploads(&state.pool, &html, known).await.unwrap();
            let fresh: Vec<String> = w
                .unknown
                .iter()
                .filter(|u| !files.contains_key(*u))
                .cloned()
                .collect();
            if fresh.is_empty() {
                break w;
            }
            for u in fresh {
                let found = get(&app, &u).await.map(|(body, kind)| {
                    let text = kind
                        .starts_with("text/css")
                        .then(|| String::from_utf8_lossy(&body).into_owned());
                    (body.len() as u64, text)
                });
                files.insert(u, found);
            }
        };
        row(name, &url, &w);
    }
    assert!(pages > 0, "{name}: no page was weighed");
}

#[tokio::test]
#[ignore = "a report, run by hand"]
async fn what_our_own_pages_weigh() {
    println!(
        "| site | page | total KiB | HTML | CSS | script | font | picture | video | unknown |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    site("fresh site", None).await;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut dirs: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    dirs.sort();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        site(&name, Some(&dir)).await;
    }
    let theme = Renderer::new(None);
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    for file in [
        "fixtures/golden/home.html",
        "fixtures/golden/page.html",
        "fixtures/golden/not_found.html",
        "fixtures/golden/every_block.html",
        "golden/brand/showcase-home.html",
    ] {
        let html = std::fs::read_to_string(golden.join(file)).unwrap();
        let w = weigh(&html, |url| {
            let path = url.strip_prefix("/static/")?.split('?').next()?;
            let (bytes, _) = theme.static_file(path)?;
            Some(Stored {
                bytes: bytes.len() as u64,
                text: String::from_utf8(bytes).ok(),
            })
        });
        row("golden", file, &w);
    }
}
