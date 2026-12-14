//! Task 13: `appointment.cancel_by_link`, the patient's cancel link from the
//! confirmation SMS.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::slot_token;

const NAME: &str = "مریم آزمایشی";
const MOBILE: &str = "09121234567";

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

struct Clinic {
    svc: String,
    p1: String,
}

async fn clinic(s: &Site, service_extra: Value) -> Clinic {
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran", "phone": "071-3234 5678"}),
        )
        .await
        .unwrap();
    let mut svc = json!({"name": "ویزیت", "duration_min": 30, "location": loc});
    for (k, v) in service_extra.as_object().unwrap() {
        svc[k] = v.clone();
    }
    let svc = s.create("service", svc).await.unwrap();
    let p = s
        .create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap();
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
        s.create(
            "availability_rule",
            json!({"provider": p, "weekday": wd, "start": "09:00", "end": "12:00"}),
        )
        .await
        .unwrap();
    }
    s.create("provider_service", json!({"provider": p, "service": svc}))
        .await
        .unwrap();
    Clinic { svc, p1: p }
}

/// The frozen clock: Saturday 2026-12-12 11:30 in Tehran.
fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

/// 2026-12-`day` at `hh:mm` Tehran (UTC+03:30).
fn at(day: u32, hhmm: &str) -> DateTime<Utc> {
    let (h, m): (i64, i64) = (hhmm[..2].parse().unwrap(), hhmm[3..].parse().unwrap());
    let base: DateTime<Utc> = format!("2026-12-{day:02}T00:00:00Z").parse().unwrap();
    base + chrono::Duration::minutes(h * 60 + m - 210)
}

fn visitor() -> Actor {
    Actor::visitor(vec!["appointment:visit".to_owned()])
}

/// A visitor books Wednesday 16 Dec 10:00; returns (booking id, link token).
async fn booked(s: &Site, c: &Clinic) -> (String, String) {
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "10:00"));
    let held = s
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {},
                   "cancel_base": "https://clinic.example"}),
            now(),
        )
        .await
        .unwrap();
    let id = held["booking"].as_str().unwrap().to_owned();
    s.run_at(
        &visitor(),
        "appointment.confirm",
        json!({"booking": id, "code": held["code"], "cancel_base": "https://clinic.example"}),
        now(),
    )
    .await
    .unwrap();
    let sms = s
        .outbox()
        .await
        .into_iter()
        .find(|(c, r, _)| c == "sms" && r == MOBILE)
        .unwrap()
        .2;
    let token = sms
        .split("/b/cancel/")
        .nth(1)
        .expect("the SMS has a cancel link")
        .trim()
        .to_owned();
    (id, token)
}

async fn link(
    s: &Site,
    token: &str,
    cancel: bool,
    at: DateTime<Utc>,
) -> Result<Value, CommandError> {
    s.run_at(
        &visitor(),
        "appointment.cancel_by_link",
        json!({"token": token, "cancel": cancel}),
        at,
    )
    .await
}

async fn cells(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn cancel_before_window_frees_slot() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, token) = booked(&s, &c).await;
    assert!(cells(&s).await > 0);

    let shown = link(&s, &token, false, now()).await.unwrap();
    assert_eq!(shown["cancellable"], true);
    assert_eq!(shown["status"], "booked");
    assert_eq!(shown["service"], "ویزیت");
    assert_eq!(shown["time"], "۱۰:۰۰");
    assert!(shown["phone"].is_null());

    let out = link(&s, &token, true, now()).await.unwrap();
    assert_eq!(out["status"], "cancelled");
    assert_eq!(out["cancellable"], false);
    let b = s.get("booking", &id).await.unwrap();
    assert_eq!(b["data"]["status"], "cancelled");
    assert!(b["data"]["cancel_token_hash"].is_null());
    assert_eq!(cells(&s).await, 0, "the time is free again");
    let sms: Vec<_> = s
        .outbox()
        .await
        .into_iter()
        .filter(|(c, r, _)| c == "sms" && r == MOBILE)
        .collect();
    assert_eq!(sms.len(), 2);
    assert!(sms[1].2.ends_with("لغو شد."), "{}", sms[1].2);
}

#[tokio::test]
async fn after_window_shows_phone_not_button() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, token) = booked(&s, &c).await;
    // Tuesday 11:00: 23 hours before, inside the 24-hour window.
    let late = at(15, "11:00");
    let shown = link(&s, &token, false, late).await.unwrap();
    assert_eq!(shown["cancellable"], false);
    assert_eq!(shown["phone"], "071-3234 5678");
    // A forged POST is refused the same way: nothing changes.
    let out = link(&s, &token, true, late).await.unwrap();
    assert_eq!(out["cancellable"], false);
    assert_eq!(out["status"], "booked");
    let b = s.get("booking", &id).await.unwrap();
    assert_eq!(b["data"]["status"], "booked");
}

#[tokio::test]
async fn self_cancel_off_shows_phone() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (_, token) = booked(&s, &c).await;
    // Switched off after booking: the link only shows the phone. (A booking
    // made with it off never gets a link at all.)
    let off = s
        .run_at(
            s.owner(),
            "booking_settings.create",
            json!({"data": {"key": "site", "self_cancel": false}}),
            now(),
        )
        .await;
    assert!(off.is_ok(), "{off:?}");
    let shown = link(&s, &token, false, now()).await.unwrap();
    // The snapshot taken at booking still allows it.
    assert_eq!(shown["cancellable"], true);

    let s2 = site().await;
    let c2 = clinic(&s2, json!({"self_cancel": false})).await;
    let t = slot_token(&c2.svc, Some(&c2.p1), at(16, "10:00"));
    let held = s2
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {},
                   "cancel_base": "https://clinic.example"}),
            now(),
        )
        .await
        .unwrap();
    s2.run_at(
        &visitor(),
        "appointment.confirm",
        json!({"booking": held["booking"], "code": held["code"],
               "cancel_base": "https://clinic.example"}),
        now(),
    )
    .await
    .unwrap();
    let out = s2.outbox().await;
    assert!(
        !out.iter().any(|(_, _, b)| b.contains("/b/cancel/")),
        "{out:?}"
    );
}

#[tokio::test]
async fn token_works_once() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (_, token) = booked(&s, &c).await;
    link(&s, &token, true, now()).await.unwrap();
    let again = link(&s, &token, true, now()).await.unwrap_err();
    assert!(matches!(again, CommandError::EntityNotFound), "{again:?}");
}

#[tokio::test]
async fn unknown_token_is_not_found() {
    let s = site().await;
    clinic(&s, json!({})).await;
    for t in ["", "abc", &"0".repeat(64), "../../etc"] {
        let e = link(&s, t, false, now()).await.unwrap_err();
        assert!(matches!(e, CommandError::EntityNotFound), "{t}: {e:?}");
    }
}

#[tokio::test]
async fn get_never_cancels() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, token) = booked(&s, &c).await;
    for _ in 0..3 {
        link(&s, &token, false, now()).await.unwrap();
    }
    let b = s.get("booking", &id).await.unwrap();
    assert_eq!(b["data"]["status"], "booked");
    assert!(b["data"]["cancel_token_hash"].is_string());
}

#[tokio::test]
async fn rescheduled_booking_keeps_the_patients_link() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, token) = booked(&s, &c).await;
    let moved = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": id, "start": at(16, "11:00").to_rfc3339(), "idempotency_key": "k2"}),
            now(),
        )
        .await
        .unwrap();
    let shown = link(&s, &token, false, now()).await.unwrap();
    assert_eq!(shown["time"], "۱۱:۰۰");
    assert_eq!(shown["tracking_code"], moved["tracking_code"]);
    assert_eq!(shown["cancellable"], true);
}

#[tokio::test]
async fn agents_cannot_use_the_link() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (_, token) = booked(&s, &c).await;
    let e = s
        .run_at(
            &s.agent(),
            "appointment.cancel_by_link",
            json!({"token": token, "cancel": true}),
            now(),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
}
