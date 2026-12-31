//! Holds and reminders as run-once jobs (#702, Task 5): placing a hold
//! schedules its expiry, a booking that is `booked` or `confirmed` schedules
//! its reminder, a cancel or a move cancels or moves the job, and the hourly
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

/// Forgets every run-once job of the module, as for a booking made before
/// the upgrade (no job, and no record of one) or a job lost to a race.
async fn lose_jobs(s: &Site, records_too: bool) {
    sqlx::query("DELETE FROM job_once WHERE module = 'appointments'")
        .execute(s.pool())
        .await
        .unwrap();
    if records_too {
        sqlx::query("DELETE FROM appointments_job_at")
            .execute(s.pool())
            .await
            .unwrap();
    }
}

async fn run_due(s: &Site, when: DateTime<Utc>) -> Value {
    s.run_at(&system(), "appointment.run_due", json!({}), when)
        .await
        .unwrap()
}

async fn job_records(s: &Site, key: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM appointments_job_at WHERE key = ?")
        .bind(key)
        .fetch_one(s.pool())
        .await
        .unwrap()
}

/// Sets the job with `key` as the lane pass leaves it: `running` (claimed)
/// or `done`.
async fn mark(s: &Site, key: &str, from: &str, to: &str) {
    let n = sqlx::query(
        "UPDATE job_once SET status = ? WHERE module = 'appointments' AND key = ? AND status = ?",
    )
    .bind(to)
    .bind(key)
    .bind(from)
    .execute(s.pool())
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(n, 1, "{key}: no {from} job");
}

#[tokio::test]
async fn bookings_from_before_the_upgrade_are_still_reminded() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    lose_jobs(&s, true).await;
    // The hourly pass that runs after the upgrade: here at 10:00,
    // outside the 18:00 to midnight reminder window.
    assert_eq!(run_due(&s, at(15, "10:00")).await["reminded"], 0);
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 1);
    assert_eq!(reminders(&s).await, 1);
    assert!(s.get("booking", &id).await.unwrap()["data"]["reminded_at"].is_string());
}

#[tokio::test]
async fn a_booking_without_its_job_gets_one_from_the_hourly_pass() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    lose_jobs(&s, false).await;
    assert_eq!(pending(&s, &key).await, None);
    run_due(&s, at(15, "10:00")).await;
    assert_eq!(
        pending(&s, &key).await,
        Some(("appointment.remind".to_owned(), db(at(15, "18:00"))))
    );
    // A second hourly pass keeps the one job.
    run_due(&s, at(15, "11:00")).await;
    assert_eq!(
        jobs_of(&s, &key)
            .await
            .iter()
            .filter(|(_, st, _)| st == "pending")
            .count(),
        1
    );
    assert_eq!(run_jobs(&s, at(15, "18:00")).await, 1);
    assert_eq!(reminders(&s).await, 1);
}

#[tokio::test]
async fn erasing_a_booking_frees_its_cells_and_cancels_its_job() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    assert!(pending(&s, &key).await.is_some());
    s.run_at(s.owner(), "booking.erase", json!({"id": id}), now())
        .await
        .unwrap();
    assert!(s.get("booking", &id).await.is_none());
    assert_eq!(pending(&s, &key).await, None);
    assert_eq!(job_records(&s, &key).await, 0);
    let cells: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(cells, 0);
}

#[tokio::test]
async fn the_reminder_is_in_the_zone_of_the_place_else_of_the_site() {
    let s = site().await;
    s.set_zone(chrono_tz::Europe::Lisbon).await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    let row = s.get("booking", &id).await.unwrap();
    let day = row["data"]["local_date"].as_str().unwrap();
    let eve = day.parse::<chrono::NaiveDate>().unwrap() - chrono::Duration::days(1);
    let at_18 = |utc: &str| Some(format!("{eve}T{utc}:00.000Z"));
    let run_at = async || pending(&s, &key).await.map(|job| job.1);
    assert_eq!(run_at().await, at_18("14:30"), "the place's, Tehran");
    for (zone, utc) in [
        ("", "18:00"),
        ("Mars/Base", "18:00"),
        ("Asia/Tokyo", "09:00"),
    ] {
        sqlx::query("UPDATE appointments_location SET data = json_set(data, '$.timezone', ?)")
            .bind(zone)
            .execute(s.pool())
            .await
            .unwrap();
        // Any write of the booking looks at it again.
        let row = s.get("booking", &id).await.unwrap();
        let same = json!({"id": id, "version": row["version"], "data": row["data"]});
        s.run_at(s.owner(), "booking.update", same, now())
            .await
            .unwrap();
        assert_eq!(run_at().await, at_18(utc), "{zone:?}");
    }
}

#[tokio::test]
async fn deleting_a_booking_cancels_both_its_jobs() {
    let s = site().await;
    let c = clinic(&s).await;
    let booked = book(&s, &c, now()).await;
    let t = slot_token(&c.svc, Some(&c.p1), at(16, "11:00"));
    let held = s
        .run_at(
            &visitor(),
            "appointment.hold",
            json!({"token": t, "name": NAME, "mobile": MOBILE, "answers": {}}),
            now(),
        )
        .await
        .unwrap()["booking"]
        .as_str()
        .unwrap()
        .to_owned();
    let (hk, rk) = (format!("hold:{held}"), format!("remind:{booked}"));
    assert!(pending(&s, &hk).await.is_some());
    assert!(pending(&s, &rk).await.is_some());
    for id in [&held, &booked] {
        let v = s.get("booking", id).await.unwrap()["version"].clone();
        s.run_at(
            s.owner(),
            "booking.delete",
            json!({"id": id, "version": v}),
            now(),
        )
        .await
        .unwrap();
    }
    for key in [&hk, &rk] {
        assert_eq!(pending(&s, key).await, None, "{key}");
        assert!(
            jobs_of(&s, key)
                .await
                .iter()
                .all(|(_, st, _)| st == "cancelled"),
            "{key}"
        );
        assert_eq!(job_records(&s, key).await, 0, "{key}");
    }
}

#[tokio::test]
async fn a_job_for_a_deleted_booking_ends_done_and_sends_nothing() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    let (command, _) = pending(&s, &key).await.unwrap();
    // Claimed by the lane pass, then the booking is deleted while it runs.
    mark(&s, &key, "pending", "running").await;
    let v = s.get("booking", &id).await.unwrap()["version"].clone();
    s.run_at(
        s.owner(),
        "booking.delete",
        json!({"id": id, "version": v}),
        now(),
    )
    .await
    .unwrap();
    // The run succeeds (so the lane pass records it done) and sends nothing.
    let out = s
        .run_at(
            &Actor::job(&["appointment:system"]),
            &command,
            json!({"booking": id}),
            at(15, "18:00"),
        )
        .await
        .unwrap();
    assert_eq!(out["reminded"], false);
    let out = s
        .run_at(
            &Actor::job(&["appointment:system"]),
            "appointment.hold.expire",
            json!({"booking": id}),
            at(15, "18:00"),
        )
        .await
        .unwrap();
    assert_eq!(out["expired"], false);
    assert_eq!(reminders(&s).await, 0);
}

#[tokio::test]
async fn a_booking_moved_while_its_reminder_runs_still_gets_one() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    // The lane pass has claimed its job (early, say after a clock change).
    mark(&s, &key, "pending", "running").await;
    // Meanwhile the booking moves to Saturday 19 Dec.
    let b = s.get("booking", &id).await.unwrap();
    let mut data = b["data"].clone();
    data["start_at"] = json!(db(at(19, "10:00")));
    data["end_at"] = json!(db(at(19, "10:30")));
    data["local_date"] = json!("2026-12-19");
    s.run_at(
        s.owner(),
        "booking.update",
        json!({"id": id, "data": data, "version": b["version"]}),
        now(),
    )
    .await
    .unwrap();
    // The running job ends without sending (not its day).
    mark(&s, &key, "running", "done").await;
    // The next hourly pass gives the booking its job at the new time.
    run_due(&s, at(17, "10:00")).await;
    assert_eq!(
        pending(&s, &key).await,
        Some(("appointment.remind".to_owned(), db(at(18, "18:00"))))
    );
    assert_eq!(run_jobs(&s, at(18, "18:00")).await, 1);
    assert_eq!(reminders(&s).await, 1);
}

#[tokio::test]
async fn the_hourly_pass_forgets_jobs_whose_booking_is_gone() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    assert_eq!(job_records(&s, &key).await, 1);
    // A row removed without the entity hooks (as a raw retention purge).
    sqlx::query("DELETE FROM appointments_booking WHERE id = ?")
        .bind(&id)
        .execute(s.pool())
        .await
        .unwrap();
    run_due(&s, at(13, "10:00")).await;
    assert_eq!(job_records(&s, &key).await, 0);
}

/// One stored booking with a room no id could be (typed in the form, or from
/// an old import) takes nobody's reminder away.
#[tokio::test]
async fn an_odd_room_in_one_booking_leaves_everybody_their_reminder() {
    let s = site().await;
    let c = clinic(&s).await;
    for (n, time) in ["09:00", "09:30", "10:00", "10:30"].iter().enumerate() {
        let token = slot_token(&c.svc, Some(&c.p1), at(14, time));
        let mobile = format!("0912000000{n}");
        let input = json!({"token": token, "name": NAME, "mobile": mobile, "answers": {}});
        s.run_at(&visitor(), "appointment.hold", input, now())
            .await
            .unwrap();
    }
    lose_jobs(&s, true).await;
    for (n, unit) in ["", "room 1", &"x".repeat(300)].iter().enumerate() {
        sqlx::query(
            "UPDATE appointments_booking SET data = json_set(data, '$.unit_ids', json_array(?),
             '$.status', 'booked') WHERE json_extract(data, '$.mobile') LIKE '%' || ?",
        )
        .bind(unit)
        .bind(n as i64)
        .execute(s.pool())
        .await
        .unwrap();
    }
    sqlx::query("UPDATE appointments_booking SET data = json_set(data, '$.status', 'booked')")
        .execute(s.pool())
        .await
        .unwrap();
    let out = run_due(&s, at(13, "18:30")).await;
    assert_eq!(out["reminded"], 4, "{out}");
    let sent = s.outbox().await;
    let sent = sent.iter().filter(|m| m.2.starts_with("یادآوری"));
    let to: std::collections::BTreeSet<&str> = sent.map(|m| m.1.as_str()).collect();
    assert_eq!(to.len(), 4, "{to:?}");
}

/// A stored booking that is no record wants no job: its records go, and the
/// pass goes on.
#[tokio::test]
async fn the_hourly_pass_forgets_the_jobs_of_what_is_no_booking() {
    let s = site().await;
    for (n, data) in ["null", "7", "[]", "{}"].iter().enumerate() {
        for sql in [
            "INSERT INTO appointments_booking (id, search_key, version, data, created_by, created_at, updated_at)
             VALUES ('odd' || ?1, '', 1, ?2, 'x', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
            "INSERT INTO appointments_job_at SELECT 'hold:odd' || ?1, '2026-12-13T00:00:00.000Z', 'j' WHERE ?2 <> ''",
        ] {
            let row = sqlx::query(sql).bind(n as i64).bind(data);
            row.execute(s.pool()).await.unwrap();
        }
    }
    run_due(&s, at(13, "10:00")).await;
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_job_at")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Several writes' worth of records, and only those that nobody wants.
#[tokio::test]
async fn the_hourly_pass_forgets_many_and_keeps_what_is_wanted() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    // `hold:` of a booking that is no hold any more, and 250 of nobody.
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 250)
         INSERT INTO appointments_job_at (key, run_at, job_id)
         SELECT iif(i % 2, 'hold:', 'remind:') || 'gone-' || i, '2026-12-13T00:00:00.000Z', 'j' FROM n
         UNION ALL SELECT 'hold:' || ?, '2026-12-13T00:00:00.000Z', 'j'",
    )
    .bind(&id)
    .execute(s.pool())
    .await
    .unwrap();
    run_due(&s, at(13, "10:00")).await;
    let left: Vec<String> = sqlx::query_scalar("SELECT key FROM appointments_job_at")
        .fetch_all(s.pool())
        .await
        .unwrap();
    assert_eq!(left, [key.as_str()]);
    assert!(pending(&s, &key).await.is_some());
    // 251 records in eleven writes, one event each. A twelfth would be the
    // backfill, which makes a wanted record again that was dropped here.
    let synced: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'booking_jobs.synced'")
            .fetch_one(s.pool())
            .await
            .unwrap();
    assert_eq!(synced, 11);
}

/// A booking whose time has passed while it was never reminded (its job lost
/// or not yet run) wants no reminder any more: the hourly pass drops the record.
#[tokio::test]
async fn the_hourly_pass_forgets_the_reminder_of_a_booking_already_past() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    let key = format!("remind:{id}");
    assert_eq!(job_records(&s, &key).await, 1);
    // Still booked and never stamped, but its start (16 Dec 10:00) is past.
    run_due(&s, at(17, "10:00")).await;
    assert_eq!(job_records(&s, &key).await, 0);
}

/// Europe/Berlin moves its clocks from 02:00 to 03:00 on 28 March 2027: a
/// reminder hour of 2 that day falls in the gap and goes out at 03:00.
#[tokio::test]
async fn a_reminder_hour_in_a_dst_gap_moves_to_the_next_valid_time() {
    let s = site().await;
    let loc = s
        .create(
            "location",
            json!({"name": "Praxis", "timezone": "Europe/Berlin"}),
        )
        .await
        .unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "Termin", "duration_min": 30, "location": loc}),
        )
        .await
        .unwrap();
    let p = s
        .create("provider", json!({"name": "Dr", "location": loc}))
        .await
        .unwrap();
    s.create(
        "availability_rule",
        json!({"provider": p, "weekday": "mon", "start": "09:00", "end": "12:00"}),
    )
    .await
    .unwrap();
    s.create("provider_service", json!({"provider": p, "service": svc}))
        .await
        .unwrap();
    s.create(
        "booking_settings",
        json!({"key": "site", "reminder_hour": 2}),
    )
    .await
    .unwrap();
    let when: DateTime<Utc> = "2027-03-25T08:00:00Z".parse().unwrap();
    // Monday 29 March 10:00 CEST (08:00 UTC).
    let start: DateTime<Utc> = "2027-03-29T08:00:00Z".parse().unwrap();
    let made = s
        .run_at(
            s.owner(),
            "appointment.book",
            json!({"service": svc, "provider": p, "start": start.to_rfc3339(),
                   "name": NAME, "mobile": MOBILE, "answers": {},
                   "idempotency_key": "dst-1", "notify": false}),
            when,
        )
        .await
        .unwrap();
    let id = made["booking"].as_str().unwrap();
    // 03:00 CEST on Sunday 28 March is 01:00 UTC.
    let due: DateTime<Utc> = "2027-03-28T01:00:00Z".parse().unwrap();
    assert_eq!(
        pending(&s, &format!("remind:{id}")).await,
        Some(("appointment.remind".to_owned(), db(due)))
    );
    assert_eq!(run_jobs(&s, due).await, 1);
    assert_eq!(reminders(&s).await, 1);
}

/// Writes `more` before what the booking says, as another program may leave it:
/// a key said twice.
async fn says_twice(s: &Site, id: &str, more: impl Fn(&Value) -> String) {
    let data: String = sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
        .bind(id)
        .fetch_one(s.pool())
        .await
        .unwrap();
    let twice = data.replacen(
        '{',
        &format!("{{{},", more(&serde_json::from_str(&data).unwrap())),
        1,
    );
    sqlx::query("UPDATE appointments_booking SET data = ? WHERE id = ?")
        .bind(twice)
        .bind(id)
        .execute(s.pool())
        .await
        .unwrap();
}

/// The same thing said twice is no doubt: such a booking is reminded of,
/// confirmed and cancelled like any other.
#[tokio::test]
async fn a_booking_that_says_the_same_twice_is_a_booking() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    says_twice(&s, &id, |d| {
        format!(r#""name":{},"status":{}"#, d["name"], d["status"])
    })
    .await;
    run_jobs(&s, at(15, "18:00")).await;
    assert_eq!(reminders(&s).await, 1);
    for to in ["confirmed", "cancelled"] {
        let input = json!({"booking": id, "status": to});
        says_twice(&s, &id, |d| format!(r#""name":{}"#, d["name"])).await;
        s.run_at(s.owner(), "appointment.set_status", input, at(15, "19:00"))
            .await
            .unwrap();
        assert_eq!(status(&s, &id).await, to);
    }
}

/// Two names in one booking: nobody knows which. The staff are told what to do,
/// by a code with words, and the booking's own form puts it right.
#[tokio::test]
async fn a_booking_that_says_two_things_asks_for_a_person() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = book(&s, &c, now()).await;
    says_twice(&s, &id, |_| r#""name":"کس دیگر""#.to_owned()).await;
    let cancel = json!({"booking": id, "status": "cancelled"});
    let no = s.run_at(s.owner(), "appointment.set_status", cancel.clone(), now());
    let no = no.await.unwrap_err();
    let karb_core::sdk::CommandError::Invalid(no) = no else {
        panic!("{no:?}")
    };
    assert_eq!(no.codes[""], "record.two_values");
    let row = s.get("booking", &id).await.unwrap();
    let input = json!({"id": id, "version": row["version"], "data": row["data"]});
    s.run("booking.update", input).await.unwrap();
    s.run_at(s.owner(), "appointment.set_status", cancel, now())
        .await
        .unwrap();
    assert_eq!(status(&s, &id).await, "cancelled");
}
