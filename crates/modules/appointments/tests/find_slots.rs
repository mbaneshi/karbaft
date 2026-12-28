//! `appointment.find_slots`: what a visitor (or the agent) may see.

use chrono::{DateTime, Datelike, Utc, Weekday};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::{parse_token, slot_token};

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

struct Clinic {
    loc: String,
    svc: String,
    p1: String,
    p2: String,
}

/// One location, a 30-minute service, two doctors both offering it.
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
    let p1 = s
        .create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap();
    let p2 = s
        .create("provider", json!({"name": "دکتر ب", "location": loc}))
        .await
        .unwrap();
    for p in [&p1, &p2] {
        link(s, p, &svc, None).await;
    }
    Clinic { loc, svc, p1, p2 }
}

async fn link(s: &Site, p: &str, svc: &str, dur: Option<u32>) {
    let mut d = json!({"provider": p, "service": svc});
    if let Some(m) = dur {
        d["duration_override_min"] = json!(m);
    }
    s.create("provider_service", d).await.unwrap();
}

/// Every day except Friday, `start`..`end`.
async fn open_hours(s: &Site, p: &str, start: &str, end: &str) {
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
        s.create(
            "availability_rule",
            json!({"provider": p, "weekday": wd, "start": start, "end": end}),
        )
        .await
        .unwrap();
    }
}

/// The frozen clock: Saturday 2026-12-12 11:30 in Tehran.
fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

/// A Wednesday, four days on: past the notice, inside the horizon.
fn a_day() -> String {
    "2026-12-16".to_owned()
}

/// `<type>.create` as the owner under the frozen clock, so an occupancy
/// sweep never reads the wall clock (a hold is "expired" by real time).
async fn create_at(s: &Site, type_: &str, data: Value) -> String {
    let out = s
        .run_at(
            s.owner(),
            &format!("{type_}.create"),
            json!({ "data": data }),
            now(),
        )
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn find(s: &Site, input: Value) -> Value {
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    s.run_at(&visitor, "appointment.find_slots", input, now())
        .await
        .unwrap()
}

fn labels(v: &Value) -> Vec<String> {
    v["slots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["label"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn lists_only_active_online_services() {
    let s = site().await;
    let c = clinic(&s).await;
    s.create(
        "service",
        json!({"name": "غیرفعال", "duration_min": 30, "location": c.loc, "active": false}),
    )
    .await
    .unwrap();
    s.create(
        "service",
        json!({"name": "فقط منشی", "duration_min": 30, "location": c.loc, "online": false}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({})).await;
    let names: Vec<&str> = out["services"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["ویزیت"]);
    assert_eq!(out["services"][0]["duration_min"], 30);
}

#[tokio::test]
async fn providers_are_those_offering_the_service() {
    let s = site().await;
    let c = clinic(&s).await;
    let other = s
        .create(
            "service",
            json!({"name": "جراحی", "duration_min": 60, "location": c.loc}),
        )
        .await
        .unwrap();
    link(&s, &c.p1, &other, None).await;
    let off = s
        .create(
            "provider",
            json!({"name": "خاموش", "location": c.loc, "online": false}),
        )
        .await
        .unwrap();
    link(&s, &off, &c.svc, None).await;
    let ids = |v: &Value| -> Vec<String> {
        v["providers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_owned())
            .collect()
    };
    let out = find(&s, json!({"service": other})).await;
    assert_eq!(ids(&out), vec![c.p1.clone()]);
    assert_eq!(
        out["any_provider"], false,
        "one provider: nothing to choose"
    );
    let out = find(&s, json!({"service": c.svc})).await;
    assert_eq!(ids(&out), vec![c.p1.clone(), c.p2.clone()]);
    assert_eq!(out["any_provider"], true);
    assert!(out["days"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn provider_duration_override_changes_the_slots() {
    let s = site().await;
    let c = clinic(&s).await;
    let svc = s
        .create(
            "service",
            json!({"name": "ترمیم", "duration_min": 30, "location": c.loc}),
        )
        .await
        .unwrap();
    link(&s, &c.p1, &svc, None).await;
    link(&s, &c.p2, &svc, Some(60)).await;
    open_hours(&s, &c.p1, "09:00", "12:00").await;
    open_hours(&s, &c.p2, "09:00", "12:00").await;
    let day = a_day();
    let a = find(&s, json!({"service": svc, "provider": c.p1, "day": day})).await;
    let b = find(&s, json!({"service": svc, "provider": c.p2, "day": day})).await;
    assert_eq!(labels(&a).len(), 6);
    assert_eq!(labels(&b), vec!["۰۹:۰۰", "۱۰:۰۰", "۱۱:۰۰"]);
}

#[tokio::test]
async fn any_provider_lists_union_of_times() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "10:00").await;
    open_hours(&s, &c.p2, "09:30", "10:30").await;
    let out = find(
        &s,
        json!({"service": c.svc, "provider": "any", "day": a_day()}),
    )
    .await;
    assert_eq!(labels(&out), vec!["۰۹:۰۰", "۰۹:۳۰", "۱۰:۰۰"]);
    let (svc, prov, _) = parse_token(out["slots"][0]["token"].as_str().unwrap()).unwrap();
    assert_eq!((svc, prov), (c.svc.clone(), None));
}

#[tokio::test]
async fn any_provider_hidden_when_switched_off() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "10:00").await;
    s.create(
        "booking_settings",
        json!({"key": "site", "any_provider": false}),
    )
    .await
    .unwrap();
    let out = find(
        &s,
        json!({"service": c.svc, "provider": "any", "day": a_day()}),
    )
    .await;
    assert_eq!(out["any_provider"], false);
    assert!(labels(&out).is_empty());
    assert_eq!(out["empty_note"], true);
}

#[tokio::test]
async fn days_marked_free_or_not() {
    let s = site().await;
    let c = clinic(&s).await;
    s.create(
        "availability_rule",
        json!({"provider": c.p1, "weekday": "mon", "start": "09:00", "end": "12:00"}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({"service": c.svc, "provider": c.p1})).await;
    let days = out["days"].as_array().unwrap();
    assert_eq!(days.len(), 14);
    let mut free = 0;
    for d in days {
        let date: chrono::NaiveDate = d["date"].as_str().unwrap().parse().unwrap();
        if d["free"] == true {
            assert_eq!(date.weekday(), Weekday::Mon);
            free += 1;
        }
        assert!(!d["label"].as_str().unwrap().is_empty());
    }
    assert!(free >= 1, "a Monday within 14 days is free");
    assert!(out["slots"].as_array().unwrap().is_empty());
    assert_eq!(out["empty_note"], false);
}

#[tokio::test]
async fn held_and_booked_times_are_gone() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "10:30").await;
    let day = a_day();
    let q = json!({"service": c.svc, "provider": c.p1, "day": day});
    let before = find(&s, q.clone()).await;
    assert_eq!(labels(&before), vec!["۰۹:۰۰", "۰۹:۳۰", "۱۰:۰۰"]);
    let t = |i: usize| -> DateTime<Utc> {
        before["slots"][i]["start"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap()
    };
    let mk = |start: DateTime<Utc>, status: &str, extra: Value| {
        let mut b = json!({
            "service": c.svc, "provider": c.p1, "location": c.loc,
            "location_mode": "in_person",
            "start_at": start.to_rfc3339(),
            "end_at": (start + chrono::Duration::minutes(30)).to_rfc3339(),
            "local_date": day, "status": status,
            "name": "مریم", "mobile": "09123456789", "source": "web"
        });
        for (k, v) in extra.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    create_at(&s, "booking", mk(t(0), "booked", json!({}))).await;
    let hold_until = now() + chrono::Duration::minutes(10);
    create_at(
        &s,
        "booking",
        mk(
            t(1),
            "held",
            json!({"hold_expires_at": hold_until.to_rfc3339()}),
        ),
    )
    .await;
    let after = find(&s, q).await;
    assert_eq!(labels(&after), vec!["۱۰:۰۰"]);
    let json = after.to_string();
    assert!(
        !json.contains("مریم") && !json.contains("0912"),
        "no personal data"
    );
}

#[tokio::test]
async fn empty_note_when_nothing_bookable() {
    let s = site().await;
    let out = find(&s, json!({})).await;
    assert_eq!(out["empty_note"], true, "no services at all");
    let c = clinic(&s).await;
    let out = find(&s, json!({})).await;
    assert_eq!(out["empty_note"], false);
    let out = find(&s, json!({"service": c.svc, "provider": c.p2})).await;
    assert_eq!(
        out["empty_note"], true,
        "no opening hours: every day closed"
    );
    assert!(
        out["days"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["free"] == false)
    );
    open_hours(&s, &c.p2, "09:00", "12:00").await;
    let out = find(&s, json!({"service": c.svc, "provider": c.p2})).await;
    assert_eq!(out["empty_note"], false);
}

#[tokio::test]
async fn visitor_can_run_it_agent_can_run_it() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "10:00").await;
    let q = json!({"service": c.svc, "provider": c.p1, "day": a_day()});
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    let v = s
        .run_at(&visitor, "appointment.find_slots", q.clone(), now())
        .await
        .expect("a visitor holding appointment:visit may run it");
    assert_eq!(labels(&v).len(), 2);
    let a = s
        .run_at(&s.agent(), "appointment.find_slots", q.clone(), now())
        .await
        .expect("the agent runs it without approval");
    assert_eq!(labels(&a).len(), 2);
    let bare = Actor::visitor(vec![]);
    assert!(
        s.run_at(&bare, "appointment.find_slots", q, now())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn token_round_trips() {
    let t: DateTime<Utc> = "2026-12-20T05:30:00Z".parse().unwrap();
    let tok = slot_token("svc1", Some("prov1"), t);
    assert!(!tok.contains(['+', '/', '=']));
    assert_eq!(
        parse_token(&tok),
        Some(("svc1".into(), Some("prov1".into()), t))
    );
    assert_eq!(
        parse_token(&slot_token("svc1", None, t)),
        Some(("svc1".into(), None, t))
    );
    assert_eq!(parse_token("!!not base64"), None);
    assert_eq!(parse_token(&base64_of("a|b|not-a-time")), None);
}

fn base64_of(s: &str) -> String {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    URL_SAFE_NO_PAD.encode(s)
}

#[tokio::test]
async fn days_stop_at_the_horizon() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "12:00").await;
    s.create(
        "booking_settings",
        json!({"key": "site", "horizon_days": 3}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({"service": c.svc, "provider": c.p1})).await;
    let dates: Vec<&str> = out["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["date"].as_str().unwrap())
        .collect();
    assert_eq!(
        dates,
        vec!["2026-12-12", "2026-12-13", "2026-12-14", "2026-12-15"]
    );
}

#[tokio::test]
async fn service_requirement_limits_slots_to_free_units() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "10:30").await;
    open_hours(&s, &c.p2, "09:00", "10:30").await;
    let pool = s
        .create("resource_pool", json!({"name": "صندلی", "location": c.loc}))
        .await
        .unwrap();
    let unit = s
        .create("resource_unit", json!({"pool": pool, "label": "صندلی ۱"}))
        .await
        .unwrap();
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
        s.create(
            "availability_rule",
            json!({"unit": unit, "weekday": wd, "start": "09:00", "end": "10:30"}),
        )
        .await
        .unwrap();
    }
    s.create(
        "service_requirement",
        json!({"service": c.svc, "pool": pool, "quantity": 1}),
    )
    .await
    .unwrap();
    let day = a_day();
    let q1 = json!({"service": c.svc, "provider": c.p1, "day": day});
    let before = find(&s, q1.clone()).await;
    assert_eq!(labels(&before), vec!["۰۹:۰۰", "۰۹:۳۰", "۱۰:۰۰"]);
    // p2 takes the chair at 09:30; p1 is free then but the chair is not.
    let start: DateTime<Utc> = before["slots"][1]["start"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    create_at(
        &s,
        "booking",
        json!({
            "service": c.svc, "provider": c.p2, "location": c.loc,
            "location_mode": "in_person", "start_at": start.to_rfc3339(),
            "end_at": (start + chrono::Duration::minutes(30)).to_rfc3339(),
            "local_date": day, "status": "booked", "unit_ids": [unit],
            "name": "مریم", "mobile": "09123456789", "source": "web"
        }),
    )
    .await;
    let after = find(&s, q1).await;
    assert_eq!(labels(&after), vec!["۰۹:۰۰", "۱۰:۰۰"]);
    // Two chairs needed, one exists: nothing is bookable.
    let two = s
        .create(
            "service",
            json!({"name": "دو صندلی", "duration_min": 30, "location": c.loc}),
        )
        .await
        .unwrap();
    link(&s, &c.p1, &two, None).await;
    s.create(
        "service_requirement",
        json!({"service": two, "pool": pool, "quantity": 2}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({"service": two, "provider": c.p1, "day": day})).await;
    assert!(labels(&out).is_empty());
    assert_eq!(out["empty_note"], true);
}

/// Every day of the week, `09:00`..`12:00` (Friday stays closed by the
/// default `closed_weekdays`).
async fn open_every_day(s: &Site, p: &str) {
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu", "fri"] {
        s.create(
            "availability_rule",
            json!({"provider": p, "weekday": wd, "start": "09:00", "end": "12:00"}),
        )
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn staff_mode_ignores_notice_and_online_for_staff_only() {
    let s = site().await;
    let c = clinic(&s).await;
    open_hours(&s, &c.p1, "09:00", "12:00").await;
    // Switched off online, and two weeks' notice for visitors.
    let mut svc = s.get("service", &c.svc).await.unwrap();
    svc["data"]["online"] = json!(false);
    svc["data"]["min_notice_min"] = json!(20160);
    s.run(
        "service.update",
        json!({"id": c.svc, "data": svc["data"], "version": svc["version"]}),
    )
    .await
    .unwrap();
    let q = json!({"service": c.svc, "provider": c.p1, "day": a_day(), "staff": true});

    // The receptionist sees the service and a time inside the notice.
    let staff = s
        .run_at(s.owner(), "appointment.find_slots", q.clone(), now())
        .await
        .unwrap();
    assert!(
        staff["services"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == json!(c.svc))
    );
    assert_eq!(labels(&staff).len(), 6, "{staff}");
    assert_eq!(staff["empty_note"], false);

    // A visitor asking for staff mode gets the visitor's answer.
    let v = find(&s, q.clone()).await;
    assert!(v["services"].as_array().unwrap().is_empty());
    assert!(labels(&v).is_empty());
    assert_eq!(v["empty_note"], true);
    // So does the agent.
    let a = s
        .run_at(&s.agent(), "appointment.find_slots", q, now())
        .await
        .unwrap();
    assert!(labels(&a).is_empty());
}

#[tokio::test]
async fn empty_note_spans_the_horizon_and_days_page() {
    let s = site().await;
    let c = clinic(&s).await;
    open_every_day(&s, &c.p1).await;
    // Closed from today through day 20 (Fridays are closed anyway); day 21
    // (Saturday 2027-01-02) is free.
    s.create(
        "availability_override",
        json!({"location": c.loc, "from": "2026-12-12", "until": "2027-01-01", "kind": "closed"}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({"service": c.svc, "provider": c.p1})).await;
    let days = out["days"].as_array().unwrap();
    assert_eq!(days.len(), 14);
    assert!(days.iter().all(|d| d["free"] == false));
    assert_eq!(out["empty_note"], false, "a free day later in the horizon");
    assert_eq!(out["page"], 0);
    assert_eq!(out["more_before"], false);
    assert_eq!(out["more_after"], true);

    let next = find(&s, json!({"service": c.svc, "provider": c.p1, "page": 1})).await;
    let d20 = next["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["date"] == "2027-01-02")
        .expect("day 21 on the second page")
        .clone();
    assert_eq!(d20["free"], true, "{next}");
    assert_eq!(next["more_before"], true);
    // Default horizon 30: days 14..=30 → page 1 ends the horizon at day 27,
    // page 2 holds days 28..=30.
    assert_eq!(next["more_after"], true);
    let last = find(&s, json!({"service": c.svc, "provider": c.p1, "page": 9})).await;
    assert_eq!(last["page"], 2, "clamped to the horizon");
    assert_eq!(last["days"].as_array().unwrap().len(), 3);
    assert_eq!(last["more_after"], false);

    // Asking for a day opens its page.
    let day = find(
        &s,
        json!({"service": c.svc, "provider": c.p1, "day": "2027-01-02"}),
    )
    .await;
    assert_eq!(day["page"], 1);
    assert!(!labels(&day).is_empty());

    // Fully closed for the whole horizon: empty.
    s.create(
        "availability_override",
        json!({"location": c.loc, "from": "2027-01-02", "until": "2027-03-01", "kind": "closed"}),
    )
    .await
    .unwrap();
    let out = find(&s, json!({"service": c.svc, "provider": c.p1})).await;
    assert_eq!(out["empty_note"], true);
}

/// A location that names no zone works in the site's: nine in the morning is
/// nine in Lisbon on a Portuguese site and nine in Tehran on an Iranian one.
#[tokio::test]
async fn a_location_without_a_zone_uses_the_sites() {
    for (zone, first) in [
        (chrono_tz::Asia::Tehran, "2026-12-16T05:30:00Z"),
        (chrono_tz::Europe::Lisbon, "2026-12-16T09:00:00Z"),
    ] {
        let s = site().await;
        s.set_zone(zone).await;
        let loc = s.create("location", json!({"name": "A"})).await.unwrap();
        let row = s.get("location", &loc).await.unwrap();
        assert_eq!(row["data"]["timezone"], "");
        let svc = s
            .create(
                "service",
                json!({"name": "B", "duration_min": 30, "location": loc}),
            )
            .await
            .unwrap();
        let p = s
            .create("provider", json!({"name": "C", "location": loc}))
            .await
            .unwrap();
        link(&s, &p, &svc, None).await;
        open_hours(&s, &p, "09:00", "10:00").await;
        let out = find(&s, json!({"service": svc, "provider": p, "day": a_day()})).await;
        assert_eq!(out["slots"][0]["start"], first, "{zone}: {out}");
    }
}

#[tokio::test]
async fn from_and_to_list_that_range_and_no_more_than_31_days() {
    let s = site().await;
    let c = clinic(&s).await;
    let q = |extra: Value| {
        let mut q = json!({"service": c.svc, "provider": c.p1});
        q.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        q
    };
    let days = |v: &Value| -> Vec<String> {
        let days = v["days"].as_array().unwrap().iter();
        days.map(|d| d["date"].as_str().unwrap().to_owned())
            .collect()
    };
    let out = find(&s, q(json!({"from": "2026-12-15", "to": "2026-12-17"}))).await;
    assert_eq!(days(&out), ["2026-12-15", "2026-12-16", "2026-12-17"]);
    assert_eq!(
        (out["more_before"].as_bool(), out["more_after"].as_bool()),
        (Some(true), Some(true))
    );
    // `page` says nothing beside a range; `from` alone lists 14 days.
    let out = find(&s, q(json!({"from": "2026-12-15", "page": 1}))).await;
    assert_eq!(
        (days(&out).len(), days(&out)[0].as_str()),
        (14, "2026-12-15")
    );
    // Days already gone are left out, and a range all gone lists nothing.
    let out = find(&s, q(json!({"from": "2026-12-01", "to": "2026-12-13"}))).await;
    assert_eq!(days(&out), ["2026-12-12", "2026-12-13"]);
    let out = find(&s, q(json!({"to": "2026-12-01"}))).await;
    assert!(days(&out).is_empty());
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    for bad in [
        json!({"from": "2026-12-15", "to": "2026-12-14"}),
        json!({"from": "2026-12-15", "to": "2027-01-15"}),
        json!({"to": "9999-01-01"}),
        json!({"from": "soon"}),
    ] {
        let out = s
            .run_at(&visitor, "appointment.find_slots", q(bad.clone()), now())
            .await;
        assert!(out.is_err(), "{bad}");
    }
}
