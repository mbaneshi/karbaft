//! Task 12: the patient's SMS (booked, pending, reminder, reschedule,
//! cancel), the owner alert, and `appointment.run_due`. Everything goes
//! through the outbox; nothing is sent in a test.

use chrono::{DateTime, Utc};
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

async fn approve(s: &Site, booking: &str, when: DateTime<Utc>) {
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": booking, "status": "booked"}),
        when,
    )
    .await
    .unwrap();
}

/// The waiting text says "we tell you once it is approved": so it does.
#[tokio::test]
async fn an_approved_online_booking_is_told_once() {
    let s = site().await;
    let c = clinic(&s).await;
    owner_channels(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let (id, code) = book_as_visitor(&s, &c, now()).await;
    approve(&s, &id, now()).await;
    let out = s.outbox().await;
    let patient = to(&out, "sms", MOBILE);
    assert_eq!(patient.len(), 2, "{out:?}");
    assert!(
        patient[1].starts_with("نوبت شما ثبت شد: ویزیت، ") && patient[1].contains("ساعت ۱۰:۰۰"),
        "{}",
        patient[1]
    );
    assert!(
        patient[1].ends_with(&format!("کد پیگیری: {code}")),
        "{}",
        patient[1]
    );
    // The owner approved it themselves: no second alert.
    assert_eq!(to(&out, "bale", OWNER_CHAT).len(), 1, "{out:?}");
    // Approved four days ahead: the reminder still goes out the evening before.
    run_due(&s, at(15, "20:00")).await;
    assert_eq!(to(&s.outbox().await, "sms", MOBILE).len(), 3);
}

#[tokio::test]
async fn an_approval_the_day_before_stands_for_the_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    approve(&s, &id, at(15, "12:00")).await;
    run_due(&s, at(15, "20:00")).await;
    let out = s.outbox().await;
    assert_eq!(to(&out, "sms", MOBILE).len(), 2, "{out:?}");
}

#[tokio::test]
async fn an_approval_after_the_time_has_passed_sends_nothing() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    approve(&s, &id, at(16, "10:05")).await;
    let out = s.outbox().await;
    assert_eq!(to(&out, "sms", MOBILE).len(), 1, "{out:?}");
}

/// A booking the clinic made without telling the patient stays silent.
#[tokio::test]
async fn approving_the_clinics_own_booking_sends_nothing() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let booked = s
        .run_at(
            s.owner(),
            "appointment.book",
            json!({"service": c.svc, "provider": c.p1, "start": at(16, "10:00").to_rfc3339(),
                   "name": NAME, "mobile": MOBILE, "answers": {}, "idempotency_key": "k1"}),
            now(),
        )
        .await
        .unwrap();
    assert_eq!(booked["status"], "pending_approval");
    approve(&s, booked["booking"].as_str().unwrap(), now()).await;
    assert!(s.outbox().await.is_empty());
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

/// Runs `pass` while another write is open, long enough for the pass to have
/// read who it is about; then `change` is made in that write and saved.
async fn changed_meanwhile<T>(s: &Site, pass: impl Future<Output = T>, change: &str) -> T {
    let mut other = s.pool().begin_with("BEGIN IMMEDIATE").await.unwrap();
    let saves = async {
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        let change = sqlx::query(sqlx::AssertSqlSafe(change));
        change.execute(&mut *other).await.unwrap();
        other.commit().await.unwrap();
    };
    tokio::join!(pass, saves).0
}

/// The pass reads who it is about first and writes after: a booking that
/// changed in between is left as it is.
#[tokio::test]
async fn a_booking_that_changes_between_reading_and_writing_is_left_alone() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let c = clinic(&s).await;
    settings(&s, json!({"reminder": true, "reminder_hour": 18})).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    let texts = s.outbox().await.len();
    let set = |status: &str| {
        format!("UPDATE appointments_booking SET data = json_set(data, '$.status', '{status}')")
    };
    let status = async || s.get("booking", &id).await.unwrap()["data"]["status"].clone();

    // Due for its reminder, without a job of its own; cancelled meanwhile.
    let no_job = "DELETE FROM appointments_job_at";
    sqlx::query(no_job).execute(s.pool()).await.unwrap();
    let pass = run_due(&s, at(15, "18:00"));
    let out = changed_meanwhile(&s, pass, &set("cancelled")).await;
    assert_eq!(out["reminded"], 0);
    assert_eq!(status().await, "cancelled");
    assert_eq!(s.outbox().await.len(), texts);
    let jobs = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_job_at");
    let jobs: i64 = jobs.fetch_one(s.pool()).await.unwrap();
    assert_eq!(jobs, 0);

    // A hold whose time is over; confirmed meanwhile.
    let held = "UPDATE appointments_booking SET data =
        json_set(data, '$.status', 'held', '$.hold_expires_at', '2026-12-12T08:10:00.000Z')";
    sqlx::query(held).execute(s.pool()).await.unwrap();
    let pass = run_due(&s, at(13, "10:00"));
    let out = changed_meanwhile(&s, pass, &set("booked")).await;
    assert_eq!(out["expired"], 0);
    assert_eq!(status().await, "booked");
}

/// Both have read the booking as due before either writes.
#[tokio::test]
async fn two_passes_at_once_give_one_reminder() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let c = clinic(&s).await;
    settings(&s, json!({"reminder": true, "reminder_hour": 18})).await;
    book_as_visitor(&s, &c, now()).await;
    let texts = s.outbox().await.len();
    let when = at(15, "18:00");
    let both = async { tokio::join!(run_due(&s, when), run_due(&s, when)) };
    let (a, b) = changed_meanwhile(&s, both, "SELECT 1").await;
    let reminded = [&a, &b].map(|out| out["reminded"].as_u64().unwrap());
    assert_eq!(reminded.iter().sum::<u64>(), 1);
    assert_eq!(s.outbox().await.len(), texts + 1);
}

/// One pass handles so many reminders; those that want none don't use up its
/// places, however many stand before the one that does.
#[tokio::test]
async fn a_reminder_is_not_crowded_out_by_bookings_that_want_none() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let c = clinic(&s).await;
    settings(&s, json!({"reminder": true, "reminder_hour": 18})).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    for (n, change) in [
        "'$.status', 'cancelled'",
        "'$.reminded_at', '2026-12-14T10:00:00.000Z'",
    ]
    .into_iter()
    .enumerate()
    {
        let sql = format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 600)
             INSERT INTO appointments_booking
                 (id, search_key, version, data, created_by, created_at, updated_at)
             SELECT printf('0-{n}-%04d', i), '', 1,
                 json_set(data, '$.idempotency_key', NULL, '$.tracking_code', '',
                          '$.cancel_token_hash', NULL, {change}),
                 'system', created_at, updated_at
             FROM n, appointments_booking WHERE id = ?"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&id)
            .execute(s.pool())
            .await
            .unwrap();
    }
    assert_eq!(run_due(&s, at(15, "18:00")).await["reminded"], 1);
    assert_eq!(run_due(&s, at(15, "19:00")).await["reminded"], 0);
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

/// The one booking of the 16th as the day view shows it, or null.
async fn line(s: &Site) -> Value {
    let day = s
        .run_at(
            s.owner(),
            "appointment.day",
            json!({"date": "2026-12-16"}),
            now(),
        )
        .await
        .unwrap();
    day["providers"][0]["bookings"][0]["reminder"].clone()
}

async fn mark(s: &Site, set: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE outbox SET {set} WHERE body LIKE 'یادآوری%'"
    )))
    .execute(s.pool())
    .await
    .unwrap();
}

#[tokio::test]
async fn the_day_view_says_what_became_of_the_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    assert_eq!(line(&s).await, Value::Null, "not due yet");
    run_due(&s, at(15, "18:00")).await;
    let at_stage =
        |stage: &str, why: Value| json!({"message": {"stage": stage, "why": why}, "reason": null});
    assert_eq!(line(&s).await, at_stage("queued", Value::Null));
    mark(
        &s,
        "status = 'sent', provider = 'kavenegar', provider_id = '9', delivery = 'awaiting'",
    )
    .await;
    assert_eq!(line(&s).await, at_stage("sent", Value::Null));
    mark(&s, "delivery = 'undelivered', provider_code = '11'").await;
    assert_eq!(
        line(&s).await,
        at_stage("undelivered", json!("kavenegar:11"))
    );
    mark(&s, "delivery = 'delivered', provider_code = '10'").await;
    assert_eq!(line(&s).await, at_stage("delivered", Value::Null));

    // Moved after that: the new booking has a reminder of its own to come,
    // and the old one is no longer on the day.
    let moved = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": id, "start": at(17, "10:00").to_rfc3339(), "idempotency_key": "m"}),
            at(15, "19:00"),
        )
        .await
        .unwrap();
    assert_eq!(line(&s).await, Value::Null);
    let new = s
        .get("booking", moved["booking"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(new["data"]["reminder"], Value::Null);
    assert_eq!(new["data"]["reminded_at"], Value::Null);
    run_due(&s, at(16, "18:00")).await;
    let new = s
        .get("booking", moved["booking"].as_str().unwrap())
        .await
        .unwrap();
    assert!(new["data"]["reminder"]["outbox_id"].is_string());
}

/// Cancelled between the reminder and the visit: the day no longer shows it,
/// and the record still says which message went out.
#[tokio::test]
async fn a_booking_cancelled_after_its_reminder_keeps_the_note() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    run_due(&s, at(15, "18:00")).await;
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": id, "status": "cancelled"}),
        at(15, "19:00"),
    )
    .await
    .unwrap();
    assert_eq!(line(&s).await, Value::Null);
    let b = s.get("booking", &id).await.unwrap();
    assert!(b["data"]["reminder"]["outbox_id"].is_string());
}

#[tokio::test]
async fn an_approval_that_stood_for_the_reminder_says_so() {
    let s = site().await;
    let c = clinic(&s).await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    approve(&s, &id, at(15, "12:00")).await;
    assert_eq!(
        line(&s).await,
        json!({"message": {"stage": "queued", "why": null}, "reason": "approval"})
    );
}

/// A site that sends no texts: nothing is queued, and the booking says why.
/// One reminded before the note was kept says nothing.
#[tokio::test]
async fn a_site_without_texts_says_why_there_was_no_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    book_as_visitor(&s, &c, now()).await;
    let before = s.outbox().await.len();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('country', '{"code":"IR","sms":false}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
    run_due(&s, at(15, "18:00")).await;
    assert_eq!(s.outbox().await.len(), before);
    assert_eq!(
        line(&s).await,
        json!({"message": null, "reason": "no_texts"})
    );
    sqlx::query("UPDATE appointments_booking SET data = json_remove(data, '$.reminder')")
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(line(&s).await, Value::Null);
}

/// An old booking without a number stops nobody else's reminder.
#[tokio::test]
async fn a_booking_without_a_number_does_not_stop_the_pass() {
    let s = site().await;
    let c = clinic(&s).await;
    let (old, _) = book_as_visitor(&s, &c, now()).await;
    sqlx::query("UPDATE appointments_booking SET data = json_set(data, '$.mobile', '')")
        .execute(s.pool())
        .await
        .unwrap();
    s.run_at(
        s.owner(),
        "appointment.book",
        json!({"service": c.svc, "provider": c.p1, "start": at(16, "11:00").to_rfc3339(),
               "name": NAME, "mobile": MOBILE, "answers": {}, "idempotency_key": "k2"}),
        now(),
    )
    .await
    .unwrap();
    assert_eq!(run_due(&s, at(15, "18:00")).await["reminded"], 1);
    let b = s.get("booking", &old).await.unwrap();
    assert_eq!(b["data"]["reminded_at"], Value::Null);
}

async fn job(s: &Site, key: &str) -> (String, String, Option<String>) {
    sqlx::query_as("SELECT status, run_at, last_outcome FROM job_once WHERE key = ?")
        .bind(key)
        .fetch_one(s.pool())
        .await
        .unwrap()
}

/// A reminder is a run-once job written with the booking: it waits for its
/// time, runs once there, and runs again never.
#[tokio::test]
async fn the_reminder_job_runs_at_its_time_and_once() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    let key = format!("remind:{id}");
    let reminders = |out: &[(String, String, String)]| {
        to(out, "sms", MOBILE)
            .into_iter()
            .filter(|b| b.starts_with("یادآوری"))
            .count()
    };

    // Written with the booking, for Tuesday 18:00 Tehran (14:30 UTC).
    let (status, run_at, _) = job(&s, &key).await;
    assert_eq!(status, "pending");
    assert!(run_at.starts_with("2026-12-15T14:30:00"), "{run_at}");

    // Before its time it does not run; at its time it runs, once.
    assert_eq!(s.run_once_due_by(at(15, "17:59")).await.unwrap(), 0);
    assert_eq!(reminders(&s.outbox().await), 0);
    assert_eq!(s.run_once_due_by(at(15, "18:00")).await.unwrap(), 1);
    assert_eq!(reminders(&s.outbox().await), 1);
    let (status, _, outcome) = job(&s, &key).await;
    assert_eq!(status, "done");
    assert_eq!(outcome.as_deref(), Some("ok"));
    assert_eq!(s.run_once_due_by(at(16, "09:00")).await.unwrap(), 0);
    assert_eq!(reminders(&s.outbox().await), 1);
}

/// A cancelled booking's reminder job is cancelled with it, and does not run
/// at its time.
#[tokio::test]
async fn a_cancelled_booking_s_reminder_does_not_run() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, _) = book_as_visitor(&s, &c, now()).await;
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": id, "status": "cancelled"}),
        now(),
    )
    .await
    .unwrap();

    assert_eq!(s.run_once_due_by(at(15, "18:00")).await.unwrap(), 0);
    let reminders = to(&s.outbox().await, "sms", MOBILE)
        .into_iter()
        .filter(|b| b.starts_with("یادآوری"))
        .count();
    assert_eq!(reminders, 0);
    let status: String = sqlx::query_scalar("SELECT status FROM job_once WHERE key = ?")
        .bind(format!("remind:{id}"))
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(status, "cancelled");
}
