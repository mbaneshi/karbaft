//! The bookings ahead or past as a dashboard page reads them: what the command
//! says, to whom it says it, without the mobile.
#![cfg(feature = "appointments")]

mod read_site;

use chrono::{Duration, Utc};
use read_site::Site;
use serde_json::{Value, json};

const READ: &str = "appointments.upcoming";

/// A booking `hours` from now of an invented patient.
async fn book(s: &Site, id: &str, hours: i64, status: &str) {
    let start = Utc::now() + Duration::hours(hours);
    let end = start + Duration::minutes(30);
    let data = json!({"provider": "p", "service": "v", "location": "l", "status": status,
        "name": format!("بیمار نمونه {id}"), "mobile": "09120000001",
        "tracking_code": format!("T{id}"), "local_date": start.date_naive().to_string(),
        "start_at": start.to_rfc3339(), "end_at": end.to_rfc3339()});
    put(s, "appointments_booking", id, data).await;
}

async fn put(s: &Site, table: &str, id: &str, data: Value) {
    let sql = format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(id);
    row.bind(data.to_string()).execute(&s.pool).await.unwrap();
}

#[tokio::test]
async fn the_read_says_what_the_command_says_without_the_mobile() {
    let s = Site::new().await;
    let none = json!({"ahead": {"waiting": 0}, "bookings": []});
    assert_eq!(s.given(READ).await, none);

    put(
        &s,
        "appointments_provider",
        "p",
        json!({"name": "دکتر نمونه"}),
    )
    .await;
    put(&s, "appointments_service", "v", json!({"name": "معاینه"})).await;
    let place = json!({"name": "مطب", "timezone": "Asia/Tehran"});
    put(&s, "appointments_location", "l", place).await;
    for (id, hours, status) in [
        ("a", 30, "booked"),
        ("b", 5, "pending_approval"),
        ("c", 50, "cancelled"),
        ("d", -5, "attended"),
        ("e", -30, "no_show"),
        ("f", 6, "held"),
    ] {
        book(&s, id, hours, status).await;
    }

    for (query, input, ids) in [
        ("", json!({}), vec!["b", "a", "c"]),
        ("?live=true", json!({"live": true}), vec!["b", "a"]),
        ("?past=true", json!({"past": true}), vec!["d", "e"]),
        ("?past=false&limit=1", json!({"limit": 1}), vec!["b"]),
    ] {
        let said = s.run("appointment.upcoming", input).await;
        let got = s.given(&format!("{READ}{query}")).await;
        let rows = got["bookings"].as_array().unwrap();
        let got_ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
        assert_eq!(got_ids, ids, "{query}");
        for (row, whole) in rows.iter().zip(said["bookings"].as_array().unwrap()) {
            assert_eq!(whole["mobile"], "09120000001");
            for (field, value) in row.as_object().unwrap() {
                assert_eq!(value, &whole[field], "{query} {field}");
            }
        }
        assert_eq!(got["ahead"]["waiting"], said["waiting"]);
        assert!(!got.to_string().contains("0912"), "{got}");
    }
    let first = &s.given(READ).await["bookings"][0];
    assert_eq!(first["service"], "معاینه");
    assert_eq!(first["provider"], "دکتر نمونه");
}

#[tokio::test]
async fn the_read_is_refused_as_the_command_is() {
    let s = Site::new().await;
    for query in ["past=yes", "limit=-1", "limit=x", "zz=1"] {
        let (status, _) = s.read(&s.boss, &format!("{READ}?{query}")).await;
        assert_eq!(status, 422, "{query}");
    }
    assert_eq!(s.read(&s.writer, READ).await.0, 403);
    assert_eq!(s.read("", READ).await.0, 401);
    let off = json!({"module": "appointments", "enabled": false});
    s.run("modules.set_enabled", off).await;
    let (status, out) = s.read(&s.boss, READ).await;
    assert_eq!((status, &out["code"]), (404, &json!("module.disabled")));
}
