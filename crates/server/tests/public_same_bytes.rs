//! What search engines and visitors get from the public side, kept to the
//! byte: `/robots.txt`, `/sitemap.xml`, `/rss.xml` and the head of a page.
//! Written before any of it moves out of the server, so it says whether a
//! move changed an answer. It asks over HTTP and names nothing that moves.
//!
//! One file for each site under `tests/fixtures/golden/public/`. It holds the
//! status and every header of each answer; the body of a text or XML answer
//! whole; of a page its head without the styles, the trust seal, and the hash
//! of the whole body. A change of the theme changes that hash alone. A move
//! changes nothing here. `UPDATE_GOLDEN=1` writes the files again.
//!
//! Without the `seo` feature the site is the one with `seo` switched off, so
//! that build is held to the same file.

#![cfg(feature = "shop")]

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
    text::Lang,
};
use karb_server::app::{AppState, build_app};
use karb_site::translation;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use tower::ServiceExt;

const AT: &str = "2026-12-01T00:00:00Z";

fn page(title: &str, slug: &str, text: &str) -> Value {
    json!({"slug": slug, "title": title, "published": true, "doc": {"sections": [{"id": "s1",
        "blocks": [{"id": "t1", "type": "text", "props": {"markdown": text}}]}]}})
}

fn product(slug: &str, name: &str) -> Value {
    json!({"slug": slug, "name": name, "price_rial": 1_000_000, "in_stock": true,
           "published": true})
}

/// `(table, id, data, created_at, updated_at)`: the same on every site.
fn records() -> Vec<(
    &'static str,
    &'static str,
    Value,
    &'static str,
    &'static str,
)> {
    let post = |slug: &str, title: &str, at: Value, body: &str, published: bool| {
        json!({"slug": slug, "title": title, "body": body,
               "published": published, "published_at": at})
    };
    let mut draft = page("پیش‌نویس", "draft", "متن");
    draft["published"] = json!(false);
    vec![
        (
            "site_page",
            "g1",
            page("خانه", "home", "سلام **دنیا**"),
            AT,
            "2026-12-02T10:00:00Z",
        ),
        (
            "site_page",
            "g2",
            page("ما & <شما> \"ها\"", "about", "درباره"),
            AT,
            "2026-12-03T10:00:00Z",
        ),
        (
            "site_page",
            "g3",
            page("پنهان", "hidden", "متن"),
            AT,
            "2026-12-04T10:00:00Z",
        ),
        ("site_page", "g4", draft, AT, AT),
        (
            "site_post",
            "p1",
            post(
                "first",
                "اول & <دوم>",
                json!("2026-12-05T08:00:00Z"),
                "<!--excerpt: خلاصه & <کوتاه> -->\nمتن",
                true,
            ),
            AT,
            "2026-12-06T10:00:00Z",
        ),
        (
            "site_post",
            "p2",
            post("second", "روزِ تنها", json!("2026-12-04"), "متن دوم", true),
            AT,
            "2026-12-07T10:00:00Z",
        ),
        (
            "site_post",
            "p3",
            post(
                "future",
                "آینده",
                json!("2126-01-01T00:00:00Z"),
                "متن",
                true,
            ),
            AT,
            AT,
        ),
        (
            "site_post",
            "p4",
            post(
                "quiet",
                "بی‌فهرست",
                json!("2026-12-03T00:00:00Z"),
                "متن",
                true,
            ),
            AT,
            AT,
        ),
        (
            "site_post",
            "p5",
            post("undated", "بی‌تاریخ", Value::Null, "متن", true),
            AT,
            AT,
        ),
        (
            "site_post",
            "p6",
            post("no", "پیش‌نویس", Value::Null, "متن", false),
            AT,
            AT,
        ),
        // What a module lists in the sitemap.
        (
            "shop_shop_product",
            "s1",
            product("lamp", "چراغ & <لامپ>"),
            AT,
            "2026-12-08T10:00:00Z",
        ),
        (
            "shop_shop_product",
            "s2",
            product("quiet", "بی‌فهرست"),
            AT,
            AT,
        ),
        // Written in English: it is in no list of the base language.
        (
            "site_post",
            "p7",
            post(
                "english",
                "In English & more",
                json!("2026-12-02T00:00:00Z"),
                "Text",
                true,
            ),
            AT,
            AT,
        ),
    ]
}

/// The owner's rows of the `seo` module.
fn seo_rows() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "seo_seo_meta",
            "m1",
            json!({"address": "/About/", "title": "ما & <شرکت>",
            "description": "توضیح \"کوتاه\"", "kind": "service"}),
        ),
        (
            "seo_seo_meta",
            "m2",
            json!({"address": "/hidden", "noindex": true}),
        ),
        (
            "seo_seo_meta",
            "m3",
            json!({"address": "/blog/quiet", "noindex": true}),
        ),
        (
            "seo_seo_meta",
            "m4",
            json!({"address": "/blog/second", "canonical": "/about", "image": "abc",
            "jsonld": "{\"@type\":\"Thing\",\"name\":\"</script>\"}"}),
        ),
        (
            "seo_seo_meta",
            "m5",
            json!({"address": "/products", "title": "محصولات ما"}),
        ),
        (
            "seo_seo_meta",
            "m6",
            json!({"address": "/products/quiet", "noindex": true}),
        ),
        (
            "seo_seo_tag",
            "t1",
            json!({"name": "google-site-verification", "content": "abc&123"}),
        ),
        (
            "seo_seo_site",
            "o1",
            json!({"name": "شرکت & پسران", "defaults": true, "phone": "02100000000",
            "logo": "logo1", "profiles": "https://social.example/a", "seal_image": "seal1",
            "seal_link": "https://seal.example/?a=1&b=2"}),
        ),
    ]
}

#[derive(Default)]
struct Kind {
    base: &'static str,
    english: bool,
    sample: bool,
    /// The owner's `seo` rows are there.
    rows: bool,
    /// The `seo` module is switched off.
    off: bool,
}

async fn put(state: &AppState, table: &str, id: &str, data: &Value, created: &str, updated: &str) {
    let sql = format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', ?, ?)"
    );
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data.to_string())
        .bind(created)
        .bind(updated)
        .execute(&state.pool)
        .await;
    done.unwrap();
}

fn owner(state: &AppState) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

async fn run(state: &AppState, command: &str, input: Value) {
    let out = state.commands.run(&owner(state), command, input).await;
    out.unwrap_or_else(|e| panic!("{command}: {e:?}"));
}

/// Every text of the target in English: its base text with `EN ` before it.
async fn translate(state: &AppState, target_type: &str, id: &str) {
    let mut conn = state.pool.acquire().await.unwrap();
    let base = translation::base_fields(&state.settings, &mut conn, target_type, id).await;
    drop(conn);
    let base = base.unwrap().into_iter();
    let fields: serde_json::Map<String, Value> = base
        .map(|(path, text)| (path, json!(format!("EN {text}"))))
        .collect();
    let input = json!({"target_type": target_type, "target_id": id, "lang": Lang::En,
                       "fields": fields, "published": true});
    run(state, "translation.set", input).await;
}

/// The site, written by one start and served by the next, as a real one is.
async fn site(kind: &Kind) -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = || {
        let mut config = Config::minimal(dir.path());
        config.base_url = kind.base.parse().unwrap();
        config
    };
    let (_, state) = build_app(config()).await.unwrap();
    for (table, id, data, created, updated) in records() {
        put(&state, table, id, &data, created, updated).await;
    }
    sqlx::query("INSERT INTO record_language (target_id, lang) VALUES ('p7', 'en')")
        .execute(&state.pool)
        .await
        .unwrap();
    let (mut value, version) = state.settings.get("site").await.unwrap();
    value["name"] = json!("فروشگاه & <دوستان>");
    value["tagline"] = json!("شعار \"ما\"");
    let named = json!({"group": "site", "version": version, "value": value});
    run(&state, "settings.update", named).await;
    if kind.english {
        let on = json!({"group": "languages", "version": 0, "value": {"enabled": ["en"]}});
        run(&state, "settings.update", on).await;
        for (target_type, id) in [
            ("page", "g1"),
            ("page", "g2"),
            ("post", "p1"),
            ("settings", "site"),
            ("settings", "chrome"),
        ] {
            translate(&state, target_type, id).await;
        }
    }
    if kind.rows && cfg!(feature = "seo") {
        for (table, id, data) in seo_rows() {
            put(&state, table, id, &data, AT, AT).await;
        }
    }
    if kind.off && cfg!(feature = "seo") {
        let off = json!({"module": "seo", "enabled": false});
        run(&state, "modules.set_enabled", off).await;
    }
    if kind.sample {
        karb_server::sample_site::mark(dir.path(), "x", AT.parse().unwrap()).unwrap();
    }
    state.pool.close().await;
    let (app, _) = build_app(config()).await.unwrap();
    (app, dir)
}

/// A page's head without what stands between `<style ..>` and `</style>`.
fn head(html: &str) -> String {
    let (mut out, mut rest) = (String::new(), html.split("</head>").next().unwrap_or(""));
    while let Some(at) = rest.find("<style") {
        let end = rest[at..].find("</style>").expect("a style ends");
        out.push_str(&rest[..at]);
        out.push_str("<style/>");
        rest = &rest[at + end + "</style>".len()..];
    }
    out + rest
}

async fn ask(app: &Router, out: &mut String, method: &str, uri: &str, tag: Option<&str>) -> String {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tag) = tag {
        req = req.header(header::IF_NONE_MATCH, tag);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let with = tag.map_or(String::new(), |t| format!(" If-None-Match: {t}"));
    let _ = writeln!(out, "=== {method} {uri}{with}\n{}", res.status().as_u16());
    let mut headers: Vec<String> = res
        .headers()
        .iter()
        .map(|(k, v)| format!("{k}: {}", v.to_str().unwrap()))
        .collect();
    headers.sort();
    let etag = res
        .headers()
        .get(header::ETAG)
        .map(|v| v.to_str().unwrap().to_owned());
    let is = |t: &str| {
        headers
            .iter()
            .any(|h| h.starts_with(&format!("content-type: {t}")))
    };
    let is_page = is("text/html");
    let _ = writeln!(out, "{}", headers.join("\n"));
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(body.to_vec()).unwrap();
    if is_page {
        let hash: String = Sha256::digest(&body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let seal = body
            .find("<div class=\"trust-seal\">")
            .map_or("", |at| &body[at..]);
        let _ = writeln!(out, "\n{}\n[seal] {seal}\n[whole] {hash}\n", head(&body));
    } else {
        let _ = writeln!(out, "\n{body}\n[end]\n");
    }
    etag.unwrap_or_default()
}

async fn held(name: &str, kind: Kind) {
    let (app, _dir) = site(&kind).await;
    let mut out = String::new();
    for uri in ["/robots.txt", "/sitemap.xml", "/rss.xml"] {
        for method in ["GET", "HEAD", "POST"] {
            ask(&app, &mut out, method, uri, None).await;
        }
    }
    let tag = ask(&app, &mut String::new(), "GET", "/rss.xml", None).await;
    for held in [&tag, &format!("W/{tag}"), "*", "\"another\"", ""] {
        ask(&app, &mut out, "GET", "/rss.xml", Some(held)).await;
    }
    let mut pages = vec![
        "/",
        "/about",
        "/about?from=x",
        "/hidden",
        "/draft",
        "/missing",
        "/blog",
        "/blog/first",
        "/blog/second",
        "/blog/quiet",
        "/blog/future",
        "/blog/english",
        "/blog/none",
        "/products",
        "/products/lamp",
        "/products/quiet",
    ];
    if kind.english {
        pages.extend([
            "/en",
            "/en/about",
            "/en/hidden",
            "/en/blog",
            "/en/blog/first",
            "/en/blog/english",
            "/en/missing",
            "/en/rss.xml",
        ]);
    }
    for uri in pages {
        ask(&app, &mut out, "GET", uri, None).await;
    }
    ask(&app, &mut out, "HEAD", "/about", None).await;
    let path = format!(
        "{}/tests/fixtures/golden/public/{name}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &out).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    // The first answer that differs, not two files of them.
    for (is, was) in out.split("\n=== ").zip(want.split("\n=== ")) {
        assert_eq!(is, was, "{name}: an answer of the public side changed");
    }
    assert_eq!(out.len(), want.len(), "{name}: an answer came or went");
}

const BASE: &str = "https://shop.example/";

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_persian_site() {
    held(
        "persian",
        Kind {
            base: BASE,
            ..Kind::default()
        },
    )
    .await;
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_site_whose_owner_uses_seo() {
    held(
        "seo",
        Kind {
            base: BASE,
            rows: true,
            ..Kind::default()
        },
    )
    .await;
}

/// Also what a build without the module answers.
#[tokio::test]
async fn a_site_with_seo_switched_off() {
    held(
        "seo_off",
        Kind {
            base: BASE,
            rows: true,
            off: true,
            ..Kind::default()
        },
    )
    .await;
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_site_in_two_languages() {
    held(
        "two_languages",
        Kind {
            base: BASE,
            rows: true,
            english: true,
            ..Kind::default()
        },
    )
    .await;
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_sample_site() {
    held(
        "sample",
        Kind {
            base: BASE,
            rows: true,
            sample: true,
            ..Kind::default()
        },
    )
    .await;
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_site_under_a_folder() {
    held(
        "folder",
        Kind {
            base: "https://host.example/shop/",
            rows: true,
            ..Kind::default()
        },
    )
    .await;
}
