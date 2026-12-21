//! Twins (UI primitives stage 5d, #670): eight blocks have a version 2 that
//! is a piece built from the layout primitives, with the block's own props.
//! A stored block without a version keeps its template for good; a twin
//! shows the same content (text, links, images with alt, heading levels, in
//! order), checked here; its look is judged by the screenshots of
//! `web/dashboard/e2e-site/twins.spec.ts`.
#![cfg(all(feature = "leads", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
    site::blocks::block_def,
    site::composition::piece,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

const TWINS: [&str; 8] = [
    "hero",
    "cards",
    "image_text",
    "services",
    "team",
    "testimonials",
    "actions",
    "before_after",
];

/// A throwaway password made at run time from the process id and the clock.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    password: String,
    _dir: tempfile::TempDir,
}

/// A site with every module, the page builder on.
async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let password = test_password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let t = T {
        app,
        state,
        admin,
        password,
        _dir: dir,
    };
    let layout = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    t.run("settings.update", layout).await;
    t
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn page(&self, slug: &str, doc: Value) -> String {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        let out = self.run("page.create", json!({"data": page})).await;
        out["id"].as_str().unwrap().to_owned()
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

    async fn html(&self, uri: &str) -> String {
        let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let (status, body) = self.send(req).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn stored(&self, id: &str) -> (String, i64) {
        sqlx::query_as("SELECT data, version FROM site_page WHERE id = ?")
            .bind(id)
            .fetch_one(&self.state.pool)
            .await
            .unwrap()
    }
}

// ---- the content reducer ----------------------------------------------------

/// What a visitor or a screen reader gets from a fragment, in order.
#[derive(Debug, Clone, PartialEq)]
enum Item {
    Text(String),
    Link(String),
    Image(String, String),
    Heading(u8),
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_owned())
}

/// The element whose id is `id`, up to its matching end tag.
fn fragment<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html
        .find(&format!(" id=\"{id}\""))
        .unwrap_or_else(|| panic!("no element {id} in {html}"));
    let start = html[..at].rfind('<').unwrap();
    let name: String = html[start + 1..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let (mut depth, mut i) = (0usize, start);
    loop {
        let next_close = html[i..].find(&close).map(|k| k + i).expect("an end tag");
        let next_open = html[i..]
            .find(&open)
            .map(|k| k + i)
            .filter(|o| *o < next_close && matches!(html.as_bytes()[o + open.len()], b' ' | b'>'));
        match next_open {
            Some(o) => {
                depth += 1;
                i = o + open.len();
            }
            None => {
                depth -= 1;
                i = next_close + close.len();
                if depth == 0 {
                    return &html[start..i];
                }
            }
        }
    }
}

/// Visible text runs (whitespace collapsed, empty runs dropped), link
/// targets, images with alt and heading levels, in document order; nothing
/// inside an `svg` or an element with `aria-hidden="true"`.
fn reduce(frag: &str) -> Vec<Item> {
    let mut out = vec![];
    let mut hidden: Option<(String, usize)> = None;
    let mut rest = frag;
    let flush = |text: &str, out: &mut Vec<Item>| {
        let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !t.is_empty() {
            out.push(Item::Text(t));
        }
    };
    while !rest.is_empty() {
        let lt = rest.find('<').unwrap_or(rest.len());
        if hidden.is_none() {
            flush(&rest[..lt], &mut out);
        }
        if lt == rest.len() {
            break;
        }
        let gt = rest[lt..].find('>').unwrap() + lt;
        let tag = &rest[lt + 1..gt];
        rest = &rest[gt + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        if let Some((h, depth)) = &mut hidden {
            if *h == name && !tag.ends_with('/') {
                if closing {
                    *depth -= 1;
                } else {
                    *depth += 1;
                }
            }
            if *depth == 0 {
                hidden = None;
            }
            continue;
        }
        if closing {
            continue;
        }
        if name == "svg" || tag.contains("aria-hidden=\"true\"") {
            if !tag.ends_with('/') {
                hidden = Some((name, 1));
            }
            continue;
        }
        match name.as_str() {
            "a" => out.extend(attr(tag, "href").map(Item::Link)),
            "img" => out.push(Item::Image(
                attr(tag, "src").unwrap_or_default(),
                attr(tag, "alt").unwrap_or_default(),
            )),
            "h1" | "h2" | "h3" | "h4" => out.push(Item::Heading(name[1..].parse().unwrap())),
            _ => {}
        }
    }
    out
}

/// A visible difference between a template and its twin that loses no text,
/// link or image: (type, variant or "*", reason, the change to the
/// template's list that makes the two equal).
type Adjust = fn(&mut Vec<Item>);
const KNOWN_DIFFERENCES: &[(&str, &str, &str, Adjust)] = &[
    (
        "testimonials",
        "*",
        "the template writes «، » before the detail; the twin shows the detail alone",
        |items| {
            for i in items.iter_mut() {
                if let Item::Text(t) = i
                    && let Some(rest) = t.strip_prefix("، ")
                {
                    *t = rest.to_owned();
                }
            }
        },
    ),
    (
        "image_text",
        "image-end",
        "the template keeps the image first in the markup and moves it by CSS; the twin puts it after the text",
        |items| {
            if let Some(k) = items.iter().position(|i| matches!(i, Item::Image(..))) {
                let img = items.remove(k);
                items.push(img);
            }
        },
    ),
];

/// One section per (variant, fixture): the template `t-<n>` beside the twin
/// `w-<n>`, same props and variant. Returns (n, type, variant, root id).
fn pairs(t: &str) -> (Value, Vec<(usize, String, String)>) {
    let p = piece(t, 2).unwrap_or_else(|| panic!("{t}@2 is installed"));
    let mut sections = vec![];
    let mut out = vec![];
    for v in &p.variants {
        for f in &p.fixtures {
            let n = out.len() + 1;
            let block = |id: String, version: Option<u32>| {
                let mut b = json!({"id": id, "type": t, "variant": v.id, "props": f});
                if let Some(v) = version {
                    b["version"] = json!(v);
                }
                b
            };
            sections.push(json!({"blocks": [block(format!("t-{n}"), None), block(format!("w-{n}"), Some(2))]}));
            out.push((n, v.id.clone(), format!("w-{n}-{}", v.body.id)));
        }
    }
    (json!({"sections": sections}), out)
}

#[tokio::test]
async fn every_twin_keeps_its_props_schema() {
    let _t = setup().await;
    for t in TWINS {
        let p = piece(t, 2).unwrap_or_else(|| panic!("{t}@2"));
        let b = block_def(t).unwrap();
        assert_eq!(p.schema, b.schema, "{t}");
        let ids: Vec<&str> = p.variants.iter().map(|v| v.id.as_str()).collect();
        let want: Vec<&str> = b.variants.iter().map(|v| v.id).collect();
        assert_eq!(ids, want, "{t}");
        assert_eq!(&p.fixtures[0], b.fixture(), "{t}");
        assert!(p.slots.is_empty(), "{t}");
    }
}

#[tokio::test]
async fn every_twin_shows_the_same_content() {
    let t = setup().await;
    let mut compared = 0;
    for ty in TWINS {
        let (doc, pairs) = pairs(ty);
        let slug = format!("twins-{}", ty.replace('_', "-"));
        t.page(&slug, doc).await;
        let html = t.html(&format!("/{slug}")).await;
        for (n, variant, root) in pairs {
            let mut want = reduce(fragment(&html, &format!("t-{n}")));
            let got = reduce(fragment(&html, &root));
            for (_, _, _, adjust) in KNOWN_DIFFERENCES
                .iter()
                .filter(|(k, v, _, _)| *k == ty && (*v == "*" || *v == variant))
            {
                adjust(&mut want);
            }
            assert!(!want.is_empty(), "{ty}/{variant} #{n}: nothing to compare");
            assert_eq!(
                got,
                want,
                "{ty}/{variant} #{n}:\ntemplate: {}\ntwin: {}",
                fragment(&html, &format!("t-{n}")),
                fragment(&html, &root)
            );
            compared += 1;
        }
    }
    // Every variant of the eight with every fixture (the block's own first).
    assert!(compared >= 18 * 2, "{compared}");
}

#[tokio::test]
async fn a_stored_block_without_a_version_renders_its_template() {
    let t = setup().await;
    let sections: Vec<Value> = TWINS
        .iter()
        .map(|ty| {
            let b = block_def(ty).unwrap();
            json!({"blocks": [{"id": format!("t-{ty}").replace('_', "-"), "type": ty, "props": b.fixture()}]})
        })
        .collect();
    t.page("templates", json!({"sections": sections})).await;
    let html = t.html("/templates").await;
    assert!(
        html.contains(r#"<div id="t-hero" class="block hero">"#),
        "{html}"
    );
    for ty in TWINS {
        let frag = fragment(&html, &format!("t-{ty}").replace('_', "-"));
        assert!(
            !frag.contains(" l-") && !frag.contains("class=\"block l "),
            "{frag}"
        );
    }
    // Every pack page with twins installed renders as packs.txt says:
    // page_snapshots.rs: every_pack_page_renders_unchanged (this process
    // installs the twins with the catalogue, as every process does).
}

#[tokio::test]
async fn pinning_a_block_to_its_twin_and_back_is_lossless() {
    let t = setup().await;
    // Today's dental pack, frozen before the packs moved to version 2 (stage
    // 5d-2): its hero and cards are templates, as on a site that applied it.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/packs-before-stage5/dental");
    let pack = karb_server::pack::from_path(&dir).unwrap();
    let vars = karb_server::pack::PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
    };
    let pack = karb_server::pack::fill(&pack, &vars).unwrap();
    let home = pack.pages.iter().find(|p| p.slug == "home").unwrap();
    let doc = serde_json::to_value(&home.doc).unwrap();
    let id = t.page("dental", doc).await;
    let (before, v1) = t.stored(&id).await;
    let html1 = t.html("/dental").await;
    let change = |version: i64, to: u32| {
        json!({"page_id": id, "version": version,
               "ops": [{"op": "pin", "id": "hero", "version": to}, {"op": "pin", "id": "why", "version": to}]})
    };
    t.run("page.change", change(v1, 2)).await;
    let (twinned, v2) = t.stored(&id).await;
    assert_ne!(twinned, before);
    let html2 = t.html("/dental").await;
    assert!(html2.contains(r#"id="hero-panel""#), "{html2}");
    t.run("page.change", change(v2, 1)).await;
    let (after, v3) = t.stored(&id).await;
    assert_eq!(
        after, before,
        "the stored page is byte for byte the first one"
    );
    assert_eq!((v2, v3), (v1 + 1, v1 + 2));
    assert_eq!(t.html("/dental").await, html1);
}

#[tokio::test]
async fn a_twin_of_a_missing_version_renders_its_template() {
    let t = setup().await;
    let doc = json!({"sections": [{"blocks": [{"id": "h1", "type": "hero", "props": {"title": "سلام"}}]}]});
    let id = t.page("missing", doc).await;
    let (data, _) = t.stored(&id).await;
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["doc"]["sections"][0]["blocks"][0]["version"] = json!(9);
    sqlx::query("UPDATE site_page SET data = ? WHERE id = ?")
        .bind(data.to_string())
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let html = t.html("/missing").await;
    assert!(
        html.contains(r#"<div id="h1" class="block hero"><h1>سلام</h1>"#),
        "{html}"
    );
}

#[tokio::test]
async fn a_pinned_twin_keeps_its_translation_paths() {
    let t = setup().await;
    t.run(
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    t.run(
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "کلینیک", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    for (group, fields) in [
        ("site", json!({"name": "The Clinic"})),
        ("chrome", json!({})),
    ] {
        t.run(
            "translation.set",
            json!({"target_type": "settings", "target_id": group, "lang": "en",
                   "fields": fields, "published": true}),
        )
        .await;
    }
    // A language is served once the home page, the site and the chrome have
    // a published translation.
    let home = json!({"sections": [{"blocks": [
        {"id": "t1", "type": "text", "props": {"markdown": "خانه"}}]}]});
    let home = t.page("home", home).await;
    t.run(
        "translation.set",
        json!({"target_type": "page", "target_id": home, "lang": "en", "published": true,
               "fields": {"title": "Home", "block:t1/markdown": "Home"}}),
    )
    .await;
    let doc = json!({"sections": [{"blocks": [
        {"id": "h1", "type": "hero", "props": {"title": "سلام", "subtitle": "زیر"}}]}]});
    let id = t.page("hello", doc).await;
    let fields = |data: &str| {
        karb_core::site::translatable::page_fields(&serde_json::from_str(data).unwrap())
    };
    let (before, v1) = t.stored(&id).await;
    let pin =
        json!({"page_id": id, "version": v1, "ops": [{"op": "pin", "id": "h1", "version": 2}]});
    t.run("page.change", pin).await;
    let (after, _) = t.stored(&id).await;
    assert_eq!(fields(&after), fields(&before));
    t.run(
        "translation.set",
        json!({"target_type": "page", "target_id": id, "lang": "en", "published": true,
               "fields": {"title": "Hello", "block:h1/title": "Welcome", "block:h1/subtitle": "Below"}}),
    )
    .await;
    let html = t.html("/en/hello").await;
    assert!(html.contains("Welcome") && html.contains("Below"), "{html}");
    assert!(html.contains(r#"id="h1-title""#), "{html}");
}

#[tokio::test]
async fn no_twin_reads_a_source() {
    let _t = setup().await;
    for ty in TWINS {
        let p = piece(ty, 2).unwrap();
        for v in &p.variants {
            for (_, n) in v.body.walk() {
                let from = n.bind.as_ref().is_some_and(|b| b.get("from").is_some());
                assert!(!from, "{ty}/{}: {} reads a source", v.id, n.id);
                assert!(n.on.is_none(), "{ty}/{}: {} acts", v.id, n.id);
                assert!(
                    !["form", "booking", "posts"].contains(&n.type_.as_str()),
                    "{ty}/{}: {}",
                    v.id,
                    n.type_
                );
            }
        }
    }
}

/// A logged-in session cookie.
async fn cookie(t: &T) -> String {
    let body = json!({"username": "admin", "password": t.password});
    let req = Request::builder()
        .method("POST")
        .uri("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let mut req = req;
    req.extensions_mut()
        .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let c = res.headers()[header::SET_COOKIE].to_str().unwrap();
    c.split(';').next().unwrap().to_owned()
}

#[tokio::test]
async fn the_shipped_route_lists_the_twins() {
    let t = setup().await;
    let path = format!(
        "{}/../core/tests/fixtures/pieces/price_row.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut row: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    row["type"] = json!("lib_twins_route_row");
    t.run("composition.save", json!({"piece": row, "base_version": 0}))
        .await;
    let get = |cookie: Option<String>| {
        let mut req = Request::builder().uri("/v1/compositions/shipped");
        if let Some(c) = cookie {
            req = req.header(header::COOKIE, c);
        }
        req.body(Body::empty()).unwrap()
    };
    let (status, _) = t.send(get(None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body) = t.send(get(Some(cookie(&t).await))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items: Vec<Value> = serde_json::from_str(&body).unwrap();
    let types: Vec<&str> = items.iter().map(|i| i["type"].as_str().unwrap()).collect();
    let mut want = TWINS.to_vec();
    want.sort_unstable();
    assert_eq!(types, want);
    for i in &items {
        let b = block_def(i["type"].as_str().unwrap()).unwrap();
        let variants: Vec<&str> = b.variants.iter().map(|v| v.id).collect();
        assert_eq!(i["version"], 2);
        assert_eq!(i["label"], b.label);
        assert_eq!(i["variants"], json!(variants));
    }
}
