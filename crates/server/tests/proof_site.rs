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
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
use karb_site::SiteModule;
use serde_json::Value;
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

// ---- Task 4: the storefront as data, with no theme package ------------------

/// A visible difference between today's page and the data page that loses
/// no text, link or image: (page, what, reason, the change to today's list
/// that makes the two equal).
type Adjust = fn(&mut Vec<Item>);
type Known = (&'static str, &'static str, &'static str, Adjust);

/// The pages compared: today's address, the proof's address.
const STOREFRONT_PAGES: [(&str, &str); 3] = [
    ("/", "/"),
    ("/blog", "/journal"),
    ("/products", "/catalogue"),
];

fn known_for(table: &[Known], page: &str, today: &mut Vec<Item>) -> Vec<&'static str> {
    let mut used = vec![];
    for (p, what, _, adjust) in table {
        if *p == page {
            adjust(today);
            used.push(*what);
        }
    }
    used
}

/// Media addresses differ between two sites (`/media/<id>` is new per
/// upload): images compare by alt text only.
fn without_media_ids(items: &mut [Item]) {
    for i in items.iter_mut() {
        if let Item::Image(src, _) = i
            && src.starts_with("/media/")
        {
            *src = "/media/*".to_owned();
        }
    }
}

fn show(items: &[Item]) -> String {
    items
        .iter()
        .map(|i| format!("{i:?}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test]
async fn the_storefront_proof_applies_with_no_theme_package() {
    let s = site().await;
    assert!(!s.dir.path().join("themes/active").exists());
    s.apply(&storefront_proof()).await;
    assert!(!s.dir.path().join("themes/active").exists());
    for uri in ["/", "/journal", "/catalogue"] {
        let body = s.html(uri).await;
        for class in [
            "hero-full",
            "cards-media",
            "board-grid",
            "post-feed",
            "tf-footer",
        ] {
            assert!(!body.contains(class), "{uri}: {class}");
        }
        assert!(body.contains("l-box") || body.contains("l-stack"), "{uri}");
    }
}

#[tokio::test]
async fn the_storefront_proof_pages_show_todays_content() {
    let today = site().await;
    today.apply(&overlay().join("pack")).await;
    let mut before = vec![];
    for (t, _) in STOREFRONT_PAGES {
        before.push(today.html(t).await);
    }
    drop(today);
    let data = site().await;
    data.apply(&storefront_proof()).await;
    for ((t, d), html) in STOREFRONT_PAGES.iter().zip(&before) {
        let after = data.html(d).await;
        let mut want = reduce(main_of(html));
        let mut got = reduce(main_of(&after));
        without_media_ids(&mut want);
        without_media_ids(&mut got);
        let used = known_for(STOREFRONT_KNOWN, d, &mut want);
        assert_eq!(
            show(&got),
            show(&want),
            "{t} -> {d} (known differences applied: {used:?})"
        );
    }
}

/// The overlay's posts as `(slug, excerpt)`: the facts both sides read.
fn overlay_excerpts() -> Vec<(String, String)> {
    pack_json(&overlay().join("pack"))["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let first = p["body"].as_str().unwrap().lines().next().unwrap();
            let e = first
                .trim_start_matches("<!--excerpt:")
                .trim_end_matches("-->")
                .trim();
            (p["slug"].as_str().unwrap().to_owned(), e.to_owned())
        })
        .collect()
}

/// The overlay's posts as `(slug, Jalali day)`, as the data page shows them.
fn overlay_days() -> Vec<(String, String)> {
    use karb_core::jalali::{MONTHS, persian_digits, to_jalali};
    pack_json(&overlay().join("pack"))["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let at = p["published_at"].as_str().unwrap();
            let n = |r: std::ops::Range<usize>| at[r].parse::<u32>().unwrap();
            let (y, m, d) = to_jalali(n(0..4) as i32, n(5..7), n(8..10));
            let day = persian_digits(&format!("{d} {} {y}", MONTHS[(m - 1) as usize]));
            (p["slug"].as_str().unwrap().to_owned(), day)
        })
        .collect()
}

/// Today's shop pages write «تماس بگیرید» where a product has no price
/// (after the product's link, heading and name, once the link is moved).
fn no_call_line(items: &mut Vec<Item>) {
    let mut k = 2;
    while k < items.len() {
        if items[k] == Item::Text("تماس بگیرید".to_owned())
            && matches!(&items[k - 2], Item::Link(h) if h.starts_with("/products/"))
        {
            items.remove(k);
        }
        k += 1;
    }
}

/// The text of a `<style>` element inside `<main>`, which the reducer reads.
fn no_style_text(items: &mut Vec<Item>) {
    items.retain(|i| !matches!(i, Item::Text(t) if t.starts_with(".shop-")));
}

/// Today's shop section puts the link around the photo and the name; the
/// data card links the name inside its heading: `Link, Heading` becomes
/// `Heading, Link` for every product link.
// Its type is `Adjust`, which takes the list itself.
#[allow(clippy::ptr_arg)]
fn product_link_inside_heading(items: &mut Vec<Item>) {
    for k in 0..items.len().saturating_sub(1) {
        if let (Item::Link(h), Item::Heading(2 | 3)) = (&items[k], &items[k + 1])
            && h.starts_with("/products/")
        {
            items.swap(k, k + 1);
        }
    }
}

/// Today's card writes «موجود» under the price of a product in stock (shop
/// step 1); the data card has no stock node.
fn no_in_stock_line(items: &mut Vec<Item>) {
    items.retain(|i| *i != Item::Text("موجود".to_owned()));
}

/// The overlay's products by slug, oldest first: the order the pack seeds
/// them in, which both sides list newest first.
fn overlay_products() -> Vec<String> {
    pack_json(&overlay().join("pack"))["seed"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["type"] == "shop_product")
        .map(|r| r["data"]["slug"].as_str().unwrap().to_owned())
        .collect()
}

/// Today's shop pages put the products without a price in a list of their
/// own under the cards, with a heading and a note (shop step 1); the data
/// page keeps one list, newest first. The heading and note go, and each
/// entry moves to its place in that order (before the card of the product
/// seeded just before it), one heading level up. Runs after
/// [`no_call_line`]: an entry is then `Heading, Link, name`.
fn priceless_products_in_place(items: &mut Vec<Item>) {
    let product = |i: &Item| matches!(i, Item::Link(h) if h.starts_with("/products/"));
    let Some(g) = items
        .iter()
        .position(|i| *i == Item::Text("قیمت با تماس".to_owned()))
    else {
        return;
    };
    let Item::Heading(level) = items[g - 1] else {
        panic!("the list of products without a price has no heading");
    };
    // The heading, its text and the note.
    items.drain(g - 1..g + 2);
    let from = g - 1;
    let mut to = from;
    while items.get(to) == Some(&Item::Heading(level + 1)) && items.get(to + 1).is_some_and(product)
    {
        items[to] = Item::Heading(level);
        to += 3;
    }
    assert!(to > from, "no product under «قیمت با تماس»");
    let moved: Vec<Item> = items.drain(from..to).collect();
    let seeded = overlay_products();
    for entry in moved.chunks(3) {
        let Item::Link(href) = &entry[1] else {
            unreachable!()
        };
        let slug = href.trim_start_matches("/products/");
        let at = seeded.iter().position(|s| s == slug).unwrap();
        // The nearest older product that has a card in this list.
        let before = seeded[..at]
            .iter()
            .rev()
            .find_map(|older| {
                let link = Item::Link(format!("/products/{older}"));
                items[..from].iter().position(|i| *i == link)
            })
            .unwrap_or_else(|| panic!("{slug}: no older product is listed before it"));
        items.splice(before - 1..before - 1, entry.iter().cloned());
    }
}

/// Today's /products has a form to search, sort and filter, and a count
/// (shop step 1): its labels, the sort names, the button and the count,
/// from «جست‌وجو» to the first product. A page has no such form.
fn no_finding_form(items: &mut Vec<Item>) {
    let at = items
        .iter()
        .position(|i| *i == Item::Text("جست\u{200c}وجو".to_owned()))
        .unwrap();
    let end = at
        + items[at..]
            .iter()
            .position(|i| matches!(i, Item::Heading(_)))
            .unwrap();
    assert!(
        items[at..end].iter().all(|i| matches!(i, Item::Text(_))),
        "only the form's words stand between «جست‌وجو» and the first product"
    );
    items.drain(at..end);
}

const STOREFRONT_KNOWN: &[Known] = &[
    (
        "/catalogue",
        "the shop page's inline style",
        "the catalogue template carries a <style> element whose rules the reducer reads as text; not content",
        no_style_text,
    ),
    (
        "/catalogue",
        "breadcrumb",
        "the route builds a breadcrumb («محصولات» linking /products); a page has no record path (G11)",
        |items| {
            let at = items
                .iter()
                .position(|i| *i == Item::Link("/products".to_owned()))
                .unwrap();
            assert_eq!(items[at + 1], Item::Text("محصولات".to_owned()));
            items.drain(at..at + 2);
        },
    ),
    (
        "/catalogue",
        "product links",
        "only the name links, inside its heading, not the whole card (G8)",
        product_link_inside_heading,
    ),
    (
        "/catalogue",
        "no price line at price 0",
        "as on the home: no price field, no price node",
        no_call_line,
    ),
    (
        "/catalogue",
        "the finding form",
        "today's /products has a form to search, sort and filter, with a count; a page has none",
        no_finding_form,
    ),
    (
        "/catalogue",
        "no «موجود» line",
        "today's card writes the stock state of a product in stock; the source has no such node",
        no_in_stock_line,
    ),
    (
        "/catalogue",
        "products without a price in place",
        "today's pages list them apart, under «قیمت با تماس»; the data page keeps the one list",
        priceless_products_in_place,
    ),
    (
        "/journal",
        "the package's post feed",
        "the default theme's /blog writes title, day and excerpt; the package's, and the data page, \
         write each post's day first (Jalali on a Persian page, where the package writes the ISO day), \
         its title as a heading, its excerpt and a «ادامه» link (the package's «Read more →»)",
        |items| {
            let (days, excerpts) = (overlay_days(), overlay_excerpts());
            let mut k = 0;
            while k < items.len() {
                let Item::Link(h) = items[k].clone() else {
                    k += 1;
                    continue;
                };
                let Some(slug) = h.strip_prefix("/blog/") else {
                    k += 1;
                    continue;
                };
                let day = &days.iter().find(|(s, _)| s == slug).unwrap().1;
                let e = &excerpts.iter().find(|(s, _)| s == slug).unwrap().1;
                // Link, title, then the same day and excerpt the data page shows.
                let own: Vec<Item> = items.drain(k + 2..k + 4).collect();
                assert_eq!(own, [Item::Text(day.clone()), Item::Text(e.clone())]);
                items.splice(k..k, [Item::Text(day.clone()), Item::Heading(2)]);
                items.splice(
                    k + 4..k + 4,
                    [
                        Item::Text(e.clone()),
                        Item::Link(h.clone()),
                        Item::Text("ادامه".to_owned()),
                    ],
                );
                k += 7;
            }
        },
    ),
    (
        "/",
        "the eyebrow",
        "today's band of prose opens with an h4 (Markdown) under the page's h1; the data band shows it \
         as a marker paragraph, because a heading that skips levels fails axe (heading-order); its \
         letter spacing and upper case are not data yet (G6)",
        |items| {
            let at = items.iter().position(|i| *i == Item::Heading(4)).unwrap();
            items.remove(at);
        },
    ),
    (
        "/",
        "option chips",
        "the package draws a media-* card's body \"a, b||label|href\" as a photo, chips and a link; \
         the default theme prints it raw; the data card is a photo, the options as one line and a link (G7)",
        |items| {
            let mut k = 0;
            while k < items.len() {
                if let Item::Text(t) = &items[k]
                    && t.contains("||")
                {
                    let t = t.replace("&#x2f;", "/");
                    let (opts, link) = t.split_once("||").unwrap();
                    let (label, href) = link.split_once('|').unwrap();
                    let line = opts
                        .split(',')
                        .map(str::trim)
                        .collect::<Vec<_>>()
                        .join(" · ");
                    let title = match &items[k - 1] {
                        Item::Text(x) => x.clone(),
                        _ => panic!("a card title"),
                    };
                    items.splice(
                        k..=k,
                        [
                            Item::Text(line),
                            Item::Link(href.to_owned()),
                            Item::Text(label.to_owned()),
                        ],
                    );
                    items.insert(k - 2, Item::Image("/media/*".to_owned(), title));
                    k += 4;
                }
                k += 1;
            }
        },
    ),
    (
        "/",
        "product links",
        "only the name links, inside its heading, not the whole card (G8)",
        product_link_inside_heading,
    ),
    (
        "/",
        "no price line at price 0",
        "today's section writes «تماس بگیرید» for a product without a price; the source has no \
         price field then and the node is left out (the package shows no price either)",
        no_call_line,
    ),
    (
        "/",
        "no «موجود» line",
        "today's card writes the stock state of a product in stock; the source has no such node",
        no_in_stock_line,
    ),
    (
        "/",
        "products without a price in place",
        "today's pages list them apart, under «قیمت با تماس»; the data page keeps the one list",
        priceless_products_in_place,
    ),
    (
        "/",
        "the shop section's inline style",
        "today's shop section carries a <style> element whose rules the reducer reads as text; not content",
        no_style_text,
    ),
    (
        "/",
        "post cards: excerpt for date",
        "the default theme's post card shows the day; the package's, and the data card, show the excerpt",
        |items| {
            let excerpts = overlay_excerpts();
            for k in 0..items.len().saturating_sub(2) {
                let Item::Link(h) = &items[k] else { continue };
                let Some(slug) = h.strip_prefix("/blog/") else {
                    continue;
                };
                if let Some((_, e)) = excerpts.iter().find(|(s, _)| s == slug) {
                    items[k + 2] = Item::Text(e.clone());
                }
            }
        },
    ),
];

#[tokio::test]
async fn every_fact_on_a_proof_page_comes_from_a_source() {
    let pack = pack_json(&storefront_proof());
    let pages = serde_json::to_string(&pack["pages"]).unwrap();
    let mut facts: Vec<(String, &str)> = vec![];
    for row in pack["seed"].as_array().unwrap() {
        if row["type"] != "shop_product" {
            continue;
        }
        let d = &row["data"];
        facts.push((d["name"].as_str().unwrap().to_owned(), "/catalogue"));
        let rial = d["price_rial"].as_i64().unwrap();
        if rial > 0 {
            let toman = karb_server::plans::toman(rial);
            facts.push((toman, "/catalogue"));
        }
    }
    facts.push(("ناموجود".to_owned(), "/catalogue"));
    for (slug, day) in overlay_days() {
        let post = pack["posts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["slug"] == slug.as_str())
            .unwrap();
        facts.push((post["title"].as_str().unwrap().to_owned(), "/journal"));
        facts.push((day, "/journal"));
    }
    for (_, e) in overlay_excerpts() {
        facts.push((e, "/journal"));
    }
    assert!(facts.len() >= 8 + 7 + 1 + 9, "{facts:?}");
    let s = site().await;
    s.apply(&storefront_proof()).await;
    let mut shown = std::collections::BTreeMap::new();
    for uri in ["/", "/journal", "/catalogue"] {
        shown.insert(uri, s.html(uri).await);
    }
    for (fact, uri) in &facts {
        assert!(
            !pages.contains(fact.as_str()),
            "{fact} is written in the pack's pages"
        );
        assert!(
            main_of(&shown[uri]).contains(fact.as_str()),
            "{fact} is not on {uri}"
        );
    }
}

// ---- Task 5: houshkar.ir at version 2 ------------------------------------------

/// The pages version 2 arranges; the others are the same in both versions.
const HOUSHKAR_PAGES: [&str; 3] = ["/", "/about", "/contact"];

/// Every block of a pack page, at every depth, by id.
fn block_ids(page: &Value) -> Vec<(String, Value)> {
    let mut out = vec![];
    let mut stack: Vec<&Value> = page["doc"]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["blocks"].as_array().unwrap())
        .collect();
    while let Some(b) = stack.pop() {
        out.push((b["id"].as_str().unwrap().to_owned(), b.clone()));
        stack.extend(b["children"].as_array().into_iter().flatten());
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

const HOUSHKAR_KNOWN: &[Known] = &[(
    "/",
    "the FAQ beside the form",
    "version 2 sets the FAQ and the request form side by side in one band, the FAQ first \
     (the form in the wider column); today the form comes before the FAQ",
    |items| {
        let form = items
            .iter()
            .position(|i| *i == Item::Text("نمونهٔ رایگان خودتان را درخواست کنید".to_owned()))
            .unwrap()
            - 1;
        let faq = items
            .iter()
            .position(|i| *i == Item::Text("پرسش‌های متداول".to_owned()))
            .unwrap()
            - 1;
        assert!(form < faq);
        let moved: Vec<Item> = items.drain(faq..).collect();
        items.splice(form..form, moved);
    },
)];

#[tokio::test]
async fn houshkar_v2_keeps_every_text_link_and_form_of_today() {
    let (v1, v2) = (pack_json(&houshkar_v1()), pack_json(&houshkar_v2()));
    assert_eq!(v1["version"], 1);
    assert_eq!(v2["version"], 2);
    for key in ["id", "theme", "site", "chrome", "posts", "plans"] {
        assert_eq!(v1[key], v2[key], "{key}");
    }
    let pages = |v: &Value| -> Vec<Value> { v["pages"].as_array().unwrap().clone() };
    for (a, b) in pages(&v1).iter().zip(&pages(&v2)) {
        assert_eq!(a["slug"], b["slug"]);
        let ids_b = block_ids(b);
        for (id, block) in block_ids(a) {
            let (_, twin) = ids_b
                .iter()
                .find(|(i, _)| *i == id)
                .unwrap_or_else(|| panic!("{}: {id} is gone", a["slug"]));
            assert_eq!(block["props"], twin["props"], "{id}: the same props");
            assert_eq!(block["type"], twin["type"], "{id}");
        }
        if !["home", "about", "contact"].contains(&a["slug"].as_str().unwrap()) {
            assert_eq!(a, b, "{} is unchanged", a["slug"]);
        }
    }
    let today = site().await;
    today.apply(&houshkar_v1()).await;
    let mut before = vec![];
    for uri in HOUSHKAR_PAGES {
        before.push(today.html(uri).await);
    }
    drop(today);
    let data = site().await;
    data.apply(&houshkar_v2()).await;
    for (uri, html) in HOUSHKAR_PAGES.iter().zip(&before) {
        let after = data.html(uri).await;
        assert_ne!(html, &after, "{uri} is arranged differently");
        let mut want = reduce(main_of(html));
        let got = reduce(main_of(&after));
        let used = known_for(HOUSHKAR_KNOWN, uri, &mut want);
        assert_eq!(
            show(&got),
            show(&want),
            "{uri} (known differences applied: {used:?})"
        );
        // Every form posts where it did.
        for (k, _) in html.match_indices("action=\"/f/") {
            let action = &html[k..k + html[k..].find("\" ").unwrap()];
            assert!(after.contains(action), "{uri}: {action}");
        }
    }
}

#[tokio::test]
async fn houshkar_v2_on_a_v1_site_changes_no_page() {
    let s = site().await;
    s.apply(&houshkar_v1()).await;
    let pages_sql = "SELECT data FROM site_page ORDER BY id";
    let rows = s.rows(pages_sql).await;
    let mut html = vec![];
    for uri in HOUSHKAR_PAGES {
        html.push(s.html(uri).await);
    }
    let changes = s.apply(&houshkar_v2()).await;
    assert_eq!(s.rows(pages_sql).await, rows, "no stored page moved");
    // privacy, terms and refund are drafts in both versions (not shown).
    for (uri, before) in HOUSHKAR_PAGES.iter().zip(&html) {
        assert_eq!(&s.html(uri).await, before, "{uri}");
    }
    let added: Vec<&String> = changes.iter().filter(|c| c.starts_with('+')).collect();
    for a in &added {
        assert!(
            a.contains("lib_form_panel") || a.contains("layout"),
            "only the piece and the layout switch are new: {added:?}"
        );
    }
    assert!(
        added.iter().any(|a| a.contains("lib_form_panel")),
        "{changes:?}"
    );
}

#[tokio::test]
async fn houshkar_v2_forms_post_from_the_panel() {
    let s = site().await;
    s.apply(&houshkar_v2()).await;
    let home = s.html("/").await;
    let main = main_of(&home);
    let panel = main.find("id=\"start-panel").expect("the panel");
    let form = main
        .find("action=\"/f/home/start\"")
        .expect("the form keeps its address");
    assert!(panel < form, "the form sits in the panel");
    let (status, body) = s
        .post_form(
            "/f/home/start",
            &[("name", "مریم"), ("phone", "02112345678")],
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let main = main_of(&body);
    let panel = main.find("id=\"start-panel").expect("the panel");
    let error = main
        .find("class=\"field-error\"")
        .unwrap_or_else(|| panic!("the errors: {main}"));
    assert!(panel < error, "the error is shown inside the panel");
    let good = [
        ("name", "مریم"),
        ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
        ("consent", "1"),
        ("website", ""),
    ];
    let (status, _) = s.post_form("/f/home/start", &good).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (status, _) = s.post_form("/f/contact/contact-form", &good).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(s.rows("SELECT data FROM leads_lead").await.len(), 2);
}

#[tokio::test]
async fn houshkar_v2_ships_one_piece_and_pins_it() {
    let s = site().await;
    let plan = s.dry_run(&houshkar_v2()).await;
    assert!(
        plan.iter().any(|l| l == "+ piece lib_form_panel@1"),
        "{plan:?}"
    );
    s.apply(&houshkar_v2()).await;
    let pieces = s
        .rows(
            "SELECT json_extract(data, '$.type') || '@' || json_extract(data, '$.version') \
             FROM site_composition",
        )
        .await;
    assert_eq!(pieces, ["lib_form_panel@1"]);
    let pages = pack_json(&houshkar_v2())["pages"].clone();
    let mut pinned = 0;
    for page in pages.as_array().unwrap() {
        for (_, b) in block_ids(page) {
            if b["type"] == "lib_form_panel" {
                assert_eq!(b["version"], 1);
                pinned += 1;
            }
        }
    }
    assert_eq!(pinned, 2, "the home and Contact");
}

// ---- Task 7: stable renders ----------------------------------------------------

/// `/media/<id>` addresses are new on every upload: written as `/media/*`
/// (also where a style attribute escapes the slashes).
fn media_ids_out(html: &str) -> String {
    let html = html.replace("&#x2f;media&#x2f;", "/media/");
    let mut out = String::with_capacity(html.len());
    let mut rest = html.as_str();
    while let Some(k) = rest.find("/media/") {
        out.push_str(&rest[..k + "/media/".len()]);
        rest = &rest[k + "/media/".len()..];
        let id = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(rest.len());
        out.push('*');
        rest = &rest[id..];
    }
    out.push_str(rest);
    out
}

fn golden(file: &str, body: &str) {
    let path = fixtures().join("golden").join(file);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {}; run with UPDATE_GOLDEN=1", path.display()));
    assert_eq!(
        body, want,
        "{file} changed. Refresh it on purpose only: \
         `UPDATE_GOLDEN=1 cargo test -p karb-server --test proof_site every_proof_page_renders_stable`"
    );
}

/// Status and hash of every proof page (media ids written as `*`).
#[tokio::test]
async fn every_proof_page_renders_stable() {
    let mut lines = vec![];
    for (name, dir, uris) in [
        (
            "storefront",
            storefront_proof(),
            ["/", "/journal", "/catalogue"],
        ),
        ("houshkar", houshkar_v2(), HOUSHKAR_PAGES),
    ] {
        let s = site().await;
        s.apply(&dir).await;
        for uri in uris {
            let (status, body) = s.get(uri).await;
            let hash: String = Sha256::digest(media_ids_out(&body).as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            lines.push(format!("{name}{uri} {} {hash}", status.as_u16()));
        }
    }
    golden("proof.txt", &(lines.join("\n") + "\n"));
}
