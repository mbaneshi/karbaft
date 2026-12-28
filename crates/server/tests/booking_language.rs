//! The booking flow in a second language (language layer, slice 4): the
//! block on `/en/book`, the `/en/b/...` steps, the code SMS and the pages
//! after it speak English; the Persian flow is the one in `booking_flow.rs`.

#![cfg(feature = "appointments")]

use axum::http::StatusCode;
use serde_json::{Value, json};

mod booking_common;
use booking_common::*;

async fn run(t: &T, command: &str, input: Value) -> Value {
    t.state
        .commands
        .run(&owner(), command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn page_id(t: &T, slug: &str) -> String {
    sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = ?")
        .bind(slug)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

async fn translate(t: &T, target: (&str, &str), fields: Value) {
    translate_in(t, "en", target, fields).await;
}

async fn translate_in(t: &T, lang: &str, target: (&str, &str), fields: Value) {
    run(
        t,
        "translation.set",
        json!({"target_type": target.0, "target_id": target.1, "lang": lang,
               "fields": fields, "published": true}),
    )
    .await;
}

/// English on, with the site name, chrome, a home page and the `book` page translated.
async fn english(t: &T) {
    run(
        t,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        t,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "کلینیک", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    run(
        t,
        "page.create",
        json!({"data": {"slug": "home", "title": "خانه", "published": true,
            "doc": {"sections": [{"blocks": [{"id": "t1", "type": "text", "props": {"markdown": "سلام"}}]}]}}}),
    )
    .await;
    translate(t, ("settings", "site"), json!({"name": "The Clinic"})).await;
    translate(t, ("settings", "chrome"), json!({})).await;
    let home = page_id(t, "home").await;
    translate(
        t,
        ("page", &home),
        json!({"title": "Home", "block:t1/markdown": "Hello"}),
    )
    .await;
    let book = page_id(t, "book").await;
    translate(
        t,
        ("page", &book),
        json!({"title": "Book", "block:bk/title": "Book an appointment"}),
    )
    .await;
}

#[tokio::test]
async fn the_english_block_and_flow_speak_english() {
    let t = setup(Setup::default()).await;
    english(&t).await;
    let (status, _, page) = get(&t, "/en/book").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains(r#"<html lang="en" dir="ltr">"#), "{page}");
    assert!(page.contains("Choose a service:"), "{page}");
    assert!(
        !page.contains("خدمت را انتخاب کنید"),
        "no Persian prompt left"
    );
    // Persian page unchanged.
    let (_, _, fa) = get(&t, "/book").await;
    assert!(fa.contains("خدمت را انتخاب کنید"));
    // Day page: English prompt, plain times, and the form posts to the English address.
    let (_, _, day) = get(&t, &format!("/en/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    assert!(day.contains(r#"action="/en/b/book/bk/hold""#), "{day}");
    assert!(day.contains("Full name") && day.contains("Mobile"), "{day}");
    assert!(!tokens(&day).is_empty());
    assert!(
        day.contains(">09:00<") || day.contains(">09:30<"),
        "Latin digits: {day}"
    );
}

#[tokio::test]
async fn an_english_booking_ends_on_an_english_page() {
    let t = setup(Setup::default()).await;
    english(&t).await;
    let (_, _, day) = get(&t, &format!("/en/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    let token = tokens(&day)[0].clone();
    let (status, location, body) = post(
        &t,
        "/en/b/book/bk/hold",
        &[
            ("token", &token),
            ("name", "Ada Lovelace"),
            ("mobile", "09123456789"),
            ("s", &t.svc),
            ("p", &t.p1),
            ("d", WED),
            ("website", ""),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let to = location.unwrap();
    assert!(to.starts_with("/en/b/book/bk/done/"), "{to}");
    let (_, _, done) = get(&t, &to).await;
    assert!(done.contains("Your appointment is booked"), "{done}");
    assert!(
        done.contains("Tracking code") && done.contains(r#"<html lang="en" dir="ltr">"#),
        "{done}"
    );
    // The booking remembers its language.
    let lang: Option<String> = sqlx::query_scalar(
        "SELECT lang FROM record_language WHERE target_id IN (SELECT id FROM appointments_booking)",
    )
    .fetch_optional(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(lang.as_deref(), Some("en"));
}

#[tokio::test]
async fn the_code_sms_and_pages_are_english() {
    let t = setup(Setup {
        settings: json!({"sms_code": true}),
        ..Setup::default()
    })
    .await;
    english(&t).await;
    let (_, _, day) = get(&t, &format!("/en/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    let token = tokens(&day)[0].clone();
    let (status, location, body) = post(
        &t,
        "/en/b/book/bk/hold",
        &[
            ("token", &token),
            ("name", "Ada"),
            ("mobile", "09123456789"),
            ("s", &t.svc),
            ("p", &t.p1),
            ("d", WED),
            ("website", ""),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let to = location.unwrap();
    assert!(to.starts_with("/en/b/book/bk/code/"), "{to}");
    let sent = t.sms.sent.lock().unwrap().last().cloned().unwrap();
    assert!(
        sent.1
            .starts_with("Your appointment confirmation code at The Clinic: "),
        "{}",
        sent.1
    );
    let (_, _, code_page) = get(&t, &to).await;
    assert!(
        code_page.contains("Enter the confirmation code"),
        "{code_page}"
    );
    assert!(
        code_page.contains(r#"action="/en/b/book/bk/confirm""#),
        "{code_page}"
    );
    // A wrong code is refused in English; the right one finishes in English.
    let booking = to.rsplit('/').next().unwrap().to_owned();
    let (_, _, wrong) = post(
        &t,
        "/en/b/book/bk/confirm",
        &[("booking", &booking), ("code", "000000")],
    )
    .await;
    assert!(wrong.contains("more times"), "{wrong}");
    let code = t.sms.last_code();
    let (status, location, _) = post(
        &t,
        "/en/b/book/bk/confirm",
        &[("booking", &booking), ("code", &code)],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert!(location.unwrap().starts_with("/en/b/book/bk/done/"));
}

#[tokio::test]
async fn a_language_that_is_not_ready_has_no_booking() {
    let t = setup(Setup::default()).await;
    english(&t).await;
    let (status, _, _) = post(&t, "/ar/b/book/bk/hold", &[("website", "")]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = get(&t, "/xx/b/cancel/abc").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The same clinic as an English-first site: English is the base language and
/// Persian the second one, with the site name, chrome, a home page and the
/// `book` page translated.
async fn persian_second(t: &T) {
    run(
        t,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "en", "enabled": ["fa"]}}),
    )
    .await;
    run(
        t,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "The Clinic", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    run(
        t,
        "page.create",
        json!({"data": {"slug": "home", "title": "Home", "published": true,
            "doc": {"sections": [{"blocks": [{"id": "t1", "type": "text", "props": {"markdown": "Hello"}}]}]}}}),
    )
    .await;
    translate_in(t, "fa", ("settings", "site"), json!({"name": "کلینیک"})).await;
    translate_in(t, "fa", ("settings", "chrome"), json!({})).await;
    let home = page_id(t, "home").await;
    translate_in(
        t,
        "fa",
        ("page", &home),
        json!({"title": "خانه", "block:t1/markdown": "سلام"}),
    )
    .await;
    let book = page_id(t, "book").await;
    translate_in(
        t,
        "fa",
        ("page", &book),
        json!({"title": "نوبت", "block:bk/title": "نوبت بگیرید"}),
    )
    .await;
}

#[tokio::test]
async fn persian_as_a_second_language_books_under_fa() {
    let t = setup(Setup::default()).await;
    persian_second(&t).await;
    let (status, _, page) = get(&t, "/fa/book").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains(r#"<html lang="fa" dir="rtl">"#), "{page}");
    assert!(page.contains("خدمت را انتخاب کنید"), "{page}");
    let (_, _, day) = get(&t, &format!("/fa/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    assert!(day.contains(r#"action="/fa/b/book/bk/hold""#), "{day}");
    let token = tokens(&day)[0].clone();
    let (status, location, body) = post(
        &t,
        "/fa/b/book/bk/hold",
        &[
            ("token", &token),
            ("name", "آدا"),
            ("mobile", "09123456789"),
            ("s", &t.svc),
            ("p", &t.p1),
            ("d", WED),
            ("website", ""),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let to = location.unwrap();
    assert!(to.starts_with("/fa/b/book/bk/done/"), "{to}");
    let (_, _, done) = get(&t, &to).await;
    assert!(done.contains(r#"<html lang="fa" dir="rtl">"#), "{done}");
    // The booking remembers its language.
    let lang: Option<String> = sqlx::query_scalar(
        "SELECT lang FROM record_language WHERE target_id IN (SELECT id FROM appointments_booking)",
    )
    .fetch_optional(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(lang.as_deref(), Some("fa"));
}

#[tokio::test]
async fn the_base_page_of_an_english_first_site_books_at_the_plain_address() {
    let t = setup(Setup::default()).await;
    persian_second(&t).await;
    let (status, _, day) = get(&t, &format!("/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    assert_eq!(status, StatusCode::OK, "{day}");
    assert!(day.contains(r#"<html lang="en" dir="ltr">"#), "{day}");
    assert!(day.contains(r#"action="/b/book/bk/hold""#), "{day}");
    assert!(
        day.contains("Full name") && day.contains("Mobile"),
        "the block speaks the base language: {day}"
    );
}

#[tokio::test]
async fn a_persian_site_has_no_booking_under_fa() {
    let t = setup(Setup::default()).await;
    english(&t).await;
    let (status, _, _) = post(&t, "/fa/b/book/bk/hold", &[("website", "")]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = get(&t, "/fa/b/cancel/abc").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The trial page of choices (docs/operations/ui-engine/booking-choice.md).
#[tokio::test]
async fn a_persian_sites_english_page_of_choices_keeps_the_jalali_month() {
    let t = setup(Setup::default()).await;
    english(&t).await;
    let url = format!("/en/b/book/bk/choose?s={}&p={}", t.svc, t.p1);
    let (status, _, page) = get(&t, &url).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains("Wed 25 Azar"), "{page}");
}
