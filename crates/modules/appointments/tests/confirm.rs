//! `appointment.confirm`: the visitor types the SMS code; a right code books
//! it, wrong codes count down, a lapsed hold frees the slot.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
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

async fn confirm_at(
    s: &Site,
    booking: &str,
    code: &str,
    at: DateTime<Utc>,
) -> Result<Value, CommandError> {
    s.run_at(
        &visitor(),
        "appointment.confirm",
        json!({"booking": booking, "code": code, "cancel_base": "https://x.example"}),
        at,
    )
    .await
}

async fn confirm(s: &Site, booking: &str, code: &str) -> Result<Value, CommandError> {
    confirm_at(s, booking, code, now()).await
}

/// Holds Wednesday 10:00 with provider 1; returns (booking, code).
async fn held(s: &Site, c: &Clinic) -> (String, String) {
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let out = hold(s, input(&t, MOBILE)).await.unwrap();
    (
        out["booking"].as_str().unwrap().to_owned(),
        out["code"].as_str().unwrap().to_owned(),
    )
}

fn wrong_of(code: &str) -> String {
    if code == "000000" { "000001" } else { "000000" }.to_owned()
}

fn left(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => {
            assert_eq!(f.codes.get("").map(String::as_str), Some("code.wrong"));
            f.messages.get("").cloned().unwrap_or_default()
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}

async fn cells(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn right_code_books_and_returns_tracking_code() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let out = confirm(&s, &id, &code).await.unwrap();
    assert_eq!(out["status"], "booked");
    let tc = out["tracking_code"].as_str().unwrap();
    assert!(!tc.is_empty());
    let b = booking(&s, &id).await;
    assert_eq!(b["status"], "booked");
    assert_eq!(b["tracking_code"], tc);
    assert!(b["hold_expires_at"].is_null());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(left, 0);
    // The cells are permanent now: still taken long after the hold would lapse.
    let later = now() + chrono::Duration::hours(2);
    let again = confirm_at(&s, &id, &code, later).await.unwrap_err();
    assert_eq!(root_code(again), "hold.unknown");
    assert!(cells(&s).await > 0);
}

#[tokio::test]
async fn confirm_accepts_persian_digit_code() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let persian: String = code
        .chars()
        .map(|d| char::from_u32('۰' as u32 + d.to_digit(10).unwrap()).unwrap())
        .collect();
    let out = confirm(&s, &id, &format!(" {persian} ")).await.unwrap();
    assert_eq!(out["status"], "booked");
}

#[tokio::test]
async fn wrong_code_counts_down() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let bad = wrong_of(&code);
    assert_eq!(left(confirm(&s, &id, &bad).await.unwrap_err()), "left=4");
    assert_eq!(left(confirm(&s, &id, &bad).await.unwrap_err()), "left=3");
    let out = confirm(&s, &id, &code).await.unwrap();
    assert_eq!(out["status"], "booked");
}

#[tokio::test]
async fn fifth_wrong_code_burns_and_frees_the_slot() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let bad = wrong_of(&code);
    for _ in 0..4 {
        confirm(&s, &id, &bad).await.unwrap_err();
    }
    let e = confirm(&s, &id, &bad).await.unwrap_err();
    assert_eq!(root_code(e), "code.burnt");
    assert_eq!(booking(&s, &id).await["status"], "expired");
    assert_eq!(cells(&s).await, 0);
    // Even the right code is dead now.
    let e = confirm(&s, &id, &code).await.unwrap_err();
    assert_eq!(root_code(e), "hold.unknown");
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    hold(&s, input(&t, "09351234567")).await.unwrap();
}

#[tokio::test]
async fn expired_hold_cannot_confirm_and_frees_the_slot() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let later = now() + chrono::Duration::minutes(11);
    let e = confirm_at(&s, &id, &code, later).await.unwrap_err();
    assert_eq!(root_code(e), "hold.expired");
    assert_eq!(booking(&s, &id).await["status"], "expired");
    assert_eq!(cells(&s).await, 0);
}

#[tokio::test]
async fn unknown_booking_is_hold_unknown() {
    let s = site().await;
    clinic(&s, json!({})).await;
    let e = confirm(&s, "nope", "123456").await.unwrap_err();
    assert_eq!(root_code(e), "hold.unknown");
}

#[tokio::test]
async fn staff_approval_gives_pending_approval() {
    let s = site().await;
    settings(&s, json!({"confirmation": "staff_approval"})).await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let out = confirm(&s, &id, &code).await.unwrap();
    assert_eq!(out["status"], "pending_approval");
}

#[tokio::test]
async fn payment_before_confirmation_is_refused_for_now() {
    let s = site().await;
    let c = clinic(&s, json!({"payment": "before_confirmation"})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let e = hold(&s, input(&t, MOBILE)).await.unwrap_err();
    assert_eq!(root_code(e), "payment.unsupported");
}

#[tokio::test]
async fn hold_refuses_paid_service_before_issuing_a_code() {
    let s = site().await;
    let c = clinic(&s, json!({"payment": "before_confirmation"})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let e = hold(&s, input(&t, MOBILE)).await.unwrap_err();
    assert_eq!(root_code(e), "payment.unsupported");
    assert!(bookings(&s).await.is_empty());
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(codes, 0);
}

#[tokio::test]
async fn cancel_token_hash_stored_and_token_not_in_row() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    confirm(&s, &id, &code).await.unwrap();
    let b = booking(&s, &id).await;
    let h = b["cancel_token_hash"].as_str().expect("a hash");
    assert_eq!(h.len(), 64);
    assert!(!b.to_string().contains("/b/cancel/"));
}

#[tokio::test]
async fn agent_cannot_confirm() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let e = s
        .run_at(
            &s.agent(),
            "appointment.confirm",
            json!({"booking": id, "code": code}),
            now(),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
    assert_eq!(booking(&s, &id).await["status"], "held");
}

#[tokio::test]
async fn replay_of_a_lapsed_hold_reports_expired() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let mut i = input(&t, MOBILE);
    i["idempotency_key"] = json!("k-9");
    let a = hold(&s, i.clone()).await.unwrap();
    assert_eq!(a["status"], "held");
    let later = now() + chrono::Duration::minutes(11);
    let b = s
        .run_at(&visitor(), "appointment.hold", i, later)
        .await
        .unwrap();
    assert_eq!(b["booking"], a["booking"]);
    assert_eq!(b["status"], "expired");
    assert!(b["expires_at"].is_null());
}

fn system() -> Actor {
    Actor {
        kind: karb_core::sdk::ActorKind::System,
        perms: vec!["appointment:system".into()],
        ..Actor::system()
    }
}

async fn release(s: &Site, actor: &Actor, booking: &str) -> Result<Value, CommandError> {
    s.run_at(
        actor,
        "appointment.release_hold",
        json!({ "booking": booking }),
        now(),
    )
    .await
}

#[tokio::test]
async fn release_hold_expires_a_held_booking_and_frees_its_cells() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    assert!(cells(&s).await > 0);
    let out = release(&s, &system(), &id).await.unwrap();
    assert_eq!(out["released"], true);
    assert_eq!(booking(&s, &id).await["status"], "expired");
    assert_eq!(cells(&s).await, 0);
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(codes, 0);
    // The code is dead with it.
    assert_eq!(
        root_code(confirm(&s, &id, &code).await.unwrap_err()),
        "hold.unknown"
    );
    // Again: a no-op.
    let out = release(&s, &system(), &id).await.unwrap();
    assert_eq!(out["released"], false);
}

/// A booking whose data is unreadable is there: every command that opens one
/// says so, and none answers as if the id were unknown or nothing were to do.
#[tokio::test]
async fn a_booking_with_unreadable_data_is_an_error_and_not_a_missing_one() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    let moved = json!({"booking": id, "start": wed("11:00").to_rfc3339(), "idempotency_key": "m"});
    let one = json!({ "booking": id });
    let commands = [
        (
            visitor(),
            "appointment.confirm",
            json!({"booking": id, "code": code}),
        ),
        (system(), "appointment.release_hold", one.clone()),
        (s.owner().clone(), "appointment.reschedule", moved),
        (
            s.owner().clone(),
            "appointment.set_status",
            json!({"booking": id, "status": "cancelled"}),
        ),
        (system(), "appointment.hold.expire", one.clone()),
        (system(), "appointment.remind", one),
    ];
    let store = async |data: &str| {
        sqlx::query("UPDATE appointments_booking SET data = ? WHERE id = ?")
            .bind(data)
            .bind(&id)
            .execute(s.pool())
            .await
    };
    // The table's indexes refuse text that is no JSON; JSON `null` gets in.
    assert!(store("broken").await.is_err());
    store("null").await.unwrap();
    let mut wrong = vec![];
    for (actor, command, input) in commands {
        match s.run_at(&actor, command, input, now()).await {
            Err(CommandError::Other(_)) => {}
            answer => wrong.push(format!("{command}: {answer:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[tokio::test]
async fn release_hold_leaves_a_booked_booking_alone() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, code) = held(&s, &c).await;
    confirm(&s, &id, &code).await.unwrap();
    let out = release(&s, &system(), &id).await.unwrap();
    assert_eq!(out["released"], false);
    assert_eq!(booking(&s, &id).await["status"], "booked");
    assert!(cells(&s).await > 0);
}

#[tokio::test]
async fn release_hold_is_not_for_visitors_or_agents() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (id, _) = held(&s, &c).await;
    let mut v = visitor();
    v.perms.push("appointment:system".into());
    assert!(matches!(
        release(&s, &v, &id).await,
        Err(CommandError::Forbidden { .. })
    ));
    let agent = s.agent();
    assert!(release(&s, &agent, &id).await.is_err());
    assert_eq!(booking(&s, &id).await["status"], "held");
}

/// What happens today, a finding and not a wish: a hold that is never
/// confirmed, with no job or pass run, blocks the slot until its time and
/// not after. Another visitor then takes it, while the first record still
/// says `held`.
#[tokio::test]
async fn a_hold_left_unconfirmed_frees_the_slot_without_any_job() {
    let s = site().await;
    let c = clinic(&s, json!({})).await;
    let (first, _) = held(&s, &c).await;
    let t = slot_token(&c.svc, Some(&c.p1), wed("10:00"));
    let other = input(&t, "09351234567");

    let before = now() + chrono::Duration::minutes(9);
    let e = s
        .run_at(&visitor(), "appointment.hold", other.clone(), before)
        .await
        .unwrap_err();
    assert_eq!(root_code(e), "slot.taken");

    let after = now() + chrono::Duration::minutes(11);
    let second = s
        .run_at(&visitor(), "appointment.hold", other, after)
        .await
        .unwrap();
    assert_eq!(second["status"], "held");
    assert_eq!(booking(&s, &first).await["status"], "held");
}
