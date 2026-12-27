//! Booking switched off and on again on a site that has a booking: what a
//! visitor and the owner see, what stays behind, and what comes back. A
//! demonstration for the founder's "one module that can be disabled with
//! minimal impact" (the observations are printed; run with --nocapture).
#![cfg(feature = "appointments")]

mod booking_common;

use booking_common::*;
use serde_json::{Value, json};

async fn count(t: &T, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

async fn look(t: &T, done: &str, when: &str) -> Value {
    let (page, _, html) = get(t, "/book").await;
    let (done_s, _, _) = get(t, done).await;
    let (ticket_s, _, _) = get(t, &done.replace("/done/", "/ticket/")).await;
    // The owner's day screen of the booking's day, as a person asks it.
    let day = t
        .state
        .commands
        .run(&owner(), "appointment.day", json!({"date": WED}))
        .await
        .map(|_| "answers".to_owned())
        .map_err(|e| e.code().to_owned());
    let seen = json!({
        "when": when,
        "enabled": t.state.modules.is_enabled("appointments"),
        "page /book": page.as_u16(),
        "page shows the service choice": html.contains("name=\"s\""),
        "page shows the closed note": html.contains("class=\"note muted\""),
        "done page": done_s.as_u16(),
        "ticket page": ticket_s.as_u16(),
        "owner day screen": format!("{day:?}"),
        "rows: bookings": count(t, "SELECT COUNT(*) FROM appointments_booking").await,
        "rows: services": count(t, "SELECT COUNT(*) FROM appointments_service").await,
        "run-once jobs of the module": count(t, "SELECT COUNT(*) FROM job_once WHERE module = 'appointments'").await,
        "repeating jobs of the module": count(t, "SELECT COUNT(*) FROM job_state WHERE module = 'appointments'").await,
    });
    println!("{}", serde_json::to_string_pretty(&seen).unwrap());
    seen
}

#[tokio::test]
async fn booking_switched_off_and_on_again() {
    let t = setup(Setup::default()).await;
    let html = day_page(&t).await;
    let token = tokens(main_of(&html))[0].clone();
    let (_, to, body) = hold(&t, &token, MOBILE, &[]).await;
    let done = to.expect(&body);

    let on = look(&t, &done, "on, with one booking").await;
    let set = |enabled: bool| json!({"module": "appointments", "enabled": enabled});
    t.state
        .commands
        .run(&owner(), "modules.set_enabled", set(false))
        .await
        .unwrap();
    let off = look(&t, &done, "switched off").await;
    t.state
        .commands
        .run(&owner(), "modules.set_enabled", set(true))
        .await
        .unwrap();
    let again = look(&t, &done, "switched on again").await;

    // Switching off deletes nothing, and switching on brings back exactly
    // what was there.
    for k in ["rows: bookings", "rows: services"] {
        assert_eq!(off[k], on[k], "{k}");
    }
    let mut back = again.clone();
    back["when"] = on["when"].clone();
    assert_eq!(back, on);
}
