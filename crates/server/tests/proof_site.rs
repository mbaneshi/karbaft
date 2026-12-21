//! The proof site (UI primitives stage 5e, U11, #670): the storefront's
//! home, blog list and product list, and houshkar.ir, rebuilt from data
//! alone (pieces, containers, twins, bindings, the site's scales) on a
//! server with no theme package, compared with what they show today.
//!
//! Today's storefront is the generic package `themes/storefront/` with a
//! neutral overlay written for this test (`fixtures/storefront-overlay/`,
//! no client text). Its content is compared here as the overlay pack on the
//! default theme; the package build itself is compared by screenshots in
//! `tools/pixel-check/proof.sh`.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

#[path = "common/content.rs"]
mod content;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use content::{Item, main_of, reduce};
use http_body_util::BodyExt;
use karb_core::{
    capability::{Capabilities, FakeMessenger},
    config::Config,
    module::Module,
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;

/// Sites that apply houshkar's version 2 install its piece in the
/// process-wide library: the tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Site {
    app: Router,
    state: AppState,
    dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

/// A fresh site with every module and no theme package.
async fn site() -> Site {
    let one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    Site {
        app,
        state,
        dir,
        _one: one,
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn overlay() -> PathBuf {
    fixtures().join("storefront-overlay")
}

fn storefront_proof() -> PathBuf {
    fixtures().join("proof/storefront")
}

fn houshkar_v1() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sites/houshkar.ir")
}

fn houshkar_v2() -> PathBuf {
    fixtures().join("proof/houshkar")
}

fn no_vars() -> PackVars {
    PackVars::default()
}

impl Site {
    async fn apply(&self, dir: &Path) -> Vec<String> {
        let p = pack::from_path(dir).unwrap_or_else(|e| panic!("{}: {e:#}", dir.display()));
        pack::apply(&self.state, &p, &no_vars(), false)
            .await
            .unwrap_or_else(|e| panic!("{}: {e:#}", dir.display()))
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    async fn dry_run(&self, dir: &Path) -> Vec<String> {
        let p = pack::from_path(dir).unwrap();
        pack::apply(&self.state, &p, &no_vars(), true)
            .await
            .unwrap()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, String) {
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn get(&self, uri: &str) -> (StatusCode, String) {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    async fn html(&self, uri: &str) -> String {
        let (status, body) = self.get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn post_form(&self, uri: &str, fields: &[(&str, &str)]) -> (StatusCode, String) {
        let enc = |s: &str| -> String {
            s.bytes()
                .map(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                        (b as char).to_string()
                    }
                    _ => format!("%{b:02X}"),
                })
                .collect()
        };
        let form: Vec<String> = fields
            .iter()
            .map(|(k, v)| format!("{k}={}", enc(v)))
            .collect();
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(form.join("&")))
            .unwrap();
        self.send(req).await
    }

    async fn rows(&self, sql: &str) -> Vec<String> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_all(&self.state.pool)
            .await
            .unwrap()
    }
}

fn pack_json(dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("pack.json")).unwrap()).unwrap()
}

// ---- Task 3: today's storefront, as a neutral overlay fixture ----------------

#[tokio::test]
async fn the_overlay_pack_applies_on_the_default_theme() {
    let s = site().await;
    s.apply(&overlay().join("pack")).await;
    assert!(!s.dir.path().join("themes/active").exists());
    let home = s.html("/").await;
    for heading in [
        "مبلمان چوبی، ساخته با دست",
        "۱۲ سال",
        "هر قطعه یک بار ساخته می‌شود",
        "چوب‌هایی که با آن‌ها کار می‌کنیم",
        "میزها",
        "صندلی‌ها",
        "از دفترچهٔ کارگاه",
        "اندازهٔ خودتان را می‌خواهید؟",
        "از کارگاه",
    ] {
        assert!(main_of(&home).contains(heading), "{heading}");
    }
    let blog = s.html("/blog").await;
    assert!(blog.contains("روغن یا لاک؟"), "{blog}");
    let products = s.html("/products").await;
    assert!(products.contains("نیمکت دونفره"), "{products}");
}

/// Every text file under `dir`, with its path.
fn text_files(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = vec![];
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(t) = std::fs::read_to_string(&p) {
                out.push((p, t));
            }
        }
    }
    out.sort();
    out
}

/// The words around each `@` that look like an e-mail address.
fn emails(text: &str) -> Vec<String> {
    let part = |c: char| c.is_ascii_alphanumeric() || "._-+".contains(c);
    let mut out = vec![];
    for (i, _) in text.match_indices('@') {
        let before: String = text[..i]
            .chars()
            .rev()
            .take_while(|c| part(*c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let after: String = text[i + 1..].chars().take_while(|c| part(*c)).collect();
        if !before.is_empty() && after.contains('.') {
            out.push(format!("{before}@{after}"));
        }
    }
    out
}

/// Host names: runs of `[a-z0-9.-]` holding a dot and ending in a letter
/// run of two or more after the last dot, read only after `//` or `@`.
fn hosts(text: &str) -> Vec<String> {
    let mut out = vec![];
    for marker in ["//", "@"] {
        for (i, _) in text.match_indices(marker) {
            let h: String = text[i + marker.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
                .collect();
            if h.contains('.') {
                out.push(h.to_ascii_lowercase());
            }
        }
    }
    out
}

/// Digit runs of eight or more (Latin or Persian), a phone number's shape.
fn phones(text: &str) -> Vec<String> {
    let latin = |c: char| match c {
        '0'..='9' => Some(c),
        '۰'..='۹' => char::from_u32(c as u32 - '۰' as u32 + '0' as u32),
        _ => None,
    };
    let mut out = vec![];
    let mut run = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        match latin(c) {
            Some(d) => run.push(d),
            None if c == '-' && !run.is_empty() => {}
            None => {
                if run.len() >= 8 {
                    out.push(std::mem::take(&mut run));
                }
                run.clear();
            }
        }
    }
    out
}

#[test]
fn the_overlay_has_no_client_text() {
    // 1. Contact details: only the placeholders.
    let svg_ns = "www.w3.org";
    for (path, text) in text_files(&overlay()) {
        let shown = path.strip_prefix(overlay()).unwrap().display().to_string();
        for e in emails(&text) {
            assert!(e.ends_with("@example.com"), "{shown}: e-mail {e}");
        }
        for h in hosts(&text) {
            assert!(
                h == "example.com" || h == svg_ns,
                "{shown}: a host other than example.com: {h}"
            );
        }
        for p in phones(&text) {
            // Prices are digits too: a phone starts with 0.
            if p.starts_with('0') {
                assert_eq!(p, "02100000000", "{shown}: phone {p}");
            }
        }
    }
    // 2. The package's own rule, run as build.py runs it: the generic
    // package holds no term of the overlay's leakcheck.txt.
    let terms: Vec<String> = std::fs::read_to_string(overlay().join("leakcheck.txt"))
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    assert!(terms.len() >= 3, "{terms:?}");
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/storefront");
    for (path, text) in text_files(&package) {
        if path.components().any(|c| c.as_os_str() == "tools") {
            continue;
        }
        for t in &terms {
            assert!(!text.contains(t.as_str()), "{}: {t}", path.display());
        }
    }
    // 3. The words of the overlay's pages are its own: every term of the
    // leakcheck list is in its pack (so the check above means something).
    let pack = std::fs::read_to_string(overlay().join("pack/pack.json")).unwrap()
        + &std::fs::read_to_string(overlay().join("site/data.html")).unwrap();
    for t in &terms {
        assert!(
            pack.contains(t.as_str()),
            "{t} is not the overlay's own word"
        );
    }
}
