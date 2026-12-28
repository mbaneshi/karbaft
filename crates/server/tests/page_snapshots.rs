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
    ("showcase", "nobat"),
];

/// A pack as the content tests apply it: a demonstration pack is taken
/// without its demo data here (`pack_demo.rs` holds the rule).
fn from_path(dir: &Path) -> anyhow::Result<pack::Pack> {
    let mut p = pack::from_path(dir)?;
    p.demo_only = false;
    Ok(p)
}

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

/// The packs as shipped now, under `packs/` (version 2 since stage 5d-2),
/// less those that list a module this build is without.
fn live_pack_dirs() -> Vec<PathBuf> {
    let mut dirs = dirs_under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs"));
    dirs.retain(|d| packs_here::for_this_build(d));
    dirs
}

/// Packs rewritten before their version 2 could be frozen (the full dental
/// pack, its leads-only variant and the full engineering pack): the
/// comparisons with version 1 have nothing of theirs to compare. The showcase
/// pack was added later and has no frozen copy at all.
const REWRITTEN: &[&str] = &["dental", "dental-leads", "engineering", "showcase"];

/// The version 1 and the version 2 copy of every pack that has both, as two
/// lists in the same order. Version 2 is read from a frozen copy too
/// (`packs-arranged-stage5`): the shipped packs are rewritten as their content
/// grows, and these comparisons are about the layout blocks showing what the
/// version 1 blocks showed, so they keep their own inputs.
fn arranged_pack_dirs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let arranged = dirs_under(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/packs-arranged-stage5"),
    );
    let frozen = arranged
        .iter()
        .map(|d| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/packs-before-stage5")
                .join(d.file_name().unwrap())
        })
        .collect();
    (frozen, arranged)
}

/// A page with the ids of its uploaded media taken out: a pack's pictures
/// get a new id on every apply.
fn without_media_ids(body: &str) -> String {
    without_ids_after(body, "/media/")
}

/// A page with the ids of its services taken out: a block of services to
/// book has a button per service, and a pack's services get new ids too.
fn without_service_ids(body: &str) -> String {
    without_ids_after(body, "<button name=\"s\" value=\"")
}

/// `body` with the id that follows every `mark` replaced by `ID`.
fn without_ids_after(body: &str, mark: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(i) = rest.find(mark) {
        let (head, tail) = rest.split_at(i + mark.len());
        out.push_str(head);
        let end = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(tail.len());
        out.push_str("ID");
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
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
        ..Default::default()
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
        let p = from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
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
        let p = from_path(&dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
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

#[path = "common/content.rs"]
mod content;

#[path = "common/motion.rs"]
mod motion_check;

#[path = "common/packs_here.rs"]
mod packs_here;

#[path = "common/thin_packs.rs"]
mod thin_packs;

/// Reduced motion over every page we ship (UI primitives stage 6a, #670):
/// the frozen packs, the live packs and the proof fixtures, each applied to
/// a fresh demo site; no animation or transition on any page moves when
/// the visitor asks for less motion.
#[tokio::test]
async fn every_pack_page_s_motion_stops_under_reduced_motion() {
    let proof = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/proof");
    let mut pictured = live_pack_dirs();
    if proof.is_dir() {
        pictured.extend(dirs_under(&proof));
    }
    // The frozen packs have no pictures of their own; the others are applied
    // with tiny ones, the subject here being the styles.
    let frozen = pack_dirs().into_iter().map(|d| (d, false));
    let dirs = frozen.chain(pictured.into_iter().map(|d| (d, true)));
    let mut pages = 0;
    for (dir, thinned) in dirs {
        let name = dir.display().to_string();
        let thin = thinned.then(|| thin_packs::thin(&dir));
        let from = thin.as_ref().map_or(dir.as_path(), |t| t.path());
        for (slug, status, body) in render_pack(from).await {
            if status != StatusCode::OK {
                continue;
            }
            pages += 1;
            let css = motion_check::all_styles(&body);
            assert!(css.contains("site-edge"), "{name}/{slug}: base CSS read");
            let breaches = motion_check::motion_breaches(&css);
            assert!(breaches.is_empty(), "{name}/{slug}: {breaches:?}");
        }
    }
    assert!(pages > 50, "{pages} pages checked");
}

/// Every page of a pack applied to a fresh demo site: `(slug, status,
/// HTML)`, slugs sorted.
async fn render_pack(dir: &Path) -> Vec<(String, StatusCode, String)> {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let p = from_path(dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let (app, _d, state) = demo_site().await;
    pack::apply(&state, &p, &vars(), false)
        .await
        .unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let mut slugs: Vec<String> = p.pages.iter().map(|pg| pg.slug.clone()).collect();
    slugs.sort();
    let mut out = vec![];
    for slug in slugs {
        let uri = if slug == "home" {
            "/".to_owned()
        } else {
            format!("/{slug}")
        };
        let (status, body) = get(&app, &uri).await;
        out.push((slug, status, body));
    }
    out
}

/// The packs as shipped (version 2 since stage 5d-2, #670): status and hash
/// of every page, so a later change to a pack or the renderer is seen.
/// Refreshed on purpose only, like the other snapshots here.
#[tokio::test]
async fn every_pack_v2_page_renders_stable() {
    let mut lines = vec![];
    for dir in live_pack_dirs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for (slug, status, body) in render_pack(&dir).await {
            if UNSTABLE.contains(&(name.as_str(), slug.as_str())) {
                lines.push(format!(
                    "{name}/{slug} {} skipped booking ids and clock",
                    status.as_u16()
                ));
                continue;
            }
            lines.push(format!(
                "{name}/{slug} {} {}",
                status.as_u16(),
                sha256_hex(&without_service_ids(&without_media_ids(&body)))
            ));
        }
    }
    // A pack left out above keeps its lines here, as the file lists them.
    let listed = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/golden/packs_v2.txt"
    ))
    .unwrap_or_default();
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    lines.extend(listed.lines().filter_map(|l| {
        let dir = packs.join(l.split_once('/')?.0);
        (dir.is_dir() && !packs_here::for_this_build(&dir)).then(|| l.to_owned())
    }));
    // By pack as the folders are sorted, each pack's pages in their order.
    lines.sort_by(|a, b| a.split('/').next().cmp(&b.split('/').next()));
    golden("packs_v2.txt", &(lines.join("\n") + "\n"));
}

/// Translatable `(path, value)` of every page of a pack, by slug, filled
/// with the test's vars.
fn pack_fields_of(dir: &Path) -> Vec<(String, Vec<(String, String)>)> {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let p = from_path(dir).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let p = pack::fill(&p, &vars()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let mut pages: Vec<Value> = p
        .pages
        .iter()
        .map(|pg| serde_json::to_value(pg).unwrap())
        .collect();
    pages.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));
    pages
        .iter()
        .map(|page| (page["slug"].as_str().unwrap().to_owned(), page_fields(page)))
        .collect()
}

/// Version 2 of a pack keeps every page, block id and text of version 1: the
/// translatable paths and their values are the same, in the same order.
#[tokio::test]
async fn pack_v2_keeps_every_translatable_path_of_v1() {
    karb_modules::install_catalogue();
    let (frozen, live) = arranged_pack_dirs();
    let names = |d: &[PathBuf]| -> Vec<String> {
        d.iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    };
    assert_eq!(names(&frozen), names(&live), "the same packs");
    let mut paths = 0;
    for (v1, v2) in frozen.iter().zip(&live) {
        let name = v1.file_name().unwrap().to_string_lossy().into_owned();
        let (a, b) = (pack_fields_of(v1), pack_fields_of(v2));
        assert_eq!(
            a.iter().map(|(s, _)| s).collect::<Vec<_>>(),
            b.iter().map(|(s, _)| s).collect::<Vec<_>>(),
            "{name}: the same pages"
        );
        for ((slug, f1), (_, f2)) in a.iter().zip(&b) {
            assert_eq!(f1, f2, "{name}/{slug}: the same paths and values");
            paths += f1.len();
        }
    }
    // As many as pack_fields.txt lists (computed from the frozen copies).
    let listed = std::fs::read_to_string(format!(
        "{}/tests/fixtures/golden/pack_fields.txt",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
    .lines()
    .filter(|l| !REWRITTEN.iter().any(|p| l.starts_with(&format!("{p}/"))))
    .count();
    assert_eq!(paths, listed);
}

/// Each page of version 2 shows what version 1 showed: the same text runs,
/// link targets, images with alt and heading levels, in order, inside
/// `<main>`. The packs place only `hero`, `cards` and `services` twins,
/// none of which has a row in the twins' known differences, so the two
/// lists must be equal as they are.
#[tokio::test]
async fn every_pack_v2_page_shows_the_v1_content() {
    use content::{KNOWN_DIFFERENCES, main_of, reduce};
    let mut compared = 0;
    let (frozen, live) = arranged_pack_dirs();
    for (v1, v2) in frozen.iter().zip(live.iter()) {
        let name = v1.file_name().unwrap().to_string_lossy().into_owned();
        let live: Value =
            serde_json::from_str(&std::fs::read_to_string(v2.join("pack.json")).unwrap()).unwrap();
        for page in live["pages"].as_array().unwrap() {
            let mut stack: Vec<&Value> = page["doc"]["sections"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|s| s["blocks"].as_array().unwrap())
                .collect();
            while let Some(b) = stack.pop() {
                let t = b["type"].as_str().unwrap();
                assert!(
                    !KNOWN_DIFFERENCES.iter().any(|(k, ..)| *k == t),
                    "{name}: {t} has a known difference; apply it here"
                );
                stack.extend(b["children"].as_array().into_iter().flatten());
            }
        }
        let (a, b) = (render_pack(v1).await, render_pack(v2).await);
        assert_eq!(a.len(), b.len(), "{name}");
        for ((slug, s1, h1), (_, s2, h2)) in a.iter().zip(&b) {
            assert_eq!(s1, s2, "{name}/{slug}");
            if UNSTABLE.contains(&(name.as_str(), slug.as_str())) {
                // A booking page: its buttons carry new row ids on every
                // seed; it holds no twin in either version.
                continue;
            }
            if slug == "home" {
                // The comparison is not empty-handed: version 2's home is
                // arranged differently and holds its twins.
                assert_ne!(h1, h2, "{name}/home");
                assert!(h2.contains("l-box") && !h1.contains("l-box"), "{name}/home");
                assert!(
                    h2.contains("id=\"hero-panel\"") || h2.contains("id=\"hero-words\""),
                    "{name}/home: the hero twin"
                );
            }
            let (want, got) = (reduce(main_of(h1)), reduce(main_of(h2)));
            assert!(!want.is_empty(), "{name}/{slug}");
            assert_eq!(
                got,
                want,
                "{name}/{slug}:\nv1: {}\nv2: {}",
                main_of(h1),
                main_of(h2)
            );
            compared += 1;
        }
    }
    assert_eq!(
        compared, 26,
        "every page of the six packs but their three booking pages"
    );
}
