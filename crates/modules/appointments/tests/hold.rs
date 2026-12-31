//! `appointment.hold`: the first public write. A visitor reserves a free
//! slot for minutes (SMS code to follow) or, with the code switched off,
//! books it outright. Everything is re-checked server-side.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::slot_token;
use sha2::{Digest, Sha256};

const NAME: &str = "مریم آزمایشی";
const MOBILE: &str = "09121234567";

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

struct Clinic {
    svc: String,
    p1: String,
    p2: String,
    p3: String,
}

/// One location, a 30-minute service, two linked doctors and one unlinked,
/// all open 09:00–12:00 every day but Friday.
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
    for n in ["دکتر الف", "دکتر ب", "دکتر ج"] {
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
        ps.push(p);
    }
    for p in &ps[..2] {
        s.create("provider_service", json!({"provider": p, "service": svc}))
            .await
            .unwrap();
    }
    Clinic {
        svc,
        p1: ps[0].clone(),
        p2: ps[1].clone(),
        p3: ps[2].clone(),
    }
}

async fn settings(s: &Site, extra: Value) {
    let mut d = json!({"key": "site"});
    for (k, v) in extra.as_object().unwrap() {
        d[k] = v.clone();
    }
    s.create("booking_settings", d).await.unwrap();
}

/// The frozen clock: Saturday 2026-12-12 11:30 in Tehran.
fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

/// Wednesday 2026-12-16 at `hh:mm` Tehran (UTC+03:30).
fn wed(hhmm: &str) -> DateTime<Utc> {
    let (h, m): (i64, i64) = (hhmm[..2].parse().unwrap(), hhmm[3..].parse().unwrap());
    let local: DateTime<Utc> = "2026-12-16T00:00:00Z".parse().unwrap();
    local + chrono::Duration::minutes(h * 60 + m - 210)
}

fn visitor() -> Actor {
    Actor::visitor(vec!["appointment:visit".to_owned()])
}

fn input(token: &str, mobile: &str) -> Value {
    json!({"token": token, "name": NAME, "mobile": mobile, "answers": {}})
}

async fn hold(s: &Site, input: Value) -> Result<Value, CommandError> {
    s.run_at(&visitor(), "appointment.hold", input, now()).await
}

fn root_code(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => f.codes.get("").cloned().unwrap_or_default(),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

async fn bookings(s: &Site) -> Vec<Value> {
    s.list("booking").await
}

async fn booking(s: &Site, id: &str) -> Value {
    s.get("booking", id).await.unwrap()["data"].clone()
}

#[tokio::test]
async fn hold_creates_held_booking_and_returns_code() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let out = hold(&s, input(&t, MOBILE)).await.unwrap();
    assert_eq!(out["status"], "held");
    let code = out["code"].as_str().unwrap();
    assert_eq!(code.len(), 6);
    assert!(code.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(out["expires_at"], "2026-12-12T08:10:00.000Z");
    assert!(out["tracking_code"].is_null());
    let id = out["booking"].as_str().unwrap();
    let b = booking(&s, id).await;
    assert_eq!(b["status"], "held");
    assert_eq!(b["provider"], c.p1.as_str());
    assert_eq!(b["mobile"], MOBILE);
    assert_eq!(b["name"], NAME);
    assert_eq!(b["source"], "web");
    assert_eq!(b["local_date"], "2026-12-16");
    assert_eq!(b["start_at"], "2026-12-16T06:30:00.000Z");
    assert_eq!(b["end_at"], "2026-12-16T07:00:00.000Z");
    assert_eq!(b["hold_expires_at"], "2026-12-12T08:10:00.000Z");
    let (hash, attempts): (String, i64) = sqlx::query_as(
        "SELECT code_hash, attempts FROM appointments_hold_code WHERE booking_id = ?",
    )
    .bind(id)
    .fetch_one(s.pool())
    .await
    .unwrap();
    let want: String = Sha256::digest(format!("appointment-code\n{id}\n{code}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hash, want);
    assert_eq!(attempts, 0);
}

#[tokio::test]
async fn hold_snapshot_carries_effective_switches() {
    let s = site().await;
    settings(&s, json!({"hold_min": 7})).await;
    let c = clinic(&s, json!({"buffer_after_min": 10})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let out = hold(&s, input(&t, MOBILE)).await.unwrap();
    assert_eq!(out["expires_at"], "2026-12-12T08:07:00.000Z");
    let b = booking(&s, out["booking"].as_str().unwrap()).await;
    assert_eq!(b["switches"]["buffer_after_min"], 10);
    assert_eq!(b["switches"]["hold_min"], 7);
    assert_eq!(b["switches"]["sms_code"], true);
    assert_eq!(b["switches"]["confirmation"], "auto");
}

#[tokio::test]
async fn hold_rejects_tampered_tokens() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let past: DateTime<Utc> = "2026-12-12T06:30:00Z".parse().unwrap();
    let far: DateTime<Utc> = "2027-02-17T06:30:00Z".parse().unwrap();
    let tokens = [
        ("off-grid", slot_token(&c.svc, Some(&c.p1), wed("10:10"))),
        ("closed hour", slot_token(&c.svc, Some(&c.p1), wed("13:00"))),
        ("past", slot_token(&c.svc, Some(&c.p1), past)),
        ("beyond horizon", slot_token(&c.svc, Some(&c.p1), far)),
        (
            "unlinked provider",
            slot_token(&c.svc, Some(&c.p3), wed("10:00")),
        ),
        (
            "unknown service",
            slot_token("nope", Some(&c.p1), wed("10:00")),
        ),
        ("garbage", "!!not-a-token!!".to_owned()),
    ];
    for (what, t) in tokens {
        let e = hold(&s, input(&t, MOBILE)).await.unwrap_err();
        assert_eq!(root_code(e), "slot.invalid", "{what}");
    }
    assert!(bookings(&s).await.is_empty());
}

#[tokio::test]
async fn hold_accepts_persian_digit_mobile() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let out = hold(&s, input(&t, "۰۹۱۲۱۲۳۴۵۶۷")).await.unwrap();
    let b = booking(&s, out["booking"].as_str().unwrap()).await;
    assert_eq!(b["mobile"], MOBILE);

    let e = hold(&s, input(&t, "۰۲۱۱۲۳۴")).await.unwrap_err();
    match e {
        CommandError::Invalid(f) => assert_eq!(f.codes["/data/mobile"], "phone"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn second_hold_by_same_mobile_replaces_the_first() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t1 = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let t2 = slot_token(&c.svc, Some(&c.p1), wed("10:30"));
    let first = hold(&s, input(&t1, MOBILE)).await.unwrap();
    let second = hold(&s, input(&t2, MOBILE)).await.unwrap();
    assert_ne!(first["booking"], second["booking"]);
    let b1 = booking(&s, first["booking"].as_str().unwrap()).await;
    assert_eq!(b1["status"], "expired");
    // The first slot is free again for someone else.
    hold(&s, input(&t1, "09351234567")).await.unwrap();
}

#[tokio::test]
async fn taken_slot_is_reported_as_slot_taken() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    hold(&s, input(&t, MOBILE)).await.unwrap();
    let e = hold(&s, input(&t, "09351234567")).await.unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
    assert_eq!(bookings(&s).await.len(), 1);
}

#[tokio::test]
async fn mobile_cap_counts_future_live_bookings() {
    let s = site().await;
    settings(&s, json!({"sms_code": false, "max_future_without_code": 2})).await;
    let c = clinic(&s, json!({})).await;
    for hhmm in ["09:00", "09:30"] {
        let t = slot_token(&c.svc, Some(&c.p1), wed(hhmm));
        hold(&s, input(&t, MOBILE)).await.unwrap();
    }
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let e = hold(&s, input(&t, "۰۹۱۲۱۲۳۴۵۶۷")).await.unwrap_err();
    assert_eq!(root_code(e), "limit.mobile");
    // Another mobile is not affected.
    hold(&s, input(&t, "09351234567")).await.unwrap();
}

#[tokio::test]
async fn any_assigns_earliest_by_default() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, None, wed("10:00"));
    let a = hold(&s, input(&t, MOBILE)).await.unwrap();
    assert_eq!(
        booking(&s, a["booking"].as_str().unwrap()).await["provider"],
        c.p1.as_str()
    );
    let b = hold(&s, input(&t, "09351234567")).await.unwrap();
    assert_eq!(
        booking(&s, b["booking"].as_str().unwrap()).await["provider"],
        c.p2.as_str()
    );
    let e = hold(&s, input(&t, "09191234567")).await.unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
}

#[tokio::test]
async fn any_assigns_least_booked_when_switched() {
    let s = site().await;
    settings(&s, json!({"assignment": "least_booked_today"})).await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("11:00"));
    hold(&s, input(&t, "09351234567")).await.unwrap();
    let t = slot_token(&c.svc, None, wed("10:00"));
    let out = hold(&s, input(&t, MOBILE)).await.unwrap();
    assert_eq!(
        booking(&s, out["booking"].as_str().unwrap()).await["provider"],
        c.p2.as_str()
    );
}

#[tokio::test]
async fn sms_code_off_books_directly_with_tracking_code() {
    let s = site().await;
    settings(&s, json!({"sms_code": false})).await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let mut inp = input(&t, MOBILE);
    inp["cancel_base"] = json!("https://x.example");
    let out = hold(&s, inp).await.unwrap();
    assert_eq!(out["status"], "booked");
    assert!(out["code"].is_null());
    assert!(out["expires_at"].is_null());
    let code = out["tracking_code"].as_str().unwrap();
    // 2026-12-16 is 25 Azar 1405.
    assert!(code.starts_with("N-1405-"), "{code}");
    assert_eq!(code.len(), "N-1405-12345".len());
    assert!(code[7..].chars().all(|c| c.is_ascii_digit()));
    let b = booking(&s, out["booking"].as_str().unwrap()).await;
    assert_eq!(b["status"], "booked");
    assert_eq!(b["tracking_code"], code);
    assert!(b["hold_expires_at"].is_null());
    let hash = b["cancel_token_hash"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(codes, 0);
    // Still occupies its cells.
    let e = hold(&s, input(&t, "09351234567")).await.unwrap_err();
    assert_eq!(root_code(e), "slot.taken");
}

#[tokio::test]
async fn staff_approval_switch_gives_pending_approval() {
    let s = site().await;
    settings(
        &s,
        json!({"sms_code": false, "confirmation": "staff_approval"}),
    )
    .await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let out = hold(&s, input(&t, MOBILE)).await.unwrap();
    assert_eq!(out["status"], "pending_approval");
    assert!(out["tracking_code"].is_string());
}

#[tokio::test]
async fn payment_before_confirmation_is_refused_for_now() {
    let s = site().await;
    settings(&s, json!({"sms_code": false})).await;
    let c = clinic(&s, json!({"payment": "before_confirmation"})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let e = hold(&s, input(&t, MOBILE)).await.unwrap_err();
    assert_eq!(root_code(e), "payment.unsupported");
    assert!(bookings(&s).await.is_empty());
}

#[tokio::test]
async fn agent_cannot_hold() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let e = s
        .run_at(&s.agent(), "appointment.hold", input(&t, MOBILE), now())
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
    assert!(bookings(&s).await.is_empty());
}

#[tokio::test]
async fn idempotent_retry_returns_the_same_booking() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let mut i = input(&t, MOBILE);
    i["idempotency_key"] = json!("k-123");
    let a = hold(&s, i.clone()).await.unwrap();
    let b = hold(&s, i.clone()).await.unwrap();
    assert_eq!(a["booking"], b["booking"]);
    assert_eq!(b["status"], "held");
    assert_eq!(b["expires_at"], a["expires_at"]);
    assert_eq!(bookings(&s).await.len(), 1);
    // The same key from another mobile is not someone else's booking.
    i["mobile"] = json!("09351234567");
    let e = hold(&s, i).await.unwrap_err();
    assert_eq!(root_code(e), "idempotency.conflict");
}

#[tokio::test]
async fn event_log_has_no_name_mobile_or_code() {
    let s = site().await;
    let q = json!({"questions": [{"key": "note", "label": "شرح", "required": false}]});
    let c = clinic(&s, q).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let mut i = input(&t, MOBILE);
    i["answers"] = json!({"note": "درد دندان"});
    let first = hold(&s, i).await.unwrap();
    let code = first["code"].as_str().unwrap().to_owned();
    // A replacing hold logs the expiry as well.
    let t2 = slot_token(&c.svc, Some(&c.p1), wed("10:30"));
    hold(&s, input(&t2, MOBILE)).await.unwrap();

    // Ids and hashes are hex: leave them out so a 6-digit code cannot match
    // by chance.
    let cols: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM pragma_table_info('event_log')
         WHERE name NOT IN ('id', 'entity_id', 'actor', 'hash', 'prev_hash')",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let concat = cols
        .iter()
        .map(|c| format!("COALESCE(CAST(\"{c}\" AS TEXT), '')"))
        .collect::<Vec<_>>()
        .join(" || '|' || ");
    let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {concat} FROM event_log"
    )))
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(rows.iter().any(|r| r.contains("booking.created")));
    for r in &rows {
        for secret in [NAME, MOBILE, "9121234567", code.as_str(), "درد دندان"] {
            assert!(!r.contains(secret), "event log row leaks {secret:?}: {r}");
        }
    }
}

/// A held booking that is deleted takes its code along; another's stays.
#[tokio::test]
async fn a_hold_code_goes_with_its_booking() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let mut held = vec![];
    for (time, mobile) in [("10:00", MOBILE), ("11:00", "09351234567")] {
        let t = slot_token(&c.svc, Some(&c.p1), wed(time));
        let out = hold(&s, input(&t, mobile)).await.unwrap();
        held.push(out["booking"].as_str().unwrap().to_owned());
    }
    let version = s.get("booking", &held[0]).await.unwrap()["version"].clone();
    let delete = json!({"id": held[0], "version": version});
    s.run("booking.delete", delete).await.unwrap();
    let left: Vec<String> = sqlx::query_scalar("SELECT booking_id FROM appointments_hold_code")
        .fetch_all(s.pool())
        .await
        .unwrap();
    assert_eq!(left, [held[1].clone()]);
}
