//! Task 12: the patient's SMS (booked, pending, reminder, reschedule,
//! cancel), the owner alert, and `appointment.run_due`. Everything goes
//! through the outbox; nothing is sent in a test.

use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, Value, json, sqlx};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::slot_token;

const NAME: &str = "مریم آزمایشی";
const MOBILE: &str = "09121234567";
const OWNER_SMS: &str = "09130000000";
const OWNER_CHAT: &str = "chat-1";

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

struct Clinic {
    svc: String,
    p1: String,
}

/// One location, a 30-minute service «ویزیت», one doctor «دکتر الف» open
/// 09:00–12:00 every day but Friday.
async fn clinic(s: &Site) -> Clinic {
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
        )
        .await
        .unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
        )
        .await
        .unwrap();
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

async fn settings(s: &Site, extra: Value) {
    let mut d = json!({"key": "site"});
    for (k, v) in extra.as_object().unwrap() {
        d[k] = v.clone();
    }
    s.create("booking_settings", d).await.unwrap();
}

/// The owner has a linked Bale chat and an SMS number.
async fn owner_channels(s: &Site) {
    let value = json!({ "bale_chat_id": OWNER_CHAT, "sms_phone": OWNER_SMS }).to_string();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('notify', ?, 1, 'system', '2026-01-01T00:00:00.000Z')
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(value)
    .execute(s.pool())
    .await
    .unwrap();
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

fn system() -> Actor {
    Actor {
        perms: vec!["appointment:system".into()],
        ..Actor::system()
    }
}

/// A visitor books Wednesday 16 Dec 10:00 at `when` (SMS code on: hold,
/// then confirm). Returns the booking id and its tracking code.
async fn book_as_visitor(s: &Site, c: &Clinic, when: DateTime<Utc>) -> (String, String) {
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "10:00"));
    let held = s
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {},
                   "cancel_base": "https://clinic.example"}),
            when,
        )
        .await
        .unwrap();
    let id = held["booking"].as_str().unwrap().to_owned();
    let out = s
        .run_at(
            &visitor(),
            "appointment.confirm",
            json!({"booking": id, "code": held["code"], "cancel_base": "https://clinic.example"}),
            when,
        )
        .await
        .unwrap();
    (id, out["tracking_code"].as_str().unwrap().to_owned())
}

async fn run_due(s: &Site, when: DateTime<Utc>) -> Value {
    s.run_at(&system(), "appointment.run_due", json!({}), when)
        .await
        .unwrap()
}

fn to<'a>(out: &'a [(String, String, String)], channel: &str, who: &str) -> Vec<&'a str> {
    out.iter()
        .filter(|(c, r, _)| c == channel && r == who)
        .map(|(_, _, b)| b.as_str())
        .collect()
}

#[tokio::test]
async fn booking_queues_patient_sms_and_owner_alert() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    let (_, code) = book_as_visitor(&s, &c, now()).await;
    let out = s.outbox().await;

    let patient = to(&out, "sms", MOBILE);
    assert_eq!(patient.len(), 1, "{out:?}");
    let body = patient[0];
    assert!(body.starts_with("نوبت شما ثبت شد: ویزیت، "), "{body}");
    assert!(body.contains("ساعت ۱۰:۰۰"), "{body}");
    assert!(body.contains(&format!("کد پیگیری: {code}")), "{body}");
    assert!(
        body.contains("\nلغو: https://clinic.example/b/cancel/"),
        "{body}"
    );

    let bale = to(&out, "bale", OWNER_CHAT);
    assert_eq!(bale.len(), 1, "{out:?}");
    assert!(bale[0].starts_with("نوبت تازه: ویزیت، "), "{}", bale[0]);
    assert!(bale[0].ends_with("، دکتر الف"), "{}", bale[0]);
    // The owner alert names no patient.
    assert!(!bale[0].contains(NAME) && !bale[0].contains(MOBILE));
    assert_eq!(to(&out, "sms", OWNER_SMS), bale);
}

#[tokio::test]
async fn pending_approval_sends_the_pending_text() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let (_, code) = book_as_visitor(&s, &c, now()).await;
    let out = s.outbox().await;
    assert_eq!(
        to(&out, "sms", MOBILE),
        vec![
            format!("درخواست نوبت شما ثبت شد و پس از تأیید مطب خبر می‌دهیم. کد پیگیری: {code}")
                .as_str()
        ]
    );
}

#[tokio::test]
async fn owner_alert_switch_bale_only() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    settings(&s, json!({"owner_alert": "bale"})).await;
    book_as_visitor(&s, &c, now()).await;
    let out = s.outbox().await;
    assert_eq!(to(&out, "bale", OWNER_CHAT).len(), 1, "{out:?}");
    assert!(to(&out, "sms", OWNER_SMS).is_empty(), "{out:?}");
    assert_eq!(to(&out, "sms", MOBILE).len(), 1, "{out:?}");
}

#[tokio::test]
async fn owner_alert_switch_none() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    settings(&s, json!({"owner_alert": "none"})).await;
    book_as_visitor(&s, &c, now()).await;
    let out = s.outbox().await;
    assert_eq!(out.len(), 1, "only the patient's SMS: {out:?}");
    assert_eq!(to(&out, "sms", MOBILE).len(), 1);
}

#[tokio::test]
async fn reminder_once_the_evening_before() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, code) = book_as_visitor(&s, &c, now()).await;
    let reminders = |out: &[(String, String, String)]| {
        to(out, "sms", MOBILE)
            .into_iter()
            .filter(|b| b.starts_with("یادآوری"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };

    // Monday evening: two days early. Tuesday 17:59: before the hour.
    assert_eq!(run_due(&s, at(14, "19:00")).await["reminded"], 0);
    assert_eq!(run_due(&s, at(15, "17:59")).await["reminded"], 0);
    // Tuesday 18:00 local (14:30 UTC): reminded, once.
    assert_eq!(run_due(&s, at(15, "18:00")).await["reminded"], 1);
    assert_eq!(run_due(&s, at(15, "18:05")).await["reminded"], 0);
    let r = reminders(&s.outbox().await);
    assert_eq!(r.len(), 1);
    assert!(r[0].starts_with("یادآوری: فردا "), "{}", r[0]);
    assert!(r[0].contains("ساعت ۱۰:۰۰ نوبت ویزیت دارید"), "{}", r[0]);
    assert!(r[0].ends_with(&format!("کد پیگیری: {code}")), "{}", r[0]);
    let b = s.get("booking", &id).await.unwrap();
    assert!(b["data"]["reminded_at"].is_string());
}

#[tokio::test]
async fn reminder_respects_switch_off() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"reminder": false})).await;
    book_as_visitor(&s, &c, now()).await;
    assert_eq!(run_due(&s, at(15, "20:00")).await["reminded"], 0);
    let out = s.outbox().await;
    assert!(
        !out.iter().any(|(_, _, b)| b.starts_with("یادآوری")),
        "{out:?}"
    );
}

#[tokio::test]
async fn reminder_hour_switch_moves_the_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"reminder_hour": 20})).await;
    book_as_visitor(&s, &c, now()).await;
    assert_eq!(run_due(&s, at(15, "19:00")).await["reminded"], 0);
    assert_eq!(run_due(&s, at(15, "20:00")).await["reminded"], 1);
}

#[tokio::test]
async fn late_booking_for_tomorrow_reminded_same_evening() {
    let s = site().await;
    let c = clinic(&s).await;
    // Booked Tuesday 19:00 for Wednesday 10:00, after the reminder hour.
    book_as_visitor(&s, &c, at(15, "19:00")).await;
    assert_eq!(run_due(&s, at(15, "19:05")).await["reminded"], 1);
}

#[tokio::test]
async fn run_due_expires_stale_holds() {
    let s = site().await;
    let c = clinic(&s).await;
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "10:00"));
    let held = s
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {}}),
            now(),
        )
        .await
        .unwrap();
    let id = held["booking"].as_str().unwrap();
    // Not yet: the hold lasts 10 minutes.
    assert_eq!(
        run_due(&s, now() + chrono::Duration::minutes(9)).await["expired"],
        0
    );
    assert_eq!(
        run_due(&s, now() + chrono::Duration::minutes(10)).await["expired"],
        1
    );
    let b = s.get("booking", id).await.unwrap();
    assert_eq!(b["data"]["status"], "expired");
    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(cells, 0, "an expired hold frees its cells");
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(codes, 0);
    // Nothing is sent for an expired hold.
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn run_due_is_not_for_agents_or_visitors() {
    let s = site().await;
    for a in [s.agent(), visitor()] {
        assert!(
            s.run_at(&a, "appointment.run_due", json!({}), now())
                .await
                .is_err(),
            "{:?} ran run_due",
            a.kind
        );
    }
}

#[tokio::test]
async fn reschedule_and_cancel_send_notices() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    let booked = s
        .run_at(
            s.owner(),
            "appointment.book",
            json!({"service": c.svc, "provider": c.p1, "start": at(16, "10:00").to_rfc3339(),
                   "name": NAME, "mobile": MOBILE, "answers": {}, "idempotency_key": "k1",
                   "notify": true}),
            now(),
        )
        .await
        .unwrap();
    let moved = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": booked["booking"], "start": at(16, "11:00").to_rfc3339(),
                   "idempotency_key": "k2"}),
            now(),
        )
        .await
        .unwrap();
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": moved["booking"], "status": "cancelled"}),
        now(),
    )
    .await
    .unwrap();
    let out = s.outbox().await;
    let patient = to(&out, "sms", MOBILE);
    assert_eq!(patient.len(), 3, "{out:?}");
    assert!(
        patient[0].starts_with("نوبت شما ثبت شد: "),
        "{}",
        patient[0]
    );
    assert!(
        patient[1].starts_with("نوبت شما به ") && patient[1].contains("ساعت ۱۱:۰۰ منتقل شد"),
        "{}",
        patient[1]
    );
    assert!(
        patient[1].ends_with(&format!(
            "کد پیگیری: {}",
            moved["tracking_code"].as_str().unwrap()
        )),
        "{}",
        patient[1]
    );
    assert_eq!(
        patient[2],
        format!("نوبت {} لغو شد.", moved["tracking_code"].as_str().unwrap())
    );
    // The receptionist made these; the owner is not alerted about them.
    assert!(to(&out, "bale", OWNER_CHAT).is_empty(), "{out:?}");
}

#[tokio::test]
async fn staff_booking_without_notify_sends_nothing() {
    let s = site().await;
    let c = clinic(&s).await;
    s.run_at(
        s.owner(),
        "appointment.book",
        json!({"service": c.svc, "provider": c.p1, "start": at(16, "10:00").to_rfc3339(),
               "name": NAME, "mobile": MOBILE, "answers": {}, "idempotency_key": "k1",
               "notify": false}),
        now(),
    )
    .await
    .unwrap();
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn sms_bodies_never_reach_event_log() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    let (_, code) = book_as_visitor(&s, &c, now()).await;
    run_due(&s, at(15, "18:30")).await;
    assert!(s.outbox().await.len() >= 4);
    let log: Vec<(Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT before, after, changed FROM event_log")
            .fetch_all(s.pool())
            .await
            .unwrap();
    let text = format!("{log:?}");
    for secret in [MOBILE, NAME, OWNER_SMS, "/b/cancel/", "یادآوری", "نوبت شما"] {
        assert!(!text.contains(secret), "event log holds {secret:?}");
    }
    // The tracking code is the booking's title; it never travels in an SMS
    // body into the log either.
    assert!(!text.contains(&format!("کد پیگیری: {code}")));
}

/// The hard gate: the cancel link's origin comes from the server's own
/// booking routes (a visitor actor). A signed-in caller of `/v1` (a human
/// or an agent) cannot point patients' SMS at another site.
#[tokio::test]
async fn v1_caller_cannot_set_cancel_base() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"sms_code": false})).await;
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "10:00"));
    let human = s.owner().clone();
    assert_eq!(human.kind, ActorKind::Human);
    let out = s
        .run_at(
            &human,
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {},
                   "cancel_base": "https://evil.example"}),
            now(),
        )
        .await
        .unwrap();
    s.run_at(
        &human,
        "appointment.book",
        json!({"service": c.svc, "provider": c.p1, "start": at(16, "11:00").to_rfc3339(),
               "name": NAME, "mobile": MOBILE, "answers": {}, "idempotency_key": "k1",
               "notify": true, "cancel_base": "https://evil.example"}),
        now(),
    )
    .await
    .unwrap();
    let outbox = s.outbox().await;
    assert_eq!(to(&outbox, "sms", MOBILE).len(), 2, "{outbox:?}");
    assert!(
        !outbox.iter().any(|(_, _, b)| b.contains("evil.example")),
        "{outbox:?}"
    );
    let b = s
        .get("booking", out["booking"].as_str().unwrap())
        .await
        .unwrap();
    assert!(b["data"]["cancel_token_hash"].is_null());
}

// ---- the "free times are running short" owner alert (clinic gap G2)

#[tokio::test]
async fn low_slots_alert_goes_out_once_a_day_when_switched_on() {
    let s = site().await;
    clinic(&s).await;
    owner_channels(&s).await;
    // Six free starts a day, Saturday to Thursday: far fewer than 100 in a week.
    settings(
        &s,
        json!({"low_slots_alert": true, "low_slots_threshold": 100, "low_slots_days": 7}),
    )
    .await;
    let first = run_due(&s, at(12, "08:00")).await;
    assert_eq!(first["slot_alerts"], 1, "{first}");
    let out = s.outbox().await;
    let bale = to(&out, "bale", OWNER_CHAT);
    assert_eq!(bale.len(), 1, "{out:?}");
    assert!(
        bale[0].starts_with("هشدار نوبت‌دهی: برای ۷ روز آینده فقط "),
        "{}",
        bale[0]
    );
    assert_eq!(to(&out, "sms", OWNER_SMS), bale, "both channels by default");
    // The same local day: nothing more, however often the job runs.
    assert_eq!(run_due(&s, at(12, "08:05")).await["slot_alerts"], 0);
    assert_eq!(s.outbox().await.len(), out.len());
    // The next day it may alert again.
    assert_eq!(run_due(&s, at(13, "08:00")).await["slot_alerts"], 1);
}

#[tokio::test]
async fn low_slots_alert_is_off_by_default_and_quiet_when_there_is_room() {
    let s = site().await;
    clinic(&s).await;
    owner_channels(&s).await;
    // No settings row: off.
    assert_eq!(run_due(&s, at(12, "08:00")).await["slot_alerts"], 0);
    // On, but the threshold is below what is free (about 30 starts).
    settings(
        &s,
        json!({"low_slots_alert": true, "low_slots_threshold": 3}),
    )
    .await;
    assert_eq!(run_due(&s, at(12, "08:00")).await["slot_alerts"], 0);
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn low_slots_alert_respects_owner_alert_none() {
    let s = site().await;
    clinic(&s).await;
    owner_channels(&s).await;
    settings(
        &s,
        json!({"low_slots_alert": true, "low_slots_threshold": 100, "owner_alert": "none"}),
    )
    .await;
    assert_eq!(run_due(&s, at(12, "08:00")).await["slot_alerts"], 0);
    assert!(s.outbox().await.is_empty());
}

/// One delivery pass at `when`, with the module's check; the reminders that
/// left, and the reasons of those stopped.
async fn deliver(s: &Site, when: DateTime<Utc>) -> (usize, Vec<String>) {
    let reminders = (s.deliver_sms(when).await.iter())
        .filter(|m| m.1.starts_with("یادآوری"))
        .count();
    let stopped: Vec<String> =
        sqlx::query_scalar("SELECT last_error FROM outbox WHERE status = 'failed' ORDER BY rowid")
            .fetch_all(s.pool())
            .await
            .unwrap();
    (reminders, stopped)
}

/// A booking whose reminder is queued and not yet sent.
async fn reminder_waiting(s: &Site) -> (Clinic, String) {
    let c = clinic(s).await;
    let (id, _) = book_as_visitor(s, &c, now()).await;
    assert_eq!(run_due(s, at(15, "18:00")).await["reminded"], 1);
    (c, id)
}

#[tokio::test]
async fn an_unchanged_booking_is_reminded_exactly_once() {
    let s = site().await;
    reminder_waiting(&s).await;
    assert_eq!(deliver(&s, at(15, "18:01")).await, (1, vec![]));
    assert_eq!(deliver(&s, at(15, "18:30")).await, (0, vec![]));
}

#[tokio::test]
async fn a_booking_cancelled_while_the_reminder_waits_gets_none() {
    let s = site().await;
    let (_, id) = reminder_waiting(&s).await;
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": id, "status": "cancelled"}),
        at(15, "18:00"),
    )
    .await
    .unwrap();
    let (sent, dropped) = deliver(&s, at(15, "18:01")).await;
    assert_eq!(sent, 0);
    assert_eq!(dropped, ["stopped: یادآوری فرستاده نشد: نوبت لغو شده است"]);
}

#[tokio::test]
async fn a_booking_moved_while_the_reminder_waits_gets_none_with_the_old_hour() {
    let s = site().await;
    let (_, id) = reminder_waiting(&s).await;
    s.run_at(
        s.owner(),
        "appointment.reschedule",
        json!({"booking": id, "start": at(16, "11:00").to_rfc3339(), "idempotency_key": "m1"}),
        at(15, "18:00"),
    )
    .await
    .unwrap();
    let (sent, dropped) = deliver(&s, at(15, "18:01")).await;
    assert_eq!((sent, dropped.len()), (0, 1), "{dropped:?}");
}

#[tokio::test]
async fn a_reminder_that_is_late_is_not_sent() {
    for when in [at(16, "08:00"), at(16, "10:30")] {
        let s = site().await;
        reminder_waiting(&s).await;
        let (sent, dropped) = deliver(&s, when).await;
        assert_eq!(sent, 0);
        assert_eq!(dropped, ["stopped: یادآوری فرستاده نشد: وقت آن گذشته است"]);
    }
}

#[tokio::test]
async fn the_rows_of_long_past_reminders_are_removed_but_not_of_a_waiting_one() {
    for send_first in [true, false] {
        let s = site().await;
        reminder_waiting(&s).await;
        if send_first {
            deliver(&s, at(15, "18:01")).await;
        }
        let rows = async || -> i64 {
            sqlx::query_scalar("SELECT COUNT(*) FROM appointments_queued")
                .fetch_one(s.pool())
                .await
                .unwrap()
        };
        run_due(&s, at(20, "08:00")).await;
        assert_eq!(rows().await, 1);
        run_due(&s, at(16, "08:00") + Duration::days(40)).await;
        assert_eq!(rows().await, i64::from(!send_first), "{send_first}");
    }
}
