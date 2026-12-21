//! Holds and reminders as run-once jobs (#702, Task 5): placing a hold
//! schedules its expiry, a booking that is `booked` or `confirmed` schedules
//! its reminder, a cancel or a move cancels or moves the job, and the daily
//! `appointment.run_due` still catches anything without a job.
//!
//! The test site has no job runner; [`run_jobs`] does what the kernel's lane
//! pass does: it runs each due pending job of the module once, as
//! `Actor::job(perms)`, and marks it done.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json, sqlx};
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

/// One location, a 30-minute service, one doctor open 09:00–12:00 every day
/// but Friday.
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

fn db(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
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

/// A visitor holds Wednesday 16 Dec 10:00 at `when`; returns the booking id
/// and its code.
async fn hold(s: &Site, c: &Clinic, when: DateTime<Utc>) -> (String, Value) {
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "10:00"));
    let held = s
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {}}),
            when,
        )
        .await
        .unwrap();
    (
        held["booking"].as_str().unwrap().to_owned(),
        held["code"].clone(),
    )
}

/// Hold, then confirm with the code: a `booked` booking.
async fn book(s: &Site, c: &Clinic, when: DateTime<Utc>) -> String {
    let (id, code) = hold(s, c, when).await;
    s.run_at(
        &visitor(),
        "appointment.confirm",
        json!({"booking": id, "code": code}),
        when,
    )
    .await
    .unwrap();
    id
}

/// The module's run-once jobs with `key`, as `(command, status, run_at)`.
async fn jobs_of(s: &Site, key: &str) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT command, status, run_at FROM job_once
         WHERE module = 'appointments' AND key = ? ORDER BY created_at, id",
    )
    .bind(key)
    .fetch_all(s.pool())
    .await
    .unwrap()
}

/// The pending job with `key`, if any: `(command, run_at)`.
async fn pending(s: &Site, key: &str) -> Option<(String, String)> {
    jobs_of(s, key)
        .await
        .into_iter()
        .find(|(_, st, _)| st == "pending")
        .map(|(c, _, t)| (c, t))
}

/// Runs every pending job of the module due at `when`, as the kernel does.
async fn run_jobs(s: &Site, when: DateTime<Utc>) -> usize {
    let due: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, command, input, perms FROM job_once
         WHERE module = 'appointments' AND status = 'pending' AND run_at <= ?
         ORDER BY run_at, id",
    )
    .bind(db(when))
    .fetch_all(s.pool())
    .await
    .unwrap();
    for (id, command, input, perms) in &due {
        let perms: Vec<String> = serde_json::from_str(perms).unwrap();
        let perms: Vec<&str> = perms.iter().map(String::as_str).collect();
        let input: Value = serde_json::from_str(input).unwrap();
        s.run_at(&Actor::job(&perms), command, input, when)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"));
        sqlx::query("UPDATE job_once SET status = 'done' WHERE id = ?")
            .bind(id)
            .execute(s.pool())
            .await
            .unwrap();
    }
    due.len()
}

async fn reminders(s: &Site) -> usize {
    s.outbox()
        .await
        .iter()
        .filter(|(c, r, b)| c == "sms" && r == MOBILE && b.starts_with("یادآوری"))
        .count()
}

async fn status(s: &Site, id: &str) -> Value {
    s.get("booking", id).await.unwrap()["data"]["status"].clone()
}

#[tokio::test]
async fn a_hold_expires_through_its_own_job() {
    let s = site().await;
    let c = clinic(&s).await;
    let (id, _) = hold(&s, &c, now()).await;
    let key = format!("hold:{id}");
    let expires = now() + chrono::Duration::minutes(10);
    assert_eq!(
        pending(&s, &key).await,
        Some(("appointment.hold.expire".to_owned(), db(expires)))
    );

    // Not yet due.
    assert_eq!(
        run_jobs(&s, expires - chrono::Duration::minutes(1)).await,
        0
    );
    assert_eq!(status(&s, &id).await, "held");
    // Due: the job expires the hold exactly as run_due does.
    assert_eq!(run_jobs(&s, expires).await, 1);
    assert_eq!(status(&s, &id).await, "expired");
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
    assert!(s.outbox().await.is_empty());

    // A confirmed hold: confirming cancelled the key, and a late run of the
    // command (already claimed before the confirm) changes nothing.
    let id2 = book(&s, &c, now() + chrono::Duration::minutes(20)).await;
    let key2 = format!("hold:{id2}");
    assert_eq!(pending(&s, &key2).await, None);
    assert!(
        jobs_of(&s, &key2)
            .await
            .iter()
            .any(|(_, st, _)| st == "cancelled")
    );
    s.run_at(
        &system(),
        "appointment.hold.expire",
        json!({"booking": id2}),
        at(20, "10:00"),
    )
    .await
    .unwrap();
    assert_eq!(status(&s, &id2).await, "booked");
}

#[tokio::test]
async fn a_confirmed_booking_is_reminded_once_through_its_job() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    // The day before, at the reminder hour (18:00) in the clinic's timezone.
    assert_eq!(
        pending(&s, &key).await,
        Some(("appointment.remind".to_owned(), db(at(15, "18:00"))))
    );
    assert_eq!(run_jobs(&s, at(15, "17:59")).await, 0);
    assert_eq!(reminders(&s).await, 0);
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 1);
    assert_eq!(reminders(&s).await, 1);
    let b = s.get("booking", &id).await.unwrap();
    assert!(b["data"]["reminded_at"].is_string());
    // Stamped: nothing new is scheduled and the safety pass sends nothing.
    assert_eq!(pending(&s, &key).await, None);
    let out = s
        .run_at(&system(), "appointment.run_due", json!({}), at(15, "18:30"))
        .await
        .unwrap();
    assert_eq!(out["reminded"], 0);
    assert_eq!(reminders(&s).await, 1);
}

#[tokio::test]
async fn a_cancelled_booking_gets_no_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    assert!(pending(&s, &key).await.is_some());
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": id, "status": "cancelled"}),
        now(),
    )
    .await
    .unwrap();
    assert_eq!(pending(&s, &key).await, None);
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 0);
    // A run already claimed before the cancel finds nothing to remind.
    s.run_at(
        &system(),
        "appointment.remind",
        json!({"booking": id}),
        at(15, "18:00"),
    )
    .await
    .unwrap();
    assert_eq!(reminders(&s).await, 0);
}

#[tokio::test]
async fn a_moved_booking_is_reminded_at_its_new_time() {
    let s = site().await;
    let c = clinic(&s).await;
    let old = book(&s, &c, now()).await;
    let moved = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": old, "start": at(17, "10:00").to_rfc3339(),
                   "idempotency_key": "move-1"}),
            now(),
        )
        .await
        .unwrap();
    let new = moved["booking"].as_str().unwrap().to_owned();
    assert_eq!(pending(&s, &format!("remind:{old}")).await, None);
    assert_eq!(
        pending(&s, &format!("remind:{new}")).await,
        Some(("appointment.remind".to_owned(), db(at(16, "18:00"))))
    );
    // The old time passes in silence; the new one is reminded once.
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 0);
    assert_eq!(reminders(&s).await, 0);
    assert_eq!(run_jobs(&s, at(16, "18:00")).await, 1);
    assert_eq!(reminders(&s).await, 1);

    // A booking edited to another day keeps one live job, at the new time.
    let other = book(&s, &c, now()).await;
    let b = s.get("booking", &other).await.unwrap();
    let mut data = b["data"].clone();
    data["start_at"] = json!(db(at(19, "10:00")));
    data["end_at"] = json!(db(at(19, "10:30")));
    data["local_date"] = json!("2026-12-19");
    s.run_at(
        s.owner(),
        "booking.update",
        json!({"id": other, "data": data, "version": b["version"]}),
        now(),
    )
    .await
    .unwrap();
    let key = format!("remind:{other}");
    assert_eq!(
        pending(&s, &key).await,
        Some(("appointment.remind".to_owned(), db(at(18, "18:00"))))
    );
    assert_eq!(
        jobs_of(&s, &key)
            .await
            .iter()
            .filter(|(_, st, _)| st == "pending")
            .count(),
        1
    );
}

#[tokio::test]
async fn a_reminder_run_twice_sends_once() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    for _ in 0..2 {
        s.run_at(
            &Actor::job(&["appointment:system"]),
            "appointment.remind",
            json!({"booking": id}),
            at(15, "18:00"),
        )
        .await
        .unwrap();
    }
    assert_eq!(reminders(&s).await, 1);
}

#[tokio::test]
async fn bookings_from_before_the_upgrade_are_still_reminded() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    // Made before the upgrade: no job exists for it.
    sqlx::query("DELETE FROM job_once WHERE module = 'appointments'")
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 0);
    let out = s
        .run_at(&system(), "appointment.run_due", json!({}), at(15, "18:00"))
        .await
        .unwrap();
    assert_eq!(out["reminded"], 1);
    assert_eq!(reminders(&s).await, 1);
    assert!(s.get("booking", &id).await.unwrap()["data"]["reminded_at"].is_string());
}
