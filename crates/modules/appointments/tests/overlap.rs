//! The occupancy grid: the database itself refuses overlapping bookings,
//! whatever path writes them (here the generic `booking.create/update/delete`).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;
use std::sync::Arc;

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

struct Clinic {
    loc: String,
    svc: String,
    p1: String,
    p2: String,
}

async fn clinic(s: &Site) -> Clinic {
    let loc = s
        .create("location", json!({"name": "کلینیک"}))
        .await
        .unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
        )
        .await
        .unwrap();
    let p1 = s
        .create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap();
    let p2 = s
        .create("provider", json!({"name": "دکتر ب", "location": loc}))
        .await
        .unwrap();
    Clinic { loc, svc, p1, p2 }
}

fn booking(c: &Clinic, provider: &str, start: &str, end: &str) -> Value {
    json!({
        "service": c.svc, "provider": provider, "location": c.loc,
        "location_mode": "in_person", "start_at": start, "end_at": end,
        "local_date": "2026-12-20", "status": "booked",
        "name": "مریم", "mobile": "09123456789", "source": "web"
    })
}

fn with_buffers(mut b: Value, before: u32, after: u32) -> Value {
    b["switches"] = json!({"buffer_before_min": before, "buffer_after_min": after});
    b
}

/// `(cell_start, kind)` of one booking, in time order.
async fn cells_of(s: &Site, booking: &str) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT cell_start, kind FROM appointments_occupancy WHERE booking_id = ? ORDER BY cell_start",
    )
    .bind(booking)
    .fetch_all(s.pool())
    .await
    .unwrap()
}

async fn count(s: &Site, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(s.pool()).await.unwrap()
}

#[tokio::test]
async fn booking_writes_work_and_buffer_cells() {
    let s = site().await;
    let c = clinic(&s).await;
    let b = with_buffers(
        booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
        10,
        5,
    );
    let id = s.create("booking", b).await.unwrap();
    let cells = cells_of(&s, &id).await;
    let kinds: Vec<&str> = cells.iter().map(|(_, k)| k.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "buffer", "buffer", "work", "work", "work", "work", "work", "work", "buffer"
        ]
    );
    assert_eq!(cells[0].0, "2026-12-20T05:50:00.000Z");
    assert_eq!(cells[2].0, "2026-12-20T06:00:00.000Z");
    assert_eq!(cells[8].0, "2026-12-20T06:30:00.000Z");
}

#[tokio::test]
async fn overlapping_booking_on_same_provider_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    s.create(
        "booking",
        booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
    )
    .await
    .unwrap();
    let err = s
        .create(
            "booking",
            booking(&c, &c.p1, "2026-12-20T06:25:00Z", "2026-12-20T06:55:00Z"),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("slot.taken"), "{err:?}");
    assert_eq!(s.list("booking").await.len(), 1, "no row written");
}

#[tokio::test]
async fn buffer_cell_blocks_a_neighbour() {
    let s = site().await;
    let c = clinic(&s).await;
    s.create(
        "booking",
        with_buffers(
            booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
            0,
            10,
        ),
    )
    .await
    .unwrap();
    let err = s
        .create(
            "booking",
            booking(&c, &c.p1, "2026-12-20T06:35:00Z", "2026-12-20T07:05:00Z"),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("slot.taken"), "{err:?}");
    // Right after the buffer is free.
    s.create(
        "booking",
        booking(&c, &c.p1, "2026-12-20T06:40:00Z", "2026-12-20T07:10:00Z"),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn different_providers_do_not_collide() {
    let s = site().await;
    let c = clinic(&s).await;
    for p in [&c.p1, &c.p2] {
        s.create(
            "booking",
            booking(&c, p, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
        )
        .await
        .unwrap();
    }
    assert_eq!(
        count(&s, "SELECT COUNT(*) FROM appointments_occupancy").await,
        12
    );
}

#[tokio::test]
async fn shared_unit_collides_across_providers() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut a = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    a["unit_ids"] = json!(["chair-1"]);
    s.create("booking", a).await.unwrap();
    let mut b = booking(&c, &c.p2, "2026-12-20T06:15:00Z", "2026-12-20T06:45:00Z");
    b["unit_ids"] = json!(["chair-1"]);
    let err = s.create("booking", b).await.unwrap_err();
    assert!(err.to_string().contains("slot.taken"), "{err:?}");
}

#[tokio::test]
async fn expired_hold_cells_are_reclaimed() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut held = booking(&c, &c.p1, "2030-01-01T06:00:00Z", "2030-01-01T06:30:00Z");
    held["status"] = json!("held");
    held["hold_expires_at"] = json!("2020-01-01T00:00:00Z");
    let h = s.create("booking", held).await.unwrap();
    let cells = cells_of(&s, &h).await;
    assert_eq!(cells.len(), 6);
    let expires: Option<String> = sqlx::query_scalar(
        "SELECT expires_at FROM appointments_occupancy WHERE booking_id = ? LIMIT 1",
    )
    .bind(&h)
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert_eq!(expires.as_deref(), Some("2020-01-01T00:00:00.000Z"));
    // The hold has lapsed: a new booking on the same slot takes its cells.
    let id = s
        .create(
            "booking",
            booking(&c, &c.p1, "2030-01-01T06:00:00Z", "2030-01-01T06:30:00Z"),
        )
        .await
        .unwrap();
    assert!(cells_of(&s, &h).await.is_empty());
    assert_eq!(cells_of(&s, &id).await.len(), 6);
}

#[tokio::test]
async fn live_hold_blocks() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut held = booking(&c, &c.p1, "2030-01-01T06:00:00Z", "2030-01-01T06:30:00Z");
    held["status"] = json!("held");
    held["hold_expires_at"] = json!("2999-01-01T00:00:00Z");
    s.create("booking", held).await.unwrap();
    let err = s
        .create(
            "booking",
            booking(&c, &c.p1, "2030-01-01T06:00:00Z", "2030-01-01T06:30:00Z"),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("slot.taken"), "{err:?}");
}

#[tokio::test]
async fn cancel_frees_cells() {
    let s = site().await;
    let c = clinic(&s).await;
    let b = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    let id = s.create("booking", b.clone()).await.unwrap();
    assert_eq!(cells_of(&s, &id).await.len(), 6);
    let mut cancelled = b.clone();
    cancelled["status"] = json!("cancelled");
    s.run(
        "booking.update",
        json!({"id": id, "version": 1, "data": cancelled}),
    )
    .await
    .unwrap();
    assert!(cells_of(&s, &id).await.is_empty());
    // The slot is bookable again.
    s.create("booking", b).await.unwrap();
}

#[tokio::test]
async fn moving_a_booking_moves_its_cells() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = s
        .create(
            "booking",
            booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
        )
        .await
        .unwrap();
    // A move that overlaps its own old slot is fine.
    let moved = booking(&c, &c.p1, "2026-12-20T06:15:00Z", "2026-12-20T06:45:00Z");
    s.run(
        "booking.update",
        json!({"id": id, "version": 1, "data": moved}),
    )
    .await
    .unwrap();
    let cells = cells_of(&s, &id).await;
    assert_eq!(cells.len(), 6);
    assert_eq!(cells[0].0, "2026-12-20T06:15:00.000Z");
}

/// A date out of range is refused, at both edges, whatever the status; the
/// last one within is stored, with all that is kept free around it.
#[tokio::test]
async fn a_date_out_of_range_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    for (from, to, good) in [
        ("2262-04-10T23:00:00Z", "2262-04-10T23:30:00Z", true),
        ("2262-04-11T00:00:00Z", "2262-04-11T00:30:00Z", false),
        ("1677-09-22T00:30:00Z", "1677-09-22T01:00:00Z", true),
        ("1677-09-22T00:00:00Z", "1677-09-22T00:30:00Z", false),
        (
            "9999-12-31T23:00:00-12:00",
            "9999-12-31T23:30:00-12:00",
            false,
        ),
    ] {
        for status in ["booked", "cancelled"] {
            let mut b = with_buffers(booking(&c, &c.p1, from, to), 240, 240);
            b["status"] = json!(status);
            let made = s.create("booking", b).await;
            assert_eq!(made.is_ok(), good, "{from} {status}: {made:?}");
            if let Err(e) = made {
                assert!(field_error(&e, "/start_at"), "{from}: {e:?}");
            }
        }
    }
    // An end out of range is the end's fault.
    let late = booking(&c, &c.p1, "2262-04-10T23:30:00Z", "2262-04-11T00:30:00Z");
    let late = s.create("booking", late).await.unwrap_err();
    assert!(field_error(&late, "/end_at"), "{late:?}");
    for (n, until, good) in [
        (1, "9999-12-31T23:59:59Z", true),
        (2, "9999-12-31T23:59:59-00:01", false),
        (3, "0000-01-01T00:00:00Z", true),
        (4, "0000-01-01T00:00:00+00:01", false),
    ] {
        let at = |m: &str| format!("2026-12-20T{:02}:{m}:00Z", 5 + n);
        let mut held = booking(&c, &c.p1, &at("00"), &at("30"));
        held["status"] = json!("held");
        held["hold_expires_at"] = json!(until);
        let made = s.create("booking", held).await;
        assert_eq!(made.is_ok(), good, "{until}: {made:?}");
        if let Err(e) = made {
            assert!(field_error(&e, "/hold_expires_at"), "{until}: {e:?}");
        }
    }
    // The day view takes a year of four digits.
    for (day, good) in [
        ("9999-12-31", true),
        ("0000-01-01", true),
        ("+10000-01-01", false),
        ("-0001-12-31", false),
    ] {
        let view = s.run("appointment.day", json!({"date": day})).await;
        assert_eq!(view.is_ok(), good, "{day}: {view:?}");
    }
}

/// The rooms of a booking are free text in the generic form: what it lets in,
/// the grid takes.
#[tokio::test]
async fn what_the_form_lets_in_the_grid_takes() {
    let s = site().await;
    let c = clinic(&s).await;
    let long = "x".repeat(3_000);
    let odd = [
        "",
        " ",
        "room 1",
        "اتاق ۱",
        "a\nb\"\\",
        "a\0b",
        long.as_str(),
    ];
    for (n, unit) in odd.iter().enumerate() {
        let at = |m: &str| format!("2026-12-20T{:02}:{m}:00Z", 5 + n);
        let mut whole = booking(&c, &c.p1, &at("00"), &at("30"));
        whole["unit_ids"] = json!([unit]);
        let id = s.create("booking", whole.clone()).await;
        let id = id.unwrap_or_else(|e| panic!("{unit:?}: {e:?}"));
        assert_eq!(cells_of(&s, &id).await.len(), 12, "{unit:?}");
        // The room is taken for the others too.
        whole["provider"] = json!(c.p2);
        let twice = s.create("booking", whole).await.unwrap_err();
        assert!(format!("{twice:?}").contains("slot.taken"), "{twice:?}");
        s.run("booking.delete", json!({"id": id, "version": 1}))
            .await
            .unwrap();
    }
    assert_eq!(
        count(&s, "SELECT COUNT(*) FROM appointments_occupancy").await,
        0
    );
}

/// Everything the hooks write, and the records themselves.
async fn whole(s: &Site) -> Vec<String> {
    let mut out = Vec::new();
    for sql in [
        "SELECT calendar_id || cell_start || booking_id || kind FROM appointments_occupancy ORDER BY 1",
        "SELECT key || run_at || job_id FROM appointments_job_at ORDER BY 1",
        "SELECT id || status || run_at FROM job_once ORDER BY 1",
        "SELECT id || version || data FROM appointments_booking ORDER BY 1",
    ] {
        let rows = sqlx::query_scalar(sql).fetch_all(s.pool()).await;
        out.extend::<Vec<String>>(rows.unwrap());
    }
    out
}

#[tokio::test]
async fn one_taken_cell_of_many_leaves_everything_as_it_was() {
    let s = site().await;
    let c = clinic(&s).await;
    let of = |p, from: &str, to: &str| {
        let at = |t: &str| format!("2026-12-20T{t}:00Z");
        let mut held = booking(&c, p, &at(from), &at(to));
        held["status"] = json!("held");
        held["hold_expires_at"] = json!(format!("2099-01-01T{to}:00Z"));
        held
    };
    s.create("booking", of(&c.p1, "10:00", "10:30"))
        .await
        .unwrap();
    let mine = s.create("booking", of(&c.p1, "06:00", "06:30"));
    let mine = mine.await.unwrap();
    let before = whole(&s).await;
    assert_eq!(
        before.len(),
        12 + 2 + 2 + 2,
        "cells, records, jobs, bookings"
    );
    // Its last cell alone is another's; every cell before it is free.
    let long = of(&c.p1, "08:00", "10:05");
    let made = s.create("booking", long.clone()).await.unwrap_err();
    let move_it = json!({"id": mine, "version": 1, "data": long});
    let moved = s.run("booking.update", move_it).await.unwrap_err();
    for refused in [made, moved] {
        assert!(format!("{refused:?}").contains("slot.taken"), "{refused:?}");
    }
    assert_eq!(whole(&s).await, before);
}

#[tokio::test]
async fn delete_frees_cells() {
    let s = site().await;
    let c = clinic(&s).await;
    let id = s
        .create(
            "booking",
            booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
        )
        .await
        .unwrap();
    s.run("booking.delete", json!({"id": id, "version": 1}))
        .await
        .unwrap();
    assert!(cells_of(&s, &id).await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_holds_exactly_one_wins() {
    let s = Arc::new(site().await);
    let c = Arc::new(clinic(&s).await);
    let mut tasks = vec![];
    for i in 0..20u32 {
        let s = s.clone();
        let c = c.clone();
        tasks.push(tokio::spawn(async move {
            // Every one overlaps 06:15–06:20.
            let start = format!("2026-12-20T06:{:02}:00Z", 15 - (i % 4) * 5);
            let end = format!("2026-12-20T06:{:02}:00Z", 20 + (i % 3) * 5);
            s.create("booking", booking(&c, &c.p1, &start, &end)).await
        }));
    }
    let mut ok = 0;
    for t in tasks {
        match t.await.unwrap() {
            Ok(_) => ok += 1,
            Err(e) => {
                let text = e.to_string();
                assert!(
                    text.contains("slot.taken") || text.contains("busy") || text.contains("locked"),
                    "{e:?}"
                );
            }
        }
    }
    assert_eq!(ok, 1);
    assert_eq!(s.list("booking").await.len(), 1);
}

#[tokio::test]
async fn idempotency_key_is_unique() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut a = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    a["idempotency_key"] = json!("k-1");
    s.create("booking", a).await.unwrap();
    let mut b = booking(&c, &c.p2, "2026-12-20T08:00:00Z", "2026-12-20T08:30:00Z");
    b["idempotency_key"] = json!("k-1");
    let err = s.create("booking", b.clone()).await.unwrap_err();
    assert!(matches!(err, CommandError::Other(_)), "{err:?}");
    assert_eq!(s.list("booking").await.len(), 1);
    // No key at all never collides.
    b["idempotency_key"] = Value::Null;
    s.create("booking", b.clone()).await.unwrap();
    b["start_at"] = json!("2026-12-20T09:00:00Z");
    b["end_at"] = json!("2026-12-20T09:30:00Z");
    s.create("booking", b).await.unwrap();
}

#[tokio::test]
async fn tracking_code_is_unique_when_set() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut a = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    a["tracking_code"] = json!("T1");
    s.create("booking", a).await.unwrap();
    let mut b = booking(&c, &c.p2, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    b["tracking_code"] = json!("T1");
    assert!(s.create("booking", b).await.is_err());
}

#[tokio::test]
async fn only_one_booking_settings_row() {
    let s = site().await;
    s.create("booking_settings", json!({"key": "site", "hold_min": 15}))
        .await
        .unwrap();
    let err = s
        .create("booking_settings", json!({"key": "site", "hold_min": 20}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Other(_)), "{err:?}");
    assert_eq!(s.list("booking_settings").await.len(), 1);
}

#[test]
fn cells_floor_the_start_and_ceil_the_end() {
    use chrono::{TimeZone, Utc};
    use karb_module_appointments::occupancy::cells;
    let at = |h, m| Utc.with_ymd_and_hms(2026, 12, 20, h, m, 0).unwrap();
    let c = cells(at(6, 2), at(6, 13), 3, 0);
    let got: Vec<(String, &str)> = c
        .iter()
        .map(|(t, k)| (t.format("%H:%M").to_string(), *k))
        .collect();
    assert_eq!(
        got,
        [
            ("05:55".to_owned(), "buffer"),
            ("06:00".to_owned(), "work"),
            ("06:05".to_owned(), "work"),
            ("06:10".to_owned(), "work"),
        ]
    );
}

#[tokio::test]
async fn is_free_sees_live_cells_and_ignores_lapsed_holds() {
    use chrono::{DateTime, Utc};
    use karb_module_appointments::occupancy::{cells, is_free};
    let s = site().await;
    let c = clinic(&s).await;
    s.create(
        "booking",
        booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
    )
    .await
    .unwrap();
    let mut held = booking(&c, &c.p2, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    held["status"] = json!("held");
    held["hold_expires_at"] = json!("2026-12-20T05:00:00Z");
    s.create("booking", held).await.unwrap();
    let t = |v: &str| DateTime::parse_from_rfc3339(v).unwrap().with_timezone(&Utc);
    let now = t("2026-12-20T05:10:00Z");
    let probe = cells(t("2026-12-20T06:25:00Z"), t("2026-12-20T06:35:00Z"), 0, 0);
    let mut conn = s.pool().acquire().await.unwrap();
    assert!(
        !is_free(&mut conn, std::slice::from_ref(&c.p1), &probe, now)
            .await
            .unwrap()
    );
    assert!(
        is_free(&mut conn, std::slice::from_ref(&c.p2), &probe, now)
            .await
            .unwrap()
    );
    let later = cells(t("2026-12-20T06:30:00Z"), t("2026-12-20T06:40:00Z"), 0, 0);
    assert!(
        is_free(&mut conn, std::slice::from_ref(&c.p1), &later, now)
            .await
            .unwrap()
    );
}

fn field_error(err: &CommandError, pointer: &str) -> bool {
    matches!(err, CommandError::Invalid(_)) && format!("{err:?}").contains(pointer)
}

#[tokio::test]
async fn booking_longer_than_a_day_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    let err = s
        .create(
            "booking",
            booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2030-12-20T06:00:00Z"),
        )
        .await
        .unwrap_err();
    assert!(field_error(&err, "/data/end_at"), "{err:?}");
    // Exactly a day is allowed.
    s.create(
        "booking",
        booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-21T06:00:00Z"),
    )
    .await
    .unwrap();
    assert_eq!(
        count(&s, "SELECT COUNT(*) FROM appointments_occupancy").await,
        288
    );
}

#[tokio::test]
async fn buffer_over_240_minutes_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    for (before, after) in [(241, 0), (0, 241), (0, u32::MAX)] {
        let b = with_buffers(
            booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
            before,
            after,
        );
        let err = s.create("booking", b).await.unwrap_err();
        assert!(field_error(&err, "/data/switches"), "{err:?}");
    }
    let ok = with_buffers(
        booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z"),
        240,
        240,
    );
    s.create("booking", ok).await.unwrap();
    assert_eq!(s.list("booking").await.len(), 1);
}

#[tokio::test]
async fn held_without_expiry_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut held = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    held["status"] = json!("held");
    let err = s.create("booking", held).await.unwrap_err();
    assert!(field_error(&err, "/data/hold_expires_at"), "{err:?}");
    assert_eq!(
        count(&s, "SELECT COUNT(*) FROM appointments_occupancy").await,
        0
    );
}

#[tokio::test]
async fn malformed_hold_expiry_is_refused() {
    let s = site().await;
    let c = clinic(&s).await;
    let mut held = booking(&c, &c.p1, "2026-12-20T06:00:00Z", "2026-12-20T06:30:00Z");
    held["status"] = json!("held");
    held["hold_expires_at"] = json!("tomorrow");
    let err = s.create("booking", held).await.unwrap_err();
    assert!(field_error(&err, "/data/hold_expires_at"), "{err:?}");
    assert!(s.list("booking").await.is_empty());
}

#[test]
fn cells_refuse_oversize_input() {
    use chrono::{TimeZone, Utc};
    use karb_module_appointments::occupancy::cells;
    let at = |y| Utc.with_ymd_and_hms(y, 1, 1, 0, 0, 0).unwrap();
    assert!(cells(at(2026), at(2030), 0, 0).is_empty());
    assert!(cells(at(2026), at(2026) + chrono::Duration::minutes(30), 0, 241).is_empty());
}
