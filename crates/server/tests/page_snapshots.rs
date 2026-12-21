//! What public pages look like, frozen: first taken before UI stage 2
//! (Node, #670), on the unchanged code.
//!
//! Every built-in block in every variant with every band and spacing, every
//! page of every pack, and every pack page's translatable paths. A change
//! that only moves code must leave all three byte for byte the same: for
//! such a change a diff is a bug, so never refresh these files to make a
//! test pass. A change that alters what public pages render on purpose (a
//! template, the markdown renderer, a pack) refreshes them with
//! `UPDATE_GOLDEN=1 cargo test -p karb-server --test page_snapshots` and
//! says so in its pull request.
//!
//! The pack snapshots read `tests/fixtures/packs-before-stage5/`: byte for
//! byte copies of the eight pack files as they were before stage 5d-2 moved
//! the packs to version 2 (#670). Those copies are never edited: they are
//! the stored data of every site that applied a pack before, and keep
//! `packs.txt` and `pack_fields.txt` guarding the renderer. The live packs
//! have their own snapshot, `packs_v2.txt`.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    config::Config,
    module::{Capabilities, Module},
    site::{SiteModule, builtin_blocks, translatable::page_fields},
};
use karb_server::{
    app::{build_app, build_app_with},
    pack::{self, PackVars},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

/// Pack pages whose HTML is not the same on every run, so they are not
/// hashed: `(pack, slug)`. Each holds a booking block, whose buttons carry
/// the seeded services' row ids (UUID v7, new on every seed) and whose free
/// times are read from the clock. Found by two runs on the unchanged code.
const UNSTABLE: &[(&str, &str)] = &[
    ("dental", "nobat"),
    ("law-office", "nobat"),
    ("restaurant", "rezerv"),
    ("salon", "nobat"),
];

async fn demo_site() -> (Router, tempfile::TempDir, karb_server::app::AppState) {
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
    (app, dir, state)
}

/// Today's pack files, frozen before the packs moved to version 2 (stage
/// 5d-2): what sites that applied a pack hold, so the three snapshots above
/// keep guarding the renderer.
fn pack_dirs() -> Vec<PathBuf> {
    dirs_under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/packs-before-stage5"))
}

/// The packs as shipped now, under `packs/` (version 2 since stage 5d-2).
fn live_pack_dirs() -> Vec<PathBuf> {
    dirs_under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs"))
}

fn dirs_under(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "no packs under {}", root.display());
    dirs
}

fn vars() -> PackVars {
    PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
    }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn golden(file: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(
        body, want,
        "{file} changed. If this change alters rendered public pages on purpose, refresh it with \
         `UPDATE_GOLDEN=1 cargo test -p karb-server --test page_snapshots` and say so in the pull \
         request; if it only moves code, this is a regression"
    );
}

fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn admin_cookie(app: &Router, state: &karb_server::app::AppState) -> String {
    let pw = format!(
        "pw-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    create_user(&state.pool, "admin", &pw, "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": pw}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn every_block_layout_renders_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let cookie = admin_cookie(&app, &state).await;

    let bands = [
        None,
        Some("light"),
        Some("muted"),
        Some("brand"),
        Some("inverse"),
    ];
    let spacings = [None, Some("tight"), Some("normal"), Some("loose")];
    let mut sections = vec![];
    // The layout primitives have their own goldens (layout_render.rs, B11).
    for b in builtin_blocks().into_iter().filter(|b| b.group != "layout") {
        for v in b.variants {
            let i = sections.len();
            let mut s = json!({"blocks": [{
                "id": format!("{}-{}", b.type_, v.id).replace('_', "-"),
                "type": b.type_,
                "variant": v.id,
                "props": b.fixture(),
            }]});
            if let Some(band) = bands[i % bands.len()] {
                s["band"] = json!(band);
            }
            if let Some(spacing) = spacings[i % spacings.len()] {
                s["spacing"] = json!(spacing);
            }
            sections.push(s);
        }
    }
    let data = json!({"slug": "every-block", "title": "همهٔ بلوک‌ها", "published": true,
                      "doc": {"sections": sections}});
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
                .header(header::COOKIE, &cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": data}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(
        status.is_success(),
        "create every-block: {status} {}",
        String::from_utf8_lossy(&body)
    );

    let (status, body) = get(&app, "/every-block").await;
    assert_eq!(status, StatusCode::OK);
    golden("every_block.html", &body);
}

#[tokio::test]
async fn every_pack_page_renders_unchanged() {
    let mut lines = vec![];
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let p = pack::from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let (app, _d, state) = demo_site().await;
        pack::apply(&state, &p, &vars(), false)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let mut slugs: Vec<&str> = p.pages.iter().map(|pg| pg.slug.as_str()).collect();
        slugs.sort();
        for slug in slugs {
            let uri = if slug == "home" {
                "/".to_owned()
            } else {
                format!("/{slug}")
            };
            let (status, body) = get(&app, &uri).await;
            if UNSTABLE.contains(&(name.as_str(), slug)) {
                // The status still counts; the body is not hashed.
                lines.push(format!(
                    "{name}/{slug} {} skipped booking ids and clock",
                    status.as_u16()
                ));
                continue;
            }
            lines.push(format!(
                "{name}/{slug} {} {}",
                status.as_u16(),
                sha256_hex(&body)
            ));
        }
    }
    golden("packs.txt", &(lines.join("\n") + "\n"));
}

#[tokio::test]
async fn every_pack_page_translates_to_the_same_paths() {
    // The block table is read here: install it rather than rely on another
    // test of this binary having booted a site first (stage 5d).
    karb_modules::install_catalogue();
    let mut lines = vec![];
    for dir in pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let p = pack::from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let p = pack::fill(&p, &vars()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let mut pages: Vec<Value> = p
            .pages
            .iter()
            .map(|pg| serde_json::to_value(pg).unwrap())
            .collect();
        pages.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));
        for page in &pages {
            let slug = page["slug"].as_str().unwrap();
            for (path, _) in page_fields(page) {
                lines.push(format!("{name}/{slug} {path}"));
            }
        }
    }
    golden("pack_fields.txt", &(lines.join("\n") + "\n"));
}
