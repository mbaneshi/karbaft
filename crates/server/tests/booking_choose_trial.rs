//! The trial page for choosing a day and an hour
//! (docs/operations/ui-engine/booking-choice.md). Made-up data only.
#![cfg(feature = "appointments")]

mod booking_common;

use axum::http::StatusCode;
use booking_common::*;

fn url(t: &T, rest: &str) -> String {
    format!("/b/book/bk/choose?s={}&p={}{rest}", t.svc, t.p1)
}

#[tokio::test]
async fn days_are_choices_and_a_closed_day_cannot_be_chosen() {
    let t = setup(Setup::default()).await;
    let (s, _, html) = get(&t, &url(&t, "")).await;
    assert_eq!(s, StatusCode::OK);
    let main = main_of(&html);
    assert!(
        main.contains(&format!(r#"name="d" value="{WED}""#)),
        "{main}"
    );
    assert!(
        main.contains(r#"name="d" value="2026-12-18" disabled"#),
        "{main}"
    );
    assert!(main.contains("چهارشنبه ۲۵ آذر"), "{main}");
    assert!(!main.contains(r#"name="token""#), "no hours before a day");
}

#[tokio::test]
async fn the_hour_is_sent_to_todays_hold_and_a_taken_one_says_so() {
    let t = setup(Setup::default()).await;
    let (_, _, html) = get(&t, &url(&t, &format!("&d={WED}"))).await;
    let main = main_of(&html);
    assert!(main.contains(r#"action="/b/book/bk/hold""#), "{main}");
    assert_eq!(
        main.matches(r#"type="radio" name="token""#).count(),
        6,
        "{main}"
    );
    let token = main
        .split(r#"name="token" value=""#)
        .nth(1)
        .and_then(|x| x.split('"').next())
        .unwrap()
        .to_owned();
    // Someone else takes the hour between showing and sending.
    let (s, _, _) = hold(&t, &token, "09121111111", &[]).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (s, _, html) = hold(&t, &token, "09127654321", &[]).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(html.contains("این زمان همین حالا گرفته شد"), "{html}");
    assert_eq!(booking_rows(&t).await.len(), 1);
    let (_, _, html) = get(&t, &url(&t, &format!("&d={WED}"))).await;
    assert_eq!(
        main_of(&html)
            .matches(r#"type="radio" name="token""#)
            .count(),
        5
    );
}

#[tokio::test]
async fn choices_made_for_another_service_are_dropped() {
    let t = setup(Setup::default()).await;
    let (_, _, html) = get(&t, &url(&t, &format!("&d={WED}&of=another"))).await;
    let main = main_of(&html);
    assert!(!main.contains(r#"name="token""#), "{main}");
    assert!(!main.contains(r#"name="d""#), "{main}");
}

#[tokio::test]
async fn a_block_fixed_to_one_service_keeps_the_person_and_the_day() {
    let t = setup(Setup {
        fixed: true,
        ..Setup::default()
    })
    .await;
    let rest = format!("/b/book/bk/choose?of={}&p={}&d={WED}", t.svc, t.p1);
    let (_, _, html) = get(&t, &rest).await;
    let main = main_of(&html);
    assert!(!main.contains(r#"type="radio" name="s""#), "{main}");
    assert_eq!(
        main.matches(r#"type="radio" name="token""#).count(),
        6,
        "{main}"
    );
}

#[tokio::test]
async fn a_site_without_appointments_shows_nothing() {
    let t = setup(Setup::default()).await;
    t.state
        .commands
        .run(
            &owner(),
            "modules.set_enabled",
            serde_json::json!({"module": "appointments", "enabled": false}),
        )
        .await
        .unwrap();
    let (s, _, html) = get(&t, &url(&t, "")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert!(!main_of(&html).contains(r#"type="radio""#));
}
