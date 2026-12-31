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
            // The command's every field but the mobile: a column of today's page
            // would else be lost without a word.
            let mut fields: Vec<&String> = whole.as_object().unwrap().keys().collect();
            fields.retain(|f| *f != "mobile");
            assert_eq!(row.as_object().unwrap().keys().collect::<Vec<_>>(), fields);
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

/// Two doctors, a service, weekly hours, and five bookings of one day: one with
/// its reminder on the way, one that needed none.
async fn clinic(s: &Site, day: &str) {
    let place = json!({"name": "مطب", "timezone": "Asia/Tehran"});
    put(s, "appointments_location", "l", place).await;
    let service = json!({"name": "معاینه", "duration_min": 30, "location": "l", "active": true});
    put(s, "appointments_service", "v", service).await;
    for (id, name) in [("p", "دکتر الف"), ("q", "دکتر ب")] {
        let doctor = json!({"name": name, "title": "متخصص", "location": "l", "active": true});
        put(s, "appointments_provider", id, doctor).await;
        let gives = json!({"provider": id, "service": "v"});
        put(s, "appointments_provider_service", &format!("g{id}"), gives).await;
    }
    for (n, (who, weekday, start, end)) in [
        ("p", "sat", "09:00", "12:00"),
        ("p", "sat", "16:00", "19:00"),
        ("p", "sun", "09:00", "12:00"),
        ("q", "sat", "10:00", "13:00"),
    ]
    .into_iter()
    .enumerate()
    {
        let rule = json!({"provider": who, "weekday": weekday, "start": start, "end": end});
        put(s, "appointments_availability_rule", &format!("r{n}"), rule).await;
    }
    for (n, (who, status, reminder)) in [
        ("p", "booked", json!({"outbox_id": "o1"})),
        ("p", "attended", json!({"reason": "approval"})),
        ("p", "pending_approval", json!({})),
        ("q", "confirmed", Value::Null),
        ("q", "cancelled", Value::Null),
    ]
    .into_iter()
    .enumerate()
    {
        let data = json!({"provider": who, "service": "v", "location": "l", "status": status,
            "name": format!("بیمار {n}"), "mobile": "09120000001", "local_date": day,
            "tracking_code": format!("T{n}"), "reminder": reminder,
            "start_at": format!("{day}T0{}:00:00Z", n + 5),
            "end_at": format!("{day}T0{}:30:00Z", n + 5)});
        put(s, "appointments_booking", &format!("b{n}"), data).await;
    }
    let sql = "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
        VALUES ('o1', 'sms', '09120000001', '', 'sent', ?1, ?1)";
    let sent = sqlx::query(sql).bind("2026-12-20T00:00:00.000Z");
    sent.execute(&s.pool).await.unwrap();
}

/// The rows of `all` whose `field` is `id`.
fn of<'a>(all: &'a Value, field: &str, id: &Value) -> Vec<&'a Value> {
    let all = all.as_array().unwrap().iter();
    all.filter(|r| &r[field] == id).collect()
}

/// The board of a day laid flat holds what the command's nested answer holds.
#[tokio::test]
async fn a_day_laid_flat_is_the_commands_day() {
    let s = Site::new().await;
    let day = "2027-01-09";
    clinic(&s, day).await;
    for (query, input) in [
        (String::new(), json!({"date": day})),
        (
            "&location=l".to_owned(),
            json!({"date": day, "location": "l"}),
        ),
        (
            "&location=x".to_owned(),
            json!({"date": day, "location": "x"}),
        ),
    ] {
        let said = s.run("appointment.day", input).await;
        let got = s
            .given(&format!("appointments.day?date={day}{query}"))
            .await;
        assert_eq!(got["day"]["date_label"], said["date_label"]);
        assert_eq!(got["day"]["provider_label"], said["provider_label"]);
        let doctors = said["providers"].as_array().unwrap();
        assert_eq!(got["providers"].as_array().unwrap().len(), doctors.len());
        let mut seen = 0;
        for (doctor, flat) in doctors.iter().zip(got["providers"].as_array().unwrap()) {
            assert_eq!(
                (&flat["id"], &flat["name"]),
                (&doctor["id"], &doctor["name"])
            );
            let theirs = of(&got["bookings"], "provider", &doctor["id"]);
            let bookings = doctor["bookings"].as_array().unwrap();
            assert_eq!(theirs.len(), bookings.len(), "{query}");
            for (flat, b) in theirs.iter().zip(bookings) {
                seen += 1;
                for (field, value) in b.as_object().unwrap() {
                    match field.as_str() {
                        "allowed" => {
                            let to = of(&got["moves"], "booking", &b["id"]);
                            let to: Vec<&Value> = to.iter().map(|m| &m["status"]).collect();
                            assert_eq!(to, value.as_array().unwrap().iter().collect::<Vec<_>>());
                        }
                        "reminder" => {
                            assert_eq!(flat["reminded"], !value.is_null());
                            assert_eq!(flat["reminder_stage"], value["message"]["stage"]);
                            assert_eq!(flat["reminder_why"], value["message"]["why"]);
                            assert_eq!(flat["reminder_reason"], value["reason"]);
                        }
                        _ => assert_eq!(&flat[field], value, "{field}"),
                    }
                }
            }
        }
        assert_eq!(got["bookings"].as_array().unwrap().len(), seen);
    }
    let got = s.given(&format!("appointments.day?date={day}")).await;
    assert_eq!(got["bookings"].as_array().unwrap().len(), 4, "{got}");
    assert_eq!(got["bookings"][0]["reminder_stage"], "sent");
    assert_eq!(got["bookings"][1]["reminder_reason"], "approval");
    assert!(!got["moves"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_weekly_hours_laid_flat_are_the_commands() {
    let s = Site::new().await;
    clinic(&s, "2027-01-09").await;
    let said = s.run("appointment.hours.get", json!({})).await;
    let got = s.given("appointments.hours").await;
    for field in ["same", "extra_openings", "inactive_with_hours"] {
        assert_eq!(got["week"][field], said[field], "{field}");
    }
    let mut back = vec![];
    for (p, flat) in said["providers"]
        .as_array()
        .unwrap()
        .iter()
        .zip(got["providers"].as_array().unwrap())
    {
        for field in ["id", "name", "dated_rules"] {
            assert_eq!(flat[field], p[field]);
        }
        for d in p["days"].as_array().unwrap() {
            for r in d["ranges"].as_array().unwrap() {
                back.push(json!({"provider": p["id"], "weekday": d["weekday"],
                    "start": r["start"], "end": r["end"]}));
            }
        }
    }
    assert_eq!(back.len(), 4);
    assert_eq!(got["ranges"], Value::Array(back));
}

/// The booking dialog's steps: services, then who gives one, then a day's times.
#[tokio::test]
async fn free_times_are_the_staffs_view_of_the_command() {
    let s = Site::new().await;
    clinic(&s, "2027-01-09").await;
    // A Saturday ahead, whatever today is.
    let mut day = Utc::now().date_naive() + Duration::days(8);
    while day.format("%a").to_string() != "Sat" {
        day += Duration::days(1);
    }
    let day = day.to_string();
    for (query, input) in [
        (String::new(), json!({})),
        ("?service=v".to_owned(), json!({"service": "v"})),
        (
            "?service=v&provider=any".to_owned(),
            json!({"service": "v", "provider": "any"}),
        ),
        (
            format!("?service=v&provider=q&day={day}"),
            json!({"service": "v", "provider": "q", "day": day}),
        ),
        ("?service=gone".to_owned(), json!({"service": "gone"})),
    ] {
        let mut input = input;
        input["staff"] = json!(true);
        let said = s.run("appointment.find_slots", input).await;
        let got = s.given(&format!("appointments.slots{query}")).await;
        for (field, value) in got["free"].as_object().unwrap() {
            let theirs = match field.as_str() {
                "nothing_free" => "empty_note",
                same => same,
            };
            assert_eq!(value, &said[theirs], "{query} {field}");
        }
        for part in ["services", "providers", "slots"] {
            let (flat, whole) = (
                got[part].as_array().unwrap(),
                said[part].as_array().unwrap(),
            );
            assert_eq!(flat.len(), whole.len(), "{query} {part}");
            for (flat, whole) in flat.iter().zip(whole) {
                for (field, value) in flat.as_object().unwrap() {
                    assert_eq!(value, &whole[field], "{query} {part} {field}");
                }
            }
        }
        if query.contains("day=") {
            assert!(got["slots"].as_array().unwrap().len() > 1, "{got}");
        }
    }
}

#[tokio::test]
async fn the_three_are_refused_as_their_commands_are() {
    let s = Site::new().await;
    for name in [
        "appointments.day",
        "appointments.day?date=x",
        "appointments.slots?day=x",
    ] {
        assert_eq!(s.read(&s.boss, name).await.0, 422, "{name}");
    }
    let all = [
        "appointments.day?date=2027-01-09",
        "appointments.hours",
        "appointments.slots",
    ];
    for name in all {
        assert_eq!(s.read(&s.boss, name).await.0, 200, "{name}");
        assert_eq!(s.read(&s.writer, name).await.0, 403, "{name}");
        assert_eq!(s.read("", name).await.0, 401, "{name}");
    }
    let off = json!({"module": "appointments", "enabled": false});
    s.run("modules.set_enabled", off).await;
    for name in all {
        assert_eq!(s.read(&s.boss, name).await.0, 404, "{name}");
    }
}

#[tokio::test]
async fn closures_are_those_not_over_by_the_sites_day_with_the_calendars_name() {
    let s = Site::new().await;
    let read = "appointments.closures";
    assert_eq!(s.given(read).await, json!({"closures": []}));
    put(
        &s,
        "appointments_provider",
        "p",
        json!({"name": "دکتر نمونه", "location": "l"}),
    )
    .await;
    // The site keeps Tehran's day, three and a half hours ahead of UTC.
    let today = (Utc::now() + Duration::minutes(210)).date_naive();
    let day = |n: i64| (today + Duration::days(n)).to_string();
    for (id, from, until, more) in [
        ("over", day(-3), day(-1), json!({})),
        ("last", day(-2), day(0), json!({"note": "یادداشت نمونه"})),
        (
            "next",
            day(5),
            day(6),
            json!({"provider": "p", "kind": "open"}),
        ),
    ] {
        let mut data = json!({"location": "l", "from": from, "until": until, "kind": "closed"});
        data.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        put(&s, "appointments_availability_override", id, data).await;
    }
    let got = s.given(read).await;
    let want = json!({"closures": [
        {"id": "last", "version": 1, "from": day(-2), "until": day(0), "scope": "everybody", "calendar": "",
         "kind": "closed", "note": "یادداشت نمونه"},
        {"id": "next", "version": 1, "from": day(5), "until": day(6), "scope": "provider", "calendar": "دکتر نمونه",
         "kind": "open", "note": ""},
    ]});
    assert_eq!(got, want);
    assert_eq!(s.read(&s.writer, read).await.0, 403);
    assert_eq!(s.read("", read).await.0, 401);
}
