//! What the visitor numbers say of made-up visits, kept to the byte: every
//! report of the dashboard, the answers to the beacon, the rows on disk, and
//! the links of a page that was opened with a word (`?from=search`). Written
//! before any of it moves out of the server, so it says whether a move changed
//! a number. It asks over HTTP, reads the tables by name, and names nothing
//! that moves.
//!
//! The site is started twice on one folder: the second start closes the
//! sessions the first left open, as after an upgrade.
//!
//! `tests/fixtures/golden/visits.txt` holds it. A day is written as its
//! distance from today (`{today-3}`), a time as `{time}`, and the two random
//! names of a session are left out. `UPDATE_GOLDEN=1` writes the file again.

use axum::{
    Router,
    body::Body,
    http::{Method, Request, header},
};
use chrono::{Duration, NaiveDate, Utc};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use sqlx::{Column, Row, SqlitePool};
use std::fmt::Write;
use tower::ServiceExt;

const PHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
const ANDROID: &str = "Mozilla/5.0 (Linux; Android 14; SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/25.0 Chrome/121.0 Mobile Safari/537.36";
const EDGE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36 Edg/126.0";
const FIREFOX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0";
const BOT: &str = "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)";

fn today() -> NaiveDate {
    let tehran = chrono::FixedOffset::east_opt(12_600).unwrap();
    Utc::now().with_timezone(&tehran).date_naive()
}

/// `text` with every day as its distance from today and every time as `{time}`.
fn timeless(text: &str, today: NaiveDate) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let day = rest
            .get(..10)
            .filter(|d| d.starts_with(|c: char| c.is_ascii_digit()))
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        let Some(day) = day else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };
        rest = &rest[10..];
        if rest.starts_with('T') {
            let end = rest.find('Z').expect("a time ends in Z") + 1;
            rest = &rest[end..];
            out.push_str("{time}");
        } else {
            let _ = match (today - day).num_days() {
                0 => write!(out, "{{today}}"),
                n => write!(out, "{{today-{n}}}"),
            };
        }
    }
    out
}

/// One request; its status and body are written, or only what `show` takes of
/// the body.
async fn ask(
    app: &Router,
    out: &mut String,
    (method, uri): (Method, &str),
    headers: &[(&str, &str)],
    body: &str,
    show: fn(&str) -> String,
) {
    let mut req = Request::builder().method(method.clone()).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let req = req.body(Body::from(body.to_owned())).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let got = res.into_body().collect().await.unwrap().to_bytes();
    let got = show(&String::from_utf8_lossy(&got));
    let shown: String = uri.chars().take(120).collect();
    let _ = writeln!(out, "=== {method} {shown}\n{status}\n{got}");
}

fn whole(body: &str) -> String {
    body.to_owned()
}

fn nothing(_: &str) -> String {
    String::new()
}

/// Every link, form and hidden field of a page, one a line.
fn links(html: &str) -> String {
    let tags = html.split('<').filter_map(|t| t.split_once('>'));
    let tags = tags.map(|(tag, _)| tag).filter(|t| {
        t.starts_with("a ") || t.starts_with("form") || t.starts_with("input type=\"hidden\"")
    });
    tags.map(|t| format!("<{t}>\n")).collect()
}

fn page(slug: &str, text: &str) -> Value {
    json!({"slug": slug, "title": slug, "published": true, "doc": {"sections": [{"id": "s1",
        "blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": text}},
            {"id": "f1", "type": "form", "props": {"target": "lead"}}]}]}})
}

async fn run(state: &AppState, sql: &str) {
    let done = sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()));
    done.execute(&state.pool).await.unwrap();
}

/// Pages, and the numbers of days gone by.
async fn write_the_site(state: &AppState, today: NaiveDate) {
    let text = "[a](/about) [b](/about?x=1#y) [c](/blog?from=site) [d](//other.example/) \
                [e](https://other.example/z) [f](/media/abc) [g](#here)";
    for (id, slug) in [("g1", "home"), ("g2", "about"), ("g3", "long")] {
        sqlx::query(
            "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z')",
        )
        .bind(id)
        .bind(page(slug, text).to_string())
        .execute(&state.pool)
        .await
        .unwrap();
    }
    for (ago, n) in [(1, 3), (2, 5), (3, 2), (8, 4)] {
        let d = today - Duration::days(ago);
        for sql in [
            format!(
                "pageview_daily (day, path, referrer_host, views) VALUES \
                 ('{d}', '/', '', {n}), ('{d}', '/old', 'google.com', 2)"
            ),
            format!("visit_daily VALUES ('{d}', {n}, {n}, 1, {n}0)"),
            format!(
                "visit_daily_page VALUES ('{d}', '/', {n}, {n}, 45, 2, 1, 1), \
                 ('{d}', '/old', 2, 1, 7, 1, 1, 0)"
            ),
            format!(
                "visit_daily_source VALUES ('{d}', '', 'direct', {n}, {n}), \
                 ('{d}', 'google.com', 'search', 2, 1), ('{d}', 'odd.example', 'unheard', 1, 1)"
            ),
            format!("visit_daily_dim VALUES ('{d}', 'device', 'phone', {n}, 1)"),
            format!(
                "visit_daily_place VALUES ('{d}', 'IR', 'IR-23', 'تهران', {n}, 1), \
                 ('{d}', '', '', '', 1, 1)"
            ),
            format!(
                "visit_daily_click VALUES ('{d}', '/', 'link', '/old', {n}), \
                 ('{d}', '/', 'unheard', 'x', 9)"
            ),
            format!("visit_daily_flow VALUES ('{d}', '[\"/\",\"/old\"]', {n})"),
        ] {
            run(state, &format!("INSERT INTO {sql}")).await;
        }
    }
}

/// The visits of one day.
async fn visits(app: &Router, out: &mut String) {
    let get = |uri| (Method::GET, uri);
    let from = |ip, ua| [("x-forwarded-for", ip), ("user-agent", ua)];
    let long = format!("/about?{}", "q".repeat(300));
    for (uri, ip, ua, more) in [
        (
            "/",
            "2.57.3.1",
            PHONE,
            &[("referer", "https://www.google.com/search?q=x")][..],
        ),
        (
            "/about",
            "2.57.3.1",
            PHONE,
            &[
                ("referer", "https://site.example/"),
                ("host", "site.example"),
            ],
        ),
        ("/", "2.57.3.1", PHONE, &[]),
        (
            "/",
            "2.182.214.10",
            ANDROID,
            &[("referer", "https://t.me/c/1")],
        ),
        (
            "/about",
            "2.182.214.10",
            ANDROID,
            &[("referer", "http://localhost/")],
        ),
        (
            "/",
            "8.8.8.8",
            EDGE,
            &[("referer", "http://news.example:81/a")],
        ),
        ("/blog", "8.8.8.8", EDGE, &[]),
        ("/about?from=search", "2001:db8:1:2::1", FIREFOX, &[]),
        (
            "/about",
            "2001:db8:1:2::2",
            FIREFOX,
            &[("referer", "nonsense")],
        ),
        (&long, "10.0.0.9", FIREFOX, &[]),
        ("/", "2.57.3.7", FIREFOX, &[("dnt", "1")]),
        ("/", "2.57.3.8", FIREFOX, &[("sec-gpc", "1")]),
        ("/", "2.57.3.9", BOT, &[]),
        ("/missing", "2.57.3.1", PHONE, &[]),
        ("/robots.txt", "2.57.3.1", PHONE, &[]),
        ("/about/", "2.57.3.1", PHONE, &[]),
    ] {
        let headers = [&from(ip, ua)[..], more].concat();
        ask(app, out, get(uri), &headers, "", nothing).await;
    }
    let no_agent = [("x-forwarded-for", "2.57.3.20")];
    ask(app, out, get("/"), &no_agent, "", nothing).await;
    let phone = from("2.57.3.1", PHONE);
    ask(app, out, (Method::HEAD, "/"), &phone, "", nothing).await;
}

/// Beacons, good ones and refused ones.
async fn beacons(app: &Router, out: &mut String) {
    let long = format!(r#"{{"p":"/{}","s":1}}"#, "p".repeat(300));
    let many = format!(
        r#"{{"p":"/","s":1,"c":[{}]}}"#,
        (10..40)
            .map(|n| format!(r#"["b","{n}"]"#))
            .collect::<Vec<_>>()
            .join(",")
    );
    let big = format!(r#"{{"p":"/","s":1,"x":"{}"}}"#, "x".repeat(3000));
    let same = ("sec-fetch-site", "same-origin");
    for (ip, ua, more, body) in [
        (
            "2.57.3.1",
            PHONE,
            &[same][..],
            r#"{"p":"/","s":12.9,"f":1,"w":390,"c":[["l","/about?x=1"],["b","  تماس\n با ما "],["t","call"],["x","no"],["l","t.me"],["b",""]]}"#,
        ),
        ("2.57.3.1", PHONE, &[], r#"{"p":"/","s":40}"#),
        (
            "2.182.214.10",
            ANDROID,
            &[("origin", "https://site.example"), ("host", "site.example")],
            r#"{"p":"/about/","s":700,"f":true,"w":800}"#,
        ),
        (
            "8.8.8.8",
            EDGE,
            &[],
            r#"{"p":"/blog#a","s":99999999,"f":1,"w":1400}"#,
        ),
        (
            "8.8.8.8",
            EDGE,
            &[],
            r#"{"p":"/orders/S3CRET","s":5,"f":1,"c":[["l","/en/checkout/S3CRET/a"],["l","/b/cancel/S3CRET"]]}"#,
        ),
        (
            "8.8.8.8",
            EDGE,
            &[],
            r#"{"p":"/en/proposal/S3CRET","s":5,"f":0}"#,
        ),
        ("10.0.0.9", FIREFOX, &[], &long),
        ("10.0.0.9", FIREFOX, &[], &many),
        ("10.0.0.9", FIREFOX, &[], &big),
        (
            "2.57.3.7",
            FIREFOX,
            &[("dnt", "1")],
            r#"{"p":"/","s":9,"f":1,"w":100}"#,
        ),
        ("2.57.3.9", BOT, &[], r#"{"p":"/","s":9,"f":1}"#),
        (
            "2.57.3.99",
            FIREFOX,
            &[],
            r#"{"p":"/about","s":3,"f":1,"w":500}"#,
        ),
        (
            "2.57.3.1",
            PHONE,
            &[("sec-fetch-site", "cross-site")],
            r#"{"p":"/","s":1}"#,
        ),
        (
            "2.57.3.1",
            PHONE,
            &[("origin", "https://evil.example"), ("host", "site.example")],
            r#"{"p":"/","s":1}"#,
        ),
        ("2.57.3.1", PHONE, &[], "not json"),
        ("2.57.3.1", PHONE, &[], r#"{"p":"http://x/","s":1}"#),
        ("2.57.3.1", PHONE, &[], r#"{"p":"/","s":-1}"#),
    ] {
        let client = [("x-forwarded-for", ip), ("user-agent", ua)];
        let headers = [&client[..], more].concat();
        let _ = writeln!(out, "beacon {}", body.chars().take(60).collect::<String>());
        ask(app, out, (Method::POST, "/a/e"), &headers, body, whole).await;
    }
}

async fn reports(app: &Router, out: &mut String, cookie: &str, today: NaiveDate) {
    let ago = |n| today - Duration::days(n);
    let mut asked = vec!["/v1/bazdid/live".to_owned()];
    for days in ["", "?days=7", "?days=90", "?days=8", "?days=x"] {
        asked.push(format!("/v1/analytics{days}"));
    }
    for name in [
        "overview", "pages", "sources", "devices", "places", "clicks", "paths",
    ] {
        for range in [
            format!("?from={today}&to={today}"),
            format!("?from={}&to={today}&compare=true", ago(3)),
            format!("?from={}&to={today}&limit=1", ago(9)),
            format!("?from={}&to={}", ago(400), ago(390)),
        ] {
            asked.push(format!("/v1/bazdid/{name}{range}"));
        }
    }
    for wrong in [
        String::new(),
        format!("?from={today}&to={}", ago(1)),
        format!("?from={}&to={today}", ago(366)),
        format!("?from={today}&to={today}&limit=0"),
        format!("?from={today}&to={today}&limit=201"),
        format!("?from=yesterday&to={today}"),
    ] {
        asked.push(format!("/v1/bazdid/pages{wrong}"));
    }
    for uri in &asked {
        let who = [("cookie", cookie)];
        ask(app, out, (Method::GET, uri), &who, "", whole).await;
    }
    for uri in ["/v1/bazdid/live", "/v1/analytics"] {
        ask(app, out, (Method::GET, uri), &[], "", whole).await;
    }
}

/// The rows of every table of the numbers, without a session's random names.
async fn rows(pool: &SqlitePool, out: &mut String) {
    for table in [
        "pageview_daily",
        "visit_daily",
        "visit_daily_page",
        "visit_daily_source",
        "visit_daily_dim",
        "visit_daily_place",
        "visit_daily_click",
        "visit_daily_flow",
        "visit_session",
    ] {
        let _ = writeln!(out, "=== table {table}");
        let sql = format!("SELECT * FROM {table}");
        let all = sqlx::query(sqlx::AssertSqlSafe(sql)).fetch_all(pool);
        let mut lines: Vec<String> = Vec::new();
        for row in all.await.unwrap() {
            let cells = row.columns().iter().enumerate().map(|(i, c)| {
                let cell = row.try_get::<String, _>(i);
                let cell = cell.or_else(|_| row.try_get::<i64, _>(i).map(|n| n.to_string()));
                match c.name() {
                    "id" | "key" if table == "visit_session" => "*".to_owned(),
                    _ => cell.unwrap(),
                }
            });
            lines.push(cells.collect::<Vec<_>>().join(" | "));
        }
        lines.sort();
        let _ = writeln!(out, "{}\n", lines.join("\n"));
    }
}

async fn login(app: &Router) -> String {
    let who = json!({"username": "admin", "password": "pw-123456"});
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(who.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn one_day(today: NaiveDate) -> String {
    let dir = tempfile::tempdir().unwrap();
    let config = || {
        let mut config = Config::minimal(dir.path());
        config.trust_proxy = true;
        config
    };
    let mut out = String::new();
    let (app, state) = build_app(config()).await.unwrap();
    let made = create_user(&state.pool, "admin", "pw-123456", "admin").await;
    made.unwrap();
    write_the_site(&state, today).await;
    let cookie = login(&app).await;

    let _ = writeln!(out, "##### the word a link carried");
    // A program that says it is one: these views are not counted.
    let bot = [("user-agent", BOT)];
    for uri in [
        "/?from=search",
        "/about?x=1&from=message",
        "/?from=made-up",
        "/?from=",
        "/about",
        "/missing?from=site",
    ] {
        ask(&app, &mut out, (Method::GET, uri), &bot, "", links).await;
    }
    let _ = writeln!(out, "##### nobody was here today");
    reports(&app, &mut out, &cookie, today).await;
    let _ = writeln!(out, "##### the visits");
    visits(&app, &mut out).await;
    beacons(&app, &mut out).await;
    reports(&app, &mut out, &cookie, today).await;
    rows(&state.pool, &mut out).await;
    state.pool.close().await;

    let _ = writeln!(out, "##### the next start");
    let (app, state) = build_app(config()).await.unwrap();
    let cookie = login(&app).await;
    reports(&app, &mut out, &cookie, today).await;
    rows(&state.pool, &mut out).await;
    timeless(&out, today)
}

#[tokio::test]
async fn made_up_visits_give_the_same_numbers() {
    // Midnight in Tehran while it runs would part the visits: once more then.
    let mut day = today();
    let mut out = one_day(day).await;
    if today() != day {
        day = today();
        out = one_day(day).await;
    }
    assert!(!out.contains("S3CRET\n"));
    let path = format!(
        "{}/tests/fixtures/golden/visits.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &out).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    for (is, was) in out.split("\n=== ").zip(want.split("\n=== ")) {
        assert_eq!(is, was, "a number or an answer changed");
    }
    assert_eq!(out.len(), want.len(), "an answer came or went");
}
