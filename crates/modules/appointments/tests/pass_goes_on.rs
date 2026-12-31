//! The hourly pass with one odd booking in it: everybody else is dealt with,
//! once, and nothing half of the odd one stays.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json, sqlx};
use karb_module_appointments::Appointments;

fn moment(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    for (table, id, data) in [
        (
            "location",
            "l",
            json!({"name": "L", "timezone": "Asia/Tehran"}),
        ),
        (
            "service",
            "s",
            json!({"name": "S", "duration_min": 30, "location": "l"}),
        ),
        ("provider", "p", json!({"name": "P", "location": "l"})),
    ] {
        put(&s, table, id, &data.to_string()).await;
    }
    s
}

/// Writes a row as an old version or an import may have; whether the database took it.
async fn put(s: &Site, table: &str, id: &str, data: &str) -> bool {
    let sql = format!(
        "INSERT INTO appointments_{table} (id, search_key, version, data, created_by, created_at, updated_at)
         VALUES (?, '', 1, ?, 'x', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')"
    );
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data)
        .execute(s.pool());
    done.await.is_ok()
}

/// A booking of 14 December, `n` half hours after nine, as `status`.
fn booking(n: u32, status: &str) -> Value {
    let at = |n: u32| format!("2026-12-14T{:02}:{:02}:00.000Z", 6 + n / 2, n % 2 * 30);
    json!({
        "service": "s", "provider": "p", "location": "l", "location_mode": "in_person",
        "start_at": at(n), "end_at": at(n + 1), "local_date": "2026-12-14", "status": status,
        "hold_expires_at": if status == "held" { json!("2026-12-13T10:00:00.000Z") } else { Value::Null },
        "name": "n", "mobile": format!("0912000{n:04}"), "source": "web", "unit_ids": [],
        "tracking_code": format!("N-1405-{n:05}"),
        "switches": {
            "any_provider": true, "assignment": "earliest", "buffer_after_min": 0, "buffer_before_min": 0,
            "cancel_window_hours": 24, "closed_weekdays": ["fri"], "confirmation": "auto", "hold_min": 10,
            "horizon_days": 30, "location_modes": ["in_person"], "max_future_with_code": 3,
            "max_future_without_code": 1, "min_notice_min": 120, "online": true, "owner_alert": "both",
            "payment": "none", "reminder": true, "reminder_hour": 18, "self_cancel": false,
            "sms_code": true, "start_step_min": 30
        }
    })
}

/// What an old row may hold: the change, and whether the pass must leave it.
fn odd() -> Vec<(&'static str, &'static str, Value, bool)> {
    vec![
        ("an empty room", "unit_ids", json!([""]), false),
        ("a room with a space", "unit_ids", json!(["room 1"]), false),
        (
            "a room of 300 bytes",
            "unit_ids",
            json!(["x".repeat(300)]),
            false,
        ),
        ("a mobile that is a number", "mobile", json!(912), false),
        (
            "switches that don't parse",
            "switches",
            json!({"reminder": "yes"}),
            false,
        ),
        ("a mobile no site takes", "mobile", json!("12"), true),
        (
            "a start that is no moment",
            "start_at",
            json!("some day"),
            true,
        ),
        ("an end that is no moment", "end_at", json!("later"), true),
        (
            "an end before the start",
            "end_at",
            json!("2026-12-14T01:00:00.000Z"),
            true,
        ),
        ("an empty name", "name", json!(""), true),
        // As after the site's second language is switched off again.
        (
            "a number from abroad",
            "mobile",
            json!("+14155550123"),
            true,
        ),
        ("no name", "name", Value::Null, true),
        (
            "a buffer of a year",
            "switches.buffer_after_min",
            json!(525_600),
            true,
        ),
        ("another's time", "", Value::Null, true),
    ]
}

fn spoil(n: u32, status: &str, field: &str, value: &Value) -> Value {
    let mut b = booking(n, status);
    match field.split_once('.') {
        Some((group, field)) => b[group][field] = value.clone(),
        None if field.is_empty() => {
            b["start_at"] = json!("2026-12-14T20:00:00.000Z");
            b["end_at"] = json!("2026-12-14T20:30:00.000Z");
        }
        None => b[field] = value.clone(),
    }
    b
}

async fn pass(s: &Site, when: &str) -> Value {
    let answer = try_pass(s, when).await;
    answer.unwrap_or_else(|e| panic!("the pass stopped: {e}"))
}

async fn try_pass(s: &Site, when: &str) -> Result<Value, String> {
    let system = Actor {
        perms: vec!["appointment:system".into()],
        ..Actor::system()
    };
    let answer = s
        .run_at(&system, "appointment.run_due", json!({}), moment(when))
        .await;
    answer.map_err(|e| format!("{e:?}"))
}

/// Everything of booking `id` that the pass could leave behind.
async fn traces(s: &Site, id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for sql in [
        "SELECT version || data FROM appointments_booking WHERE id = ?",
        "SELECT cell_start FROM appointments_occupancy WHERE booking_id = ?",
        "SELECT key || run_at FROM appointments_job_at WHERE key LIKE '%:' || ?",
        "SELECT key || status FROM job_once WHERE key LIKE '%:' || ?",
        "SELECT event FROM event_log WHERE entity_id = ?",
        "SELECT o.body FROM outbox o JOIN appointments_booking b ON b.id = ?
         WHERE o.recipient = json_extract(b.data, '$.mobile')",
    ] {
        let rows = sqlx::query_scalar(sql).bind(id).fetch_all(s.pool()).await;
        out.extend::<Vec<String>>(rows.unwrap());
    }
    out
}

async fn texts_to(s: &Site, mobile: &str) -> usize {
    s.outbox().await.iter().filter(|m| m.1 == mobile).count()
}

#[tokio::test]
async fn one_odd_booking_takes_nobody_elses_reminder() {
    for (what, field, value, left) in odd() {
        let s = site().await;
        // Somebody holds the time that "another's time" asks for.
        let taken = "INSERT INTO appointments_occupancy VALUES ('p', '2026-12-14T20:10:00.000Z', 'z', 'work', NULL)";
        sqlx::query(taken).execute(s.pool()).await.unwrap();
        for n in [0, 1, 3, 4] {
            assert!(
                put(
                    &s,
                    "booking",
                    &format!("b{n}"),
                    &booking(n, "booked").to_string()
                )
                .await
            );
        }
        let bad = spoil(2, "booked", field, &value);
        assert!(put(&s, "booking", "b2", &bad.to_string()).await, "{what}");
        let before = traces(&s, "b2").await;

        let out = pass(&s, "2026-12-13T15:00:00Z").await;
        let good =
            [0, 1, 3, 4].map(|n| booking(n, "booked")["mobile"].as_str().unwrap().to_owned());
        for mobile in &good {
            assert_eq!(texts_to(&s, mobile).await, 1, "{what}: {out}");
        }
        assert_eq!(
            out["skipped"],
            if left { json!(1) } else { Value::Null },
            "{what}"
        );
        if left {
            assert_eq!(
                traces(&s, "b2").await,
                before,
                "{what}: something half stayed"
            );
        }
        // The next pass sends nobody a second one. When the odd one is all
        // there is, the job has failed: nobody would hear of it otherwise.
        match try_pass(&s, "2026-12-13T16:00:00Z").await {
            Ok(again) => assert_eq!((left, &again["reminded"]), (false, &json!(0)), "{what}"),
            Err(e) => assert!(left && e.contains("none of the bookings"), "{what}: {e}"),
        }
        for mobile in &good {
            assert_eq!(texts_to(&s, mobile).await, 1, "{what}: a second reminder");
        }
    }
}

#[tokio::test]
async fn one_odd_hold_keeps_no_other_hold_alive() {
    for (what, field, value, _) in odd() {
        let s = site().await;
        for n in [0, 1, 3, 4] {
            assert!(
                put(
                    &s,
                    "booking",
                    &format!("b{n}"),
                    &booking(n, "held").to_string()
                )
                .await
            );
        }
        let bad = spoil(2, "held", field, &value);
        assert!(put(&s, "booking", "b2", &bad.to_string()).await, "{what}");
        let before = traces(&s, "b2").await;
        let out = pass(&s, "2026-12-13T11:00:00Z").await;
        for n in [0, 1, 3, 4] {
            let row = s.get("booking", &format!("b{n}")).await.unwrap();
            assert_eq!(row["data"]["status"], "expired", "{what}: {out}");
        }
        let expired = s.get("booking", "b2").await.unwrap()["data"]["status"] == "expired";
        assert_eq!(out["skipped"].is_null(), expired, "{what}: {out}");
        assert_eq!(out["expired"], if expired { 5 } else { 4 }, "{what}");
        if !expired {
            assert_eq!(
                traces(&s, "b2").await,
                before,
                "{what}: something half stayed"
            );
        }
    }
}

/// None of the reminders went, though a hold lapsed and next week's booking is
/// sound: that is a failed job, and the other steps are done all the same.
#[tokio::test]
async fn a_step_of_which_none_went_is_a_failed_job() {
    let s = site().await;
    let odd = spoil(1, "booked", "name", &Value::Null);
    assert!(put(&s, "booking", "b1", &odd.to_string()).await);
    assert!(put(&s, "booking", "b2", &booking(2, "held").to_string()).await);
    let mut later = booking(3, "booked");
    for field in ["start_at", "end_at", "local_date"] {
        let day = later[field].as_str().unwrap().replace("12-14", "12-22");
        later[field] = json!(day);
    }
    assert!(put(&s, "booking", "b3", &later.to_string()).await);
    let out = try_pass(&s, "2026-12-13T15:00:00Z").await.unwrap_err();
    assert!(
        out.contains("[Remind]") && out.contains("left out: 1"),
        "{out}"
    );
    let held = s.get("booking", "b2").await.unwrap();
    assert_eq!(held["data"]["status"], "expired");
    let jobs: Vec<String> = sqlx::query_scalar("SELECT key FROM appointments_job_at")
        .fetch_all(s.pool())
        .await
        .unwrap();
    assert_eq!(jobs, ["remind:b3"]);
}

/// More odd ones than a pass has places, all before the good ones: they take
/// nobody's place, in this pass or the next.
#[tokio::test]
async fn many_odd_bookings_in_front_take_nobodys_place() {
    let s = site().await;
    for n in 0..620 {
        let mut bad = spoil(
            2,
            if n < 510 { "booked" } else { "held" },
            "name",
            &Value::Null,
        );
        bad["tracking_code"] = json!(format!("A-{n}"));
        assert!(put(&s, "booking", &format!("a{n:03}"), &bad.to_string()).await);
    }
    for n in [0, 1, 3] {
        assert!(
            put(
                &s,
                "booking",
                &format!("b{n}"),
                &booking(n, "booked").to_string()
            )
            .await
        );
    }
    assert!(put(&s, "booking", "c4", &booking(4, "held").to_string()).await);
    let out = pass(&s, "2026-12-13T15:00:00Z").await;
    assert_eq!(
        out,
        json!({"expired": 1, "reminded": 3, "slot_alerts": 0, "skipped": 620})
    );
}

/// A pass that finds everything as it left it writes nothing: the log is never
/// shortened, and there are twenty-four passes a day.
#[tokio::test]
async fn a_pass_with_nothing_to_do_writes_no_event() {
    let s = site().await;
    for n in 0..30 {
        let status = ["booked", "confirmed", "cancelled", "attended", "held"][n as usize % 5];
        let mut b = booking(n, status);
        if status == "held" {
            // Still held at every pass here.
            b["hold_expires_at"] = json!("2026-12-14T00:00:00.000Z");
        }
        assert!(put(&s, "booking", &format!("b{n:02}"), &b.to_string()).await);
    }
    let whole = async || -> Vec<String> {
        let mut out = Vec::new();
        for sql in [
            "SELECT seq || event FROM event_log ORDER BY seq",
            "SELECT id || version FROM appointments_booking ORDER BY id",
            "SELECT key || run_at || job_id FROM appointments_job_at ORDER BY key",
            "SELECT id || status FROM job_once ORDER BY id",
        ] {
            let rows = sqlx::query_scalar(sql).fetch_all(s.pool()).await;
            out.extend::<Vec<String>>(rows.unwrap());
        }
        out
    };
    // The first pass after an upgrade gives every booking its job.
    pass(&s, "2026-12-13T06:00:00Z").await;
    let after_first = whole().await;
    assert!(
        after_first
            .iter()
            .any(|row| row.contains("booking_jobs.synced"))
    );
    for hour in 7..14 {
        let out = pass(&s, &format!("2026-12-13T{hour:02}:00:00Z")).await;
        assert_eq!(out, json!({"expired": 0, "reminded": 0, "slot_alerts": 0}));
        assert_eq!(whole().await, after_first, "at {hour}");
    }
}

/// The database's own failure is no odd booking: the pass fails aloud.
#[tokio::test]
async fn a_failing_database_still_stops_the_pass() {
    let s = site().await;
    assert!(put(&s, "booking", "b1", &booking(1, "booked").to_string()).await);
    let before = traces(&s, "b1").await;
    for table in ["event_log", "outbox", "appointments_occupancy", "job_once"] {
        let sql = format!(
            "CREATE TRIGGER stop_{table} BEFORE INSERT ON {table} BEGIN SELECT RAISE(ABORT, 'no {table}'); END"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(s.pool())
            .await
            .unwrap();
        let system = Actor {
            perms: vec!["appointment:system".into()],
            ..Actor::system()
        };
        // In the evening a reminder is due; at noon it only wants its job.
        let when = if table == "job_once" {
            "2026-12-13T08:00:00Z"
        } else {
            "2026-12-13T15:00:00Z"
        };
        let answer = s
            .run_at(&system, "appointment.run_due", json!({}), moment(when))
            .await;
        let why = format!("{:?}", answer.expect_err(table));
        assert!(why.contains(&format!("no {table}")), "{table}: {why}");
        assert_eq!(
            traces(&s, "b1").await,
            before,
            "{table}: something half stayed"
        );
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TRIGGER stop_{table}")))
            .execute(s.pool())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_booking_that_holds_no_record_stops_nothing() {
    let s = site().await;
    assert!(
        !put(&s, "booking", "no", "{").await,
        "the database refuses what is no JSON"
    );
    for (n, data) in ["null", "7", "[]", "\"x\"", "{}"].iter().enumerate() {
        assert!(put(&s, "booking", &format!("odd{n}"), data).await);
        let record = "INSERT INTO appointments_job_at VALUES ('hold:' || ?, '2026-12-13T00:00:00.000Z', 'j')";
        let record = sqlx::query(record).bind(format!("odd{n}"));
        record.execute(s.pool()).await.unwrap();
    }
    assert!(put(&s, "booking", "b1", &booking(1, "booked").to_string()).await);
    let out = pass(&s, "2026-12-13T15:00:00Z").await;
    assert_eq!(
        (&out["reminded"], &out["skipped"]),
        (&json!(1), &Value::Null)
    );
    let records: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_job_at")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(records, 0, "nobody wants them");
}
