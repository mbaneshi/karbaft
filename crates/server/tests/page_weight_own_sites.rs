//! What our own pages weigh: the ground for `PAGE_BYTES`. A report, not a
//! check: a fresh site and every pack under `packs/` on an invented business,
//! crawled from the home page, plus the golden pages. Run by hand:
//! `cargo test -p karb-server --test page_weight_own_sites -- --ignored --nocapture`
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{Router, body::Body, extract::ConnectInfo, http::Request};
use http_body_util::BodyExt;
use karb_core::storage::{Kind as UploadKind, SITE_SUBJECT};
use karb_core::{auth::Actor, config::Config, ctx::Ctx, module::Capabilities};
use karb_core::{module::Module, site::SiteModule};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
    page_weight::{Kind, Stored, Weight, judge, warning, weigh, weigh_with_uploads},
    render::Renderer,
};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::net::SocketAddr;
use std::path::Path;
use tower::ServiceExt;

/// Body and content type of a `200`.
async fn get(app: &Router, url: &str) -> Option<(Vec<u8>, String)> {
    let mut request = Request::get(url).body(Body::empty()).ok()?;
    let visitor: SocketAddr = "127.0.0.1:1".parse().ok()?;
    request.extensions_mut().insert(ConnectInfo(visitor));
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

/// An invented photograph: smooth colour with grain, `grain` setting how much
/// detail is left once it is scaled down.
fn photo(n: u32, grain: u32) -> Vec<u8> {
    let img = image::RgbImage::from_fn(2400, 1800, |x, y| {
        let cell = (x / 4)
            .wrapping_mul(2_654_435_761)
            .wrapping_add((y / 4).wrapping_mul(2_246_822_519))
            .wrapping_add(n.wrapping_mul(3_266_489_917));
        let speck = ((cell ^ (cell >> 15)).wrapping_mul(668_265_263) >> 16) % grain;
        let base = |v: u32| (40 + v % 160 + speck).min(255) as u8;
        image::Rgb([
            base(x / 12 + n * 7),
            base(y / 9 + n * 13),
            base((x + y) / 20),
        ])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
    out.into_inner()
}

/// The page and every file a browser may ask for, written out so that a real
/// browser can be shown it (`PAGE_DUMP`).
async fn dump(app: &Router, state: &AppState, html: &str, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    std::fs::write(to.join("page.html"), html).unwrap();
    let theme = Renderer::new(None);
    let (font, _) = theme.static_file("vazirmatn.woff2").unwrap();
    std::fs::write(to.join("vazirmatn.woff2"), font).unwrap();
    let ids: Vec<(String,)> = sqlx::query_as("SELECT id FROM storage_object WHERE kind = 'media'")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    for (id,) in ids {
        for width in [320, 640, 1280, 1920] {
            let mut request = Request::get(format!("/media/{id}?w={width}"))
                .body(Body::empty())
                .unwrap();
            let visitor: SocketAddr = "127.0.0.1:1".parse().unwrap();
            request.extensions_mut().insert(ConnectInfo(visitor));
            let res = app.clone().oneshot(request).await.unwrap();
            let at = res.headers()["location"].to_str().unwrap().to_owned();
            let at = at.find("/blob/").map_or(at.as_str(), |i| &at[i..]);
            let (bytes, _) = get(app, at).await.expect("the stored copy");
            std::fs::write(to.join(format!("{id}_{width}")), bytes).unwrap();
        }
    }
}

/// A page whose gallery holds as many photographs as the block allows.
async fn gallery(name: &str, grain: u32) {
    const MOST: u32 = 24;
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state): (Router, AppState) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let upload = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut items = Vec::new();
    for n in 0..MOST {
        let file = state
            .files
            .storage
            .put_small(
                &upload,
                SITE_SUBJECT,
                UploadKind::Media,
                &format!("p{n}.jpg"),
                "image/jpeg",
                photo(n, grain),
            )
            .await
            .unwrap();
        items.push(serde_json::json!({
            "image_src": format!("/media/{}", file.id), "image_alt": "a"
        }));
    }
    let password = format!("p{}-long-enough", std::process::id());
    let user = karb_core::auth::create_user(&state.pool, "admin", &password, "admin").await;
    let page = serde_json::json!({"slug": "g", "title": "t", "published": true, "doc": {"sections":
        [{"blocks": [{"id": "g1", "type": "gallery", "props": {"items": items}}]}]}});
    state
        .commands
        .run(
            &Ctx::system(user.unwrap()),
            "page.create",
            serde_json::json!({"data": page}),
        )
        .await
        .unwrap();
    let (body, _) = get(&app, "/g").await.expect("the gallery page");
    let html = String::from_utf8(body).unwrap();
    let theme = Renderer::new(None);
    let w = weigh_with_uploads(&state.pool, &html, |url| {
        let path = url.strip_prefix("/static/")?.split('?').next()?;
        let (bytes, _) = theme.static_file(path)?;
        Some(Stored {
            bytes: bytes.len() as u64,
            text: String::from_utf8(bytes).ok(),
        })
    })
    .await
    .unwrap();
    row("gallery of 24", name, &w);
    if let Ok(dir) = std::env::var("PAGE_DUMP") {
        dump(
            &app,
            &state,
            &html,
            &Path::new(&dir).join(grain.to_string()),
        )
        .await;
    }
    // What a phone with three device pixels to the CSS pixel is sent instead.
    for width in [640, 1280] {
        let bytes: i64 =
            sqlx::query_scalar("SELECT SUM(size_bytes) FROM storage_variant WHERE width = ?")
                .bind(width)
                .fetch_one(&state.pool)
                .await
                .unwrap();
        println!("{name}: the {width} copies together {} KiB", bytes / 1024);
    }
    for finding in judge(None, &w) {
        println!("{}", warning(&finding, &w, "en"));
    }
}

#[tokio::test]
#[ignore = "a report, run by hand"]
async fn what_a_full_gallery_weighs() {
    gallery("plain photos", 24).await;
    gallery("detailed photos", 90).await;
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
