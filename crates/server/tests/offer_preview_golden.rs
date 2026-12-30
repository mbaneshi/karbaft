//! The offer preview's page, style sheets apart and dates masked, is the one
//! the server drew before the address moved into the `crm` module: the file
//! `golden/offer_preview.html` was written by that program.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, module::Module};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use tower::ServiceExt;

fn modules() -> Vec<Box<dyn Module>> {
    karb_modules::all()
}

struct T {
    app: Router,
    state: AppState,
    _dir: tempfile::TempDir,
}

async fn send(t: &T, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = t.app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

async fn call(t: &T, method: Method, uri: &str, cookie: &str) -> (StatusCode, HeaderMap, String) {
    let mut req = Request::builder().method(method).uri(uri);
    if !cookie.is_empty() {
        req = req.header(header::COOKIE, cookie);
    }
    send(t, req.body(Body::empty()).unwrap()).await
}

async fn post(t: &T, uri: &str, cookie: &str, body: Value) -> (StatusCode, HeaderMap, String) {
    let req = Request::post(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(t, req).await
}

async fn signed_in(t: &T, role: &str) -> String {
    // A run-time password: no secret literal in the source.
    let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
    create_user(&t.state.pool, role, &password, role)
        .await
        .unwrap();
    let body = json!({"username": role, "password": password});
    let (status, headers, _) = post(t, "/v1/auth/login", "", body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn command(t: &T, cookie: &str, name: &str, input: Value) -> (StatusCode, Value) {
    let (status, _, body) = post(t, &format!("/v1/commands/{name}"), cookie, input).await;
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}

/// A business, its deal and a draft offer for it: the offer's id.
async fn draft(t: &T, cookie: &str) -> i64 {
    let make = async |type_: &str, data: Value| {
        let uri = format!("/v1/entities/{type_}");
        let (status, _, body) = post(t, &uri, cookie, json!({ "data": data })).await;
        assert!(status.is_success(), "{type_}: {status} {body}");
        serde_json::from_str::<Value>(&body).unwrap()["id"].clone()
    };
    let business = make(
        "crm_business",
        json!({"name": "آرایشگاه نمونهٔ خیالی", "category": "salon", "phone": "07100000000"}),
    )
    .await;
    let deal = make(
        "crm_opportunity",
        json!({"business": business, "title": "سایت نمونه", "stage": "responded"}),
    )
    .await;
    let input = json!({"opportunity": deal, "what_we_do": "یک سایت خیالی", "included": "صفحهٔ نمونه",
                       "not_included": "عکاسی", "price_rial": 1000, "payment_terms": "نقدی",
                       "valid_days": 14});
    let (status, out) = command(t, cookie, "crm.offer.save", input).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    out["id"].as_i64().unwrap()
}

const MONTHS: &str = "فروردین اردیبهشت خرداد تیر مرداد شهریور مهر آبان آذر دی بهمن اسفند";

/// `html` without its `<style>` blocks (the design's, not the page's) and with
/// every `day month year` of the Jalali calendar written as `تاریخ`.
fn steady(html: &str) -> String {
    let mut page = String::new();
    let mut rest = html;
    while let Some(at) = rest.find("<style") {
        page.push_str(&rest[..at]);
        let end = rest[at..].find("</style>").unwrap() + at + "</style>".len();
        rest = &rest[end..];
    }
    page.push_str(rest);
    let number = |c: char| ('۰'..='۹').contains(&c);
    for month in MONTHS.split(' ') {
        let mut done = String::new();
        let mut left = page.as_str();
        while let Some(at) = left.find(&format!(" {month} ")) {
            let before = left[..at].trim_end_matches(number);
            let after = left[at + month.len() + 2..].trim_start_matches(number);
            if before.len() < at {
                done.push_str(before);
                done.push_str("تاریخ");
                left = after;
            } else {
                let past = at + month.len() + 2;
                done.push_str(&left[..past]);
                left = &left[past..];
            }
        }
        done.push_str(left);
        page = done;
    }
    page
}

#[tokio::test]
async fn the_offer_preview_is_drawn_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules(), Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let id = draft(&t, &admin).await;
    let uri = format!("/v1/offers/{id}/preview");
    let (status, _, html) = call(&t, Method::GET, &uri, &admin).await;
    assert_eq!(status, StatusCode::OK);
    let got = steady(&html);
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/offer_preview.html"
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(file, &got).unwrap();
    }
    assert_eq!(got, std::fs::read_to_string(file).unwrap());
}
