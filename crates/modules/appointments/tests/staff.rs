//! The receptionist's commands: book, reschedule, set_status and the day view.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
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
    p2: String,
}

/// One location, a 30-minute service, two linked doctors, all open
/// 09:00–12:00 every day but Friday.
async fn clinic(s: &Site, service_extra: Value) -> Clinic {
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
        )
        .await
        .unwrap();
    let mut svc = json!({"name": "ویزیت", "duration_min": 30, "location": loc});
    for (k, v) in service_extra.as_object().unwrap() {
        svc[k] = v.clone();
    }
    let svc = s.create("service", svc).await.unwrap();
    let mut ps = vec![];
    for n in ["دکتر الف", "دکتر ب"] {
        let p = s
            .create("provider", json!({"name": n, "location": loc}))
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
        ps.push(p);
    }
    Clinic {
        svc,
        p1: ps[0].clone(),
        p2: ps[1].clone(),
    }
}

/// The frozen clock: Saturday 2026-12-12 11:30 in Tehran.
fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

/// `day` (2026-12-DD) at `hh:mm` Tehran (UTC+03:30), as RFC 3339.
fn at(day: u32, hhmm: &str) -> String {
    let (h, m): (i64, i64) = (hhmm[..2].parse().unwrap(), hhmm[3..].parse().unwrap());
    let base: DateTime<Utc> = format!("2026-12-{day:02}T00:00:00Z").parse().unwrap();
    (base + chrono::Duration::minutes(h * 60 + m - 210)).to_rfc3339()
}

fn root_code(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => f.codes.get("").cloned().unwrap_or_default(),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

fn book_input(c: &Clinic, provider: Option<&str>, start: &str, key: &str) -> Value {
    json!({"service": c.svc, "provider": provider, "start": start, "name": NAME,
           "mobile": MOBILE, "answers": {}, "idempotency_key": key, "notify": false})
}

async fn book(s: &Site, input: Value) -> Result<Value, CommandError> {
    s.run_at(s.owner(), "appointment.book", input, now()).await
}

async fn data(s: &Site, id: &str) -> Value {
    s.get("booking", id).await.unwrap()["data"].clone()
}

async fn cells(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn staff_book_inside_notice_is_allowed() {
    let s = site().await;
    // A visitor needs two weeks' notice; staff do not.
    let c = clinic(&s, json!({"min_notice_min": 20160, "online": false})).await;
    let out = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "k1"))
        .await
        .unwrap();
    assert_eq!(out["status"], "booked");
    assert!(!out["tracking_code"].as_str().unwrap().is_empty());
    let b = data(&s, out["booking"].as_str().unwrap()).await;
    assert_eq!(b["source"], "staff");
    assert!(b["hold_expires_at"].is_null());
    assert!(cells(&s).await > 0);
    // The same key again is the same booking.
    let again = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "k1"))
        .await
        .unwrap();
    assert_eq!(again["booking"], out["booking"]);
    assert_eq!(s.list("booking").await.len(), 1);
}

/// What the dashboard stands on after an answer that never came
/// (`routes/appointments/data.ts`): the same key makes no second booking though
/// another doctor is free; it answers with the first even when another time is
/// asked, and does not say so; and the day's list writes a time as the picker does.
#[tokio::test]
async fn the_same_key_is_one_booking_and_the_day_tells_which() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let first = book(&s, book_input(&c, None, &at(16, "10:00"), "k1"))
        .await
        .unwrap();
    let same = book(&s, book_input(&c, None, &at(16, "10:00"), "k1"))
        .await
        .unwrap();
    let other_time = book(&s, book_input(&c, None, &at(16, "11:00"), "k1"))
        .await
        .unwrap();
    assert_eq!(same["booking"], first["booking"]);
    assert_eq!(other_time["booking"], first["booking"]);
    assert_eq!(s.list("booking").await.len(), 1);

    let ask = async |name: &str, input: Value| s.run_at(s.owner(), name, input, now()).await;
    let day = ask("appointment.day", json!({"date": "2026-12-16"}))
        .await
        .unwrap();
    let rows: Vec<&Value> = day["providers"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["bookings"].as_array().unwrap())
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], first["booking"]);
    assert_eq!(rows[0]["service_id"], c.svc.as_str());
    assert_eq!(rows[0]["name"], NAME);
    let slots = ask(
        "appointment.find_slots",
        json!({"service": c.svc, "provider": c.p2, "day": "2026-12-16", "staff": true}),
    )
    .await
    .unwrap();
    let ten: DateTime<Utc> = at(16, "10:00").parse().unwrap();
    let shown = slots["slots"].as_array().unwrap().iter().find(|x| {
        let start: DateTime<Utc> = x["start"].as_str().unwrap().parse().unwrap();
        start == ten
    });
    assert_eq!(rows[0]["start_label"], shown.unwrap()["label"]);
}

#[tokio::test]
async fn staff_book_still_refuses_overlap() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    let e = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "b"))
        .await
        .unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
    // Off the grid / outside opening hours is not a slot at all.
    let e = book(&s, book_input(&c, Some(&c.p1), &at(16, "22:00"), "c"))
        .await
        .unwrap_err();
    assert_eq!(root_code(e), "slot.invalid");
    // The other doctor is still free.
    book(&s, book_input(&c, Some(&c.p2), &at(16, "10:00"), "d"))
        .await
        .unwrap();
    // A bad mobile is a field error.
    let mut bad = book_input(&c, Some(&c.p2), &at(16, "11:00"), "e");
    bad["mobile"] = json!("123");
    assert!(matches!(
        book(&s, bad).await.unwrap_err(),
        CommandError::Invalid(_)
    ));
}

/// A staff booking never gets a cancel link: the site origin is trusted only
/// from the booking routes, so one sent by a staff (`/v1`) caller is ignored.
#[tokio::test]
async fn staff_booking_has_no_cancel_link_even_with_cancel_base() {
    let s = site().await;
    let c = clinic(&s, json!({"self_cancel": true})).await;
    let out = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    assert!(data(&s, out["booking"].as_str().unwrap()).await["cancel_token_hash"].is_null());
    let mut with = book_input(&c, Some(&c.p1), &at(16, "11:00"), "b");
    with["cancel_base"] = json!("https://x.example");
    let out = book(&s, with).await.unwrap();
    assert!(data(&s, out["booking"].as_str().unwrap()).await["cancel_token_hash"].is_null());
}

#[tokio::test]
async fn reschedule_moves_and_frees_old_cells() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let first = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    let old = first["booking"].as_str().unwrap().to_owned();
    let before = cells(&s).await;
    let moved = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": old, "start": at(17, "09:30"), "idempotency_key": "r1"}),
            now(),
        )
        .await
        .unwrap();
    assert_eq!(moved["from"], old);
    let new = moved["booking"].as_str().unwrap();
    assert_ne!(new, old);
    assert_eq!(data(&s, &old).await["status"], "cancelled");
    let nb = data(&s, new).await;
    assert_eq!(nb["status"], "booked");
    assert_eq!(nb["rescheduled_from"], old);
    assert_eq!(nb["provider"], c.p1.as_str());
    assert_eq!(nb["name"], NAME);
    assert_eq!(cells(&s).await, before);
    // The old time is free again.
    book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "b"))
        .await
        .unwrap();
    // A retry of the move is the same new booking.
    let again = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": old, "start": at(17, "09:30"), "idempotency_key": "r1"}),
            now(),
        )
        .await
        .unwrap();
    assert_eq!(again["booking"], moved["booking"]);
    // A cancelled booking cannot be moved; a taken target fails whole.
    let e = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": old, "start": at(18, "09:30"), "idempotency_key": "r2"}),
            now(),
        )
        .await
        .unwrap_err();
    assert_eq!(root_code(e), "status.transition");
    let e = s
        .run_at(
            s.owner(),
            "appointment.reschedule",
            json!({"booking": new, "start": at(16, "10:00"), "idempotency_key": "r3"}),
            now(),
        )
        .await
        .unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
    assert_eq!(data(&s, new).await["status"], "booked");
}

#[tokio::test]
async fn every_allowed_transition_passes_every_other_fails() {
    const ALL: [&str; 9] = [
        "held",
        "booked",
        "confirmed",
        "attended",
        "no_show",
        "pending_approval",
        "pending_payment",
        "cancelled",
        "expired",
    ];
    let allowed = |from: &str, to: &str| {
        matches!(
            (from, to),
            ("booked", "confirmed" | "attended" | "no_show" | "cancelled")
                | ("confirmed", "attended" | "no_show" | "cancelled")
                | ("attended", "no_show")
                | ("no_show", "attended")
                | ("pending_approval", "booked" | "cancelled")
        )
    };
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let b = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    let id = b["booking"].as_str().unwrap().to_owned();
    for from in ALL {
        for to in ALL {
            // Arrange the starting status directly; the cells are not under test.
            sqlx::query(
                "UPDATE appointments_booking SET data = json_set(data, '$.status', ?) WHERE id = ?",
            )
            .bind(from)
            .bind(&id)
            .execute(s.pool())
            .await
            .unwrap();
            let r = s
                .run_at(
                    s.owner(),
                    "appointment.set_status",
                    json!({"booking": id, "status": to}),
                    now(),
                )
                .await;
            if allowed(from, to) {
                assert_eq!(r.unwrap()["status"], to, "{from} -> {to}");
                assert_eq!(data(&s, &id).await["status"], to);
            } else {
                assert_eq!(
                    root_code(r.unwrap_err()),
                    "status.transition",
                    "{from} -> {to}"
                );
                assert_eq!(data(&s, &id).await["status"], from);
            }
        }
    }
}

#[tokio::test]
async fn cancelling_by_status_frees_the_cells() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let b = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": b["booking"], "status": "cancelled"}),
        now(),
    )
    .await
    .unwrap();
    assert_eq!(cells(&s).await, 0);
}

#[tokio::test]
async fn upcoming_is_soonest_first_and_an_agent_sees_no_name() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    book(&s, book_input(&c, Some(&c.p1), &at(17, "09:00"), "later"))
        .await
        .unwrap();
    let soon = book(&s, book_input(&c, Some(&c.p2), &at(16, "11:00"), "soon"))
        .await
        .unwrap();
    let gone = book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "gone"))
        .await
        .unwrap();
    s.run_at(
        s.owner(),
        "appointment.set_status",
        json!({"booking": gone["booking"], "status": "cancelled"}),
        now(),
    )
    .await
    .unwrap();

    let out = s
        .run_at(
            s.owner(),
            "appointment.upcoming",
            json!({"live": true}),
            now(),
        )
        .await
        .unwrap();
    let rows = out["bookings"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], soon["booking"]);
    assert_eq!(rows[0]["date"], "2026-12-16");
    assert_eq!(rows[0]["start_label"], "۱۱:۰۰");
    assert_eq!(rows[1]["date"], "2026-12-17");
    assert_eq!(out["waiting"], 0);

    // Everything ahead keeps the cancelled one; nothing is past yet.
    let all = s
        .run_at(s.owner(), "appointment.upcoming", json!({}), now())
        .await
        .unwrap();
    assert_eq!(all["bookings"].as_array().unwrap().len(), 3);
    let past = s
        .run_at(
            s.owner(),
            "appointment.upcoming",
            json!({"past": true}),
            now(),
        )
        .await
        .unwrap();
    assert!(past["bookings"].as_array().unwrap().is_empty());

    let agent = s
        .run_at(
            &s.agent(),
            "appointment.upcoming",
            json!({"live": true}),
            now(),
        )
        .await
        .unwrap();
    let text = agent.to_string();
    assert!(!text.contains(rows[0]["name"].as_str().unwrap()));
    assert!(!text.contains(rows[0]["mobile"].as_str().unwrap()));
}

fn day_in(date: &str) -> Value {
    json!({"date": date})
}

/// A stored record without a field it should have reads as an empty one: the
/// day still opens, the hour is in the site's own zone.
#[tokio::test]
async fn day_view_opens_with_a_place_without_a_zone_and_a_service_without_a_name() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    book(&s, book_input(&c, Some(&c.p1), &at(16, "09:00"), "a"))
        .await
        .unwrap();
    for (table, field) in [("location", "timezone"), ("service", "name")] {
        let sql = format!("UPDATE appointments_{table} SET data = json_remove(data, '$.{field}')");
        let sql = sqlx::query(sqlx::AssertSqlSafe(sql));
        sql.execute(s.pool()).await.unwrap();
    }
    let out = s
        .run_at(s.owner(), "appointment.day", day_in("2026-12-16"), now())
        .await
        .unwrap();
    let row = &out["providers"][0]["bookings"][0];
    assert_eq!(row["service"], "");
    assert_eq!(row["start_label"], "۰۹:۰۰");
}

#[tokio::test]
async fn day_view_groups_by_provider_in_local_time() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    book(&s, book_input(&c, Some(&c.p2), &at(16, "11:00"), "a"))
        .await
        .unwrap();
    book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "b"))
        .await
        .unwrap();
    let mut early = book_input(&c, Some(&c.p1), &at(16, "09:00"), "c");
    early["name"] = json!("علی");
    book(&s, early).await.unwrap();
    // Another day: not shown.
    book(&s, book_input(&c, Some(&c.p1), &at(17, "09:00"), "d"))
        .await
        .unwrap();
    let out = s
        .run_at(s.owner(), "appointment.day", day_in("2026-12-16"), now())
        .await
        .unwrap();
    assert_eq!(out["date_label"], "چهارشنبه ۲۵ آذر");
    let ps = out["providers"].as_array().unwrap();
    assert_eq!(ps.len(), 2);
    assert_eq!(ps[0]["name"], "دکتر الف");
    let bs = ps[0]["bookings"].as_array().unwrap();
    assert_eq!(bs.len(), 2);
    assert_eq!(bs[0]["start_label"], "۰۹:۰۰");
    assert_eq!(bs[0]["end_label"], "۰۹:۳۰");
    assert_eq!(bs[0]["name"], "علی");
    assert_eq!(bs[1]["start_label"], "۱۰:۰۰");
    assert_eq!(bs[1]["service"], "ویزیت");
    assert_eq!(bs[1]["mobile"], MOBILE);
    assert_eq!(bs[1]["status"], "booked");
    assert_eq!(bs[1]["service_id"], json!(c.svc));
    assert_eq!(bs[1]["movable"], true, "booked can be rescheduled");
    assert_eq!(
        bs[1]["allowed"],
        json!(["confirmed", "attended", "no_show", "cancelled"])
    );
    assert_eq!(ps[1]["bookings"].as_array().unwrap().len(), 1);
    // A day with nothing booked still lists the doctors.
    let empty = s
        .run_at(s.owner(), "appointment.day", day_in("2026-12-18"), now())
        .await
        .unwrap();
    assert_eq!(empty["providers"].as_array().unwrap().len(), 2);
    let e = s
        .run_at(s.owner(), "appointment.day", day_in("nope"), now())
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)));
}

#[tokio::test]
async fn day_view_redacts_for_agent() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    book(&s, book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"))
        .await
        .unwrap();
    let out = s
        .run_at(&s.agent(), "appointment.day", day_in("2026-12-16"), now())
        .await
        .unwrap();
    let b = &out["providers"][0]["bookings"][0];
    assert_eq!(b["name"], "بیمار");
    assert_eq!(b["mobile"], "*******4567");
    let text = out.to_string();
    assert!(!text.contains(NAME) && !text.contains(MOBILE));
}

#[tokio::test]
async fn agent_book_needs_approval() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    for (cmd, input) in [
        (
            "appointment.book",
            book_input(&c, Some(&c.p1), &at(16, "10:00"), "a"),
        ),
        (
            "appointment.reschedule",
            json!({"booking": "x", "start": at(16, "10:00"), "idempotency_key": "k"}),
        ),
        (
            "appointment.set_status",
            json!({"booking": "x", "status": "cancelled"}),
        ),
    ] {
        let e = s.run_at(&s.agent(), cmd, input, now()).await.unwrap_err();
        assert!(matches!(e, CommandError::NeedsApproval), "{cmd}: {e:?}");
    }
    assert!(s.list("booking").await.is_empty());
}

#[tokio::test]
async fn any_provider_staff_booking_picks_one() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = at(16, "10:00");
    let _ = slot_token(&c.svc, None, t.parse().unwrap());
    let a = book(&s, book_input(&c, None, &t, "a")).await.unwrap();
    let b = book(&s, book_input(&c, None, &t, "b")).await.unwrap();
    assert_ne!(
        data(&s, a["booking"].as_str().unwrap()).await["provider"],
        data(&s, b["booking"].as_str().unwrap()).await["provider"]
    );
    let e = book(&s, book_input(&c, None, &t, "c")).await.unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
}

#[tokio::test]
async fn staff_replay_never_returns_a_visitor_hold() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    // A visitor holds 10:00 with the key `k-shared` (the SMS code is on by
    // default, so the booking stays `held`).
    let start: DateTime<Utc> = at(16, "10:00").parse().unwrap();
    let token = slot_token(&c.svc, Some(&c.p1), start);
    let visitor = karb_core::sdk::Actor::visitor(vec!["appointment:visit".to_owned()]);
    let held = s
        .run_at(
            &visitor,
            "appointment.hold",
            json!({"token": token, "name": NAME, "mobile": MOBILE, "answers": {},
                   "idempotency_key": "k-shared"}),
            now(),
        )
        .await
        .unwrap();
    assert_eq!(held["status"], "held");
    // Staff reuse the key for the same mobile: refused, not handed the hold.
    let e = book(
        &s,
        book_input(&c, Some(&c.p1), &at(16, "11:00"), "k-shared"),
    )
    .await
    .unwrap_err();
    assert_eq!(root_code(e), "idempotency.conflict");
    assert_eq!(s.list("booking").await.len(), 1);
}

#[tokio::test]
async fn staff_book_refuses_invalid_answers() {
    let s = site().await;
    let c = clinic(
        &s,
        json!({"questions": [{"key": "note", "label": "توضیح", "required": false}]}),
    )
    .await;
    let mut input = book_input(&c, Some(&c.p1), &at(16, "10:00"), "k-ans");
    input["answers"] = json!({"note": "x".repeat(600)});
    let e = book(&s, input).await.unwrap_err();
    match e {
        CommandError::Invalid(f) => {
            assert_eq!(
                f.codes.get("/data/answers/note").map(String::as_str),
                Some("maxLength"),
                "{f:?}"
            );
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
    assert!(s.list("booking").await.is_empty());
    // Not an object at all: refused too.
    let mut input = book_input(&c, Some(&c.p1), &at(16, "10:00"), "k-ans2");
    input["answers"] = json!("free text");
    assert!(book(&s, input).await.is_err());
    assert!(s.list("booking").await.is_empty());
}
