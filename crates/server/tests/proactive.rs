//! The three follow-up rules (`proactive.scan`): off until switched on, one
//! card a case, a daily ceiling, do-not-contact, dismiss, one send on a tap, a
//! stale card that sends nothing, and an opening that a bot does not count as.
#![cfg(all(feature = "leads", feature = "appointments"))]

mod booking_common;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use booking_common::{MOBILE, Setup, T, create, day_page, hold, now, setup, tokens};
use chrono::{DateTime, Datelike, Duration, Utc, Weekday};
use karb_core::{
    auth::{Actor, ActorKind},
    clock::FixedClock,
    command::CommandError,
    ctx::Ctx,
};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const LEAD_PHONE: &str = "09125550001";
const OTHER_PHONE: &str = "09125550002";

fn at(time: DateTime<Utc>) -> Ctx {
    Ctx {
        clock: Arc::new(FixedClock(time)),
        ..Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        })
    }
}

fn t(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

/// Tuesday 2026-12-15 17:30 in Tehran: the evening before [`booking_common::WED`].
fn tuesday_evening() -> DateTime<Utc> {
    t("2026-12-15T14:00:00Z")
}

/// Wednesday 2026-12-23 11:30 in Tehran: long after [`now`], and the clinic
/// (09:00–12:00 but Friday) is open.
fn days_later() -> DateTime<Utc> {
    now() + Duration::days(11)
}

/// 09:30 in Tehran, an opening hour, at least `days` days from now (the
/// offer's page reads the real date).
fn open_after(days: i64) -> DateTime<Utc> {
    let mut day = (Utc::now().max(now()) + Duration::days(days)).date_naive();
    if day.weekday() == Weekday::Fri {
        day = day.succ_opt().unwrap();
    }
    day.and_hms_opt(6, 0, 0).unwrap().and_utc()
}

async fn run(site: &T, time: DateTime<Utc>, command: &str, input: Value) -> Value {
    site.state
        .commands
        .run(&at(time), command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn scan(site: &T, time: DateTime<Utc>) -> u64 {
    let ctx = Ctx {
        clock: Arc::new(FixedClock(time)),
        ..Ctx::system(Actor::job(karb_engine::proactive::JOB.perms))
    };
    site.state
        .commands
        .run(&ctx, "proactive.scan", json!({}))
        .await
        .unwrap()["filed"]
        .as_u64()
        .unwrap()
}

async fn switch_on(site: &T, patch: Value) {
    let mut value =
        serde_json::to_value(karb_engine::proactive::ProactiveSettings::default()).unwrap();
    for (k, v) in patch.as_object().unwrap() {
        value[k] = v.clone();
    }
    run(
        site,
        now(),
        "settings.update",
        json!({"group": "proactive", "version": 0, "value": value}),
    )
    .await;
}

async fn allow_sms(site: &T) {
    run(
        site,
        now(),
        "crm.outreach.settings_set",
        json!({"optout_line": "برای لغو ۱۱", "quiet_from_hour": 23, "quiet_to_hour": 7}),
    )
    .await;
}

/// The waiting cards: id, command, summary.
async fn cards(site: &T) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT id, command, summary FROM proposal
         WHERE origin = 'proactive' AND status = 'pending' ORDER BY created_at, id",
    )
    .fetch_all(&site.state.pool)
    .await
    .unwrap()
}

async fn decide(
    site: &T,
    time: DateTime<Utc>,
    id: &str,
    approve: bool,
) -> Result<Value, CommandError> {
    site.state
        .commands
        .run(
            &at(time),
            "proposal.decide",
            json!({"id": id, "approve": approve}),
        )
        .await
}

async fn queued_to(site: &T, phone: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT body FROM outbox WHERE recipient = ? ORDER BY created_at, id")
        .bind(phone)
        .fetch_all(&site.state.pool)
        .await
        .unwrap()
}

async fn lead(site: &T, phone: &str) -> String {
    let visitor = Ctx {
        clock: Arc::new(FixedClock(now())),
        ..Ctx::system(Actor::visitor(site.state.modules.intake_perms()))
    };
    site.state
        .commands
        .run(
            &visitor,
            "lead.intake",
            json!({"data": {"name": "نمونه", "phone": phone, "message": "سلام",
                            "page": "home", "consent": true}}),
        )
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn clinic() -> T {
    let site = setup(Setup {
        settings: json!({"confirmation": "staff_approval"}),
        ..Setup::default()
    })
    .await;
    allow_sms(&site).await;
    site
}

/// A visitor's booking for Wednesday that waits for approval; returns its id.
async fn pending_booking(site: &T) -> String {
    let token = tokens(&day_page(site).await)[0].clone();
    let (status, _, _) = hold(site, &token, MOBILE, &[]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    sqlx::query_scalar(
        "SELECT id FROM appointments_booking
         WHERE json_extract(data, '$.status') = 'pending_approval'",
    )
    .fetch_one(&site.state.pool)
    .await
    .unwrap()
}

async fn do_not_contact(site: &T, phone: &str) {
    create(
        &site.state,
        "crm_business",
        json!({"name": "بسته", "category": "salon", "phone": phone, "do_not_contact": true}),
    )
    .await;
}

#[tokio::test]
async fn every_rule_is_off_until_switched_on() {
    let site = clinic().await;
    pending_booking(&site).await;
    lead(&site, LEAD_PHONE).await;
    assert_eq!(scan(&site, tuesday_evening()).await, 0);
    assert_eq!(scan(&site, days_later()).await, 0);
    assert!(cards(&site).await.is_empty());
}

#[tokio::test]
async fn a_waiting_booking_gets_one_card_and_one_message_on_the_tap() {
    let site = clinic().await;
    let booking = pending_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    // Not before the hour.
    assert_eq!(scan(&site, t("2026-12-15T12:00:00Z")).await, 0);
    assert_eq!(scan(&site, tuesday_evening()).await, 1);
    assert_eq!(scan(&site, tuesday_evening()).await, 0);
    let card = cards(&site).await.remove(0);
    assert_eq!(card.1, "appointment.approve_and_tell");
    assert!(!card.2.contains(MOBILE));
    let before = queued_to(&site, MOBILE).await.len();

    decide(&site, tuesday_evening(), &card.0, true)
        .await
        .unwrap();
    assert!(
        decide(&site, tuesday_evening(), &card.0, true)
            .await
            .is_err()
    );
    // The reminder job of the evening finds it told already.
    run(
        &site,
        t("2026-12-15T15:00:00Z"),
        "appointment.run_due",
        json!({}),
    )
    .await;
    assert_eq!(queued_to(&site, MOBILE).await.len(), before + 1);
    let status: String = sqlx::query_scalar(
        "SELECT json_extract(data, '$.status') FROM appointments_booking WHERE id = ?",
    )
    .bind(&booking)
    .fetch_one(&site.state.pool)
    .await
    .unwrap();
    assert_eq!(status, "booked");
}

/// Approved with its message three days ahead, the booking still gets its
/// reminder the evening before.
#[tokio::test]
async fn an_early_approval_does_not_take_the_reminder_away() {
    let site = clinic().await;
    let booking = pending_booking(&site).await;
    let body = {
        let data: String = sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
            .bind(&booking)
            .fetch_one(&site.state.pool)
            .await
            .unwrap();
        let mut read = site
            .state
            .modules
            .read("appointments", &site.state.pool)
            .await
            .unwrap();
        karb_module_appointments::approval_text(&mut read, &serde_json::from_str(&data).unwrap())
            .await
            .unwrap()
    };
    run(
        &site,
        t("2026-12-13T08:00:00Z"),
        "appointment.approve_and_tell",
        json!({"booking": booking, "body": body}),
    )
    .await;
    let told = queued_to(&site, MOBILE).await.len();
    let evening = t("2026-12-15T15:00:00Z");
    run(&site, evening, "appointment.run_due", json!({})).await;
    assert_eq!(queued_to(&site, MOBILE).await.len(), told + 1);
}

#[tokio::test]
async fn a_booking_approved_elsewhere_makes_the_card_send_nothing() {
    let site = clinic().await;
    let booking = pending_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    assert_eq!(scan(&site, tuesday_evening()).await, 1);
    let card = cards(&site).await.remove(0);
    run(
        &site,
        tuesday_evening(),
        "appointment.set_status",
        json!({"booking": booking, "status": "booked"}),
    )
    .await;
    let before = queued_to(&site, MOBILE).await.len();
    let refused = decide(&site, tuesday_evening(), &card.0, true).await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    assert_eq!(queued_to(&site, MOBILE).await.len(), before);
}

#[tokio::test]
async fn a_lead_waits_a_day_of_the_clock_and_is_answered_once() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    // Sunday, open: a minute short of a day, then past it.
    let day = now() + Duration::days(1);
    assert_eq!(scan(&site, day - Duration::minutes(1)).await, 0);
    assert_eq!(scan(&site, days_later()).await, 1);
    assert_eq!(scan(&site, days_later()).await, 0);
    let card = cards(&site).await.remove(0);
    assert_eq!(card.1, "lead.followup.send");

    decide(&site, days_later(), &card.0, true).await.unwrap();
    assert!(decide(&site, days_later(), &card.0, true).await.is_err());
    assert_eq!(queued_to(&site, LEAD_PHONE).await.len(), 1);
    assert_eq!(scan(&site, days_later()).await, 0);
}

#[tokio::test]
async fn a_dismissed_card_never_comes_back_and_an_answered_lead_gets_nothing() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    let answered = lead(&site, OTHER_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    assert_eq!(scan(&site, days_later()).await, 2);
    let waiting = cards(&site).await;
    decide(&site, days_later(), &waiting[0].0, false)
        .await
        .unwrap();
    assert_eq!(scan(&site, days_later() + Duration::days(1)).await, 0);

    // Somebody rings the other one before the card is tapped.
    let (data, version): (String, i64) =
        sqlx::query_as("SELECT data, version FROM leads_lead WHERE id = ?")
            .bind(&answered)
            .fetch_one(&site.state.pool)
            .await
            .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["status"] = json!("contacted");
    run(
        &site,
        days_later(),
        "lead.update",
        json!({"id": answered, "version": version, "data": data}),
    )
    .await;
    let left = cards(&site).await.remove(0);
    let refused = decide(&site, days_later(), &left.0, true).await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    assert!(queued_to(&site, LEAD_PHONE).await.is_empty());
    assert!(queued_to(&site, OTHER_PHONE).await.is_empty());
}

#[tokio::test]
async fn do_not_contact_wins_before_and_after_the_card() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    lead(&site, OTHER_PHONE).await;
    do_not_contact(&site, LEAD_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    assert_eq!(scan(&site, days_later()).await, 1);
    let card = cards(&site).await.remove(0);
    do_not_contact(&site, OTHER_PHONE).await;
    let refused = decide(&site, days_later(), &card.0, true).await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    assert!(queued_to(&site, LEAD_PHONE).await.is_empty());
    assert!(queued_to(&site, OTHER_PHONE).await.is_empty());
}

/// The site's job and a person can run the scan at the same moment: the
/// second finds the case already filed and goes on, with no error.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_scans_at_once_both_answer_and_file_one_card_a_case() {
    let site = clinic().await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    for n in 0..4 {
        lead(&site, &format!("0912555000{n}")).await;
    }
    let due = days_later();
    let (a, b, c, d) = tokio::join!(
        scan(&site, due),
        scan(&site, due),
        scan(&site, due),
        scan(&site, due)
    );
    assert_eq!(a + b + c + d, 4);
    assert_eq!(cards(&site).await.len(), 4);
}

#[tokio::test]
async fn the_day_has_a_ceiling() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    lead(&site, OTHER_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true, "daily_max": 1})).await;
    assert_eq!(scan(&site, days_later()).await, 1);
    assert_eq!(scan(&site, days_later()).await, 0);
    assert_eq!(scan(&site, days_later() + Duration::days(1)).await, 1);
}

/// A sent offer of a deal; returns (deal, offer, the page's address).
async fn sent_offer(site: &T) -> (String, i64, String) {
    let business = create(
        &site.state,
        "crm_business",
        json!({"name": "آرایشگاه خیالی", "category": "salon", "phone": OTHER_PHONE}),
    )
    .await;
    let deal = create(
        &site.state,
        "crm_opportunity",
        json!({"business": business, "title": "سایت نمونه", "stage": "responded"}),
    )
    .await;
    // The page reads the real date, so the offer is made today.
    let real = Utc::now();
    let id = run(
        site,
        real,
        "crm.offer.save",
        json!({"opportunity": deal, "what_we_do": "سایت", "included": "صفحه",
               "price_rial": 10, "valid_days": 30}),
    )
    .await["id"]
        .as_i64()
        .unwrap();
    let path = run(site, real, "crm.offer.ready", json!({"id": id})).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    run(
        site,
        real,
        "crm.offer.sent",
        json!({"id": id, "way": "bale",
               "follow_up": (real + Duration::days(20)).to_rfc3339()}),
    )
    .await;
    (deal, id, path)
}

/// The page as the whole server serves it, to an agent with this name.
async fn open(site: &T, path: &str, agent: &str) {
    let pages = karb_server::addresses::mount(&site.state, axum::Router::new()).unwrap();
    let app = pages
        .layer(axum::middleware::from_fn_with_state(
            site.state.clone(),
            karb_server::offer_seen::offer_seen,
        ))
        .with_state(site.state.clone());
    let req = Request::get(path)
        .header(header::USER_AGENT, agent)
        .body(Body::empty())
        .unwrap();
    assert_eq!(app.oneshot(req).await.unwrap().status(), StatusCode::OK);
}

async fn openings(site: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM crm_offer_seen")
        .fetch_one(&site.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_preview_bot_is_not_an_opening_and_an_opened_offer_is_reminded_once() {
    let site = clinic().await;
    let (_, _, path) = sent_offer(&site).await;
    switch_on(&site, json!({"offer_enabled": true})).await;
    // The frozen clock of the site is in the past of the real one; the card
    // is asked for a week after whichever is later.
    let later = open_after(7);
    for bot in ["TelegramBot (like TwitterBot)", "WhatsApp/2.23", ""] {
        open(&site, &path, bot).await;
    }
    assert_eq!(openings(&site).await, 0);
    assert_eq!(scan(&site, later).await, 0);
    open(&site, &path, "Mozilla/5.0 (Android 14) Firefox/130.0").await;
    assert_eq!(openings(&site).await, 1);

    assert_eq!(scan(&site, later).await, 1);
    assert_eq!(scan(&site, later).await, 0);
    let card = cards(&site).await.remove(0);
    assert_eq!(card.1, "crm.offer.nudge");
    assert!(card.2.contains("صفحهٔ پیشنهاد"), "{}", card.2);
    // Midday in Tehran, outside the quiet hours.
    let noon = later.date_naive().and_hms_opt(8, 30, 0).unwrap().and_utc();
    decide(&site, noon, &card.0, true).await.unwrap();
    assert!(decide(&site, noon, &card.0, true).await.is_err());
    assert_eq!(queued_to(&site, OTHER_PHONE).await.len(), 1);
}

#[tokio::test]
async fn an_answered_offer_sends_nothing_and_a_waiting_draft_gets_no_card() {
    let site = clinic().await;
    let (deal, _, path) = sent_offer(&site).await;
    switch_on(&site, json!({"offer_enabled": true})).await;
    open(&site, &path, "Mozilla/5.0 Firefox/130.0").await;
    let later = open_after(7);
    assert_eq!(scan(&site, later).await, 1);
    let card = cards(&site).await.remove(0);
    run(
        &site,
        later,
        "crm.outreach.log_reply",
        json!({"opportunity": deal, "stop": false}),
    )
    .await;
    let refused = decide(&site, later, &card.0, true).await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    assert!(queued_to(&site, OTHER_PHONE).await.is_empty());
}

#[tokio::test]
async fn a_request_due_while_closed_appears_at_the_next_opening() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    // Due on Sunday 11:45; 12:05 is after closing.
    assert_eq!(scan(&site, t("2026-12-13T08:35:00Z")).await, 0);
    // Monday 08:59, then 09:00.
    assert_eq!(scan(&site, t("2026-12-14T05:29:00Z")).await, 0);
    assert_eq!(scan(&site, t("2026-12-14T05:30:00Z")).await, 1);
}

#[tokio::test]
async fn an_offer_due_while_closed_appears_at_the_next_opening() {
    let site = clinic().await;
    let (_, _, path) = sent_offer(&site).await;
    switch_on(&site, json!({"offer_enabled": true, "offer_days": 6})).await;
    // Opened on Saturday 11:30, so due on Friday, when the clinic is closed.
    open(&site, &path, "Mozilla/5.0 Firefox/130.0").await;
    assert_eq!(scan(&site, t("2026-12-18T09:00:00Z")).await, 0);
    // Saturday 08:59, then 09:00.
    assert_eq!(scan(&site, t("2026-12-19T05:29:00Z")).await, 0);
    assert_eq!(scan(&site, t("2026-12-19T05:30:00Z")).await, 1);
}

#[tokio::test]
async fn the_ceiling_counts_all_three_rules_together() {
    let site = clinic().await;
    pending_booking(&site).await;
    let (_, _, path) = sent_offer(&site).await;
    open(&site, &path, "Mozilla/5.0 Firefox/130.0").await;
    lead(&site, LEAD_PHONE).await;
    switch_on(
        &site,
        json!({"booking_enabled": true, "booking_hour": 9, "offer_enabled": true,
               "lead_enabled": true, "daily_max": 2}),
    )
    .await;
    // Tuesday 11:35: all three are due and the clinic is open.
    let tuesday = t("2026-12-15T08:05:00Z");
    assert_eq!(scan(&site, tuesday).await, 2);
    assert_eq!(scan(&site, tuesday).await, 0);
    let commands: Vec<String> = cards(&site).await.into_iter().map(|c| c.1).collect();
    assert_eq!(commands.len(), 2);
    assert!(!commands.contains(&"lead.followup.send".to_owned()));
    // The one left over gets the next day's place.
    assert_eq!(
        scan(&site, tuesday + Duration::days(1) - Duration::minutes(10)).await,
        1
    );
}

#[tokio::test]
async fn an_expired_offer_makes_no_card() {
    let site = clinic().await;
    let (_, _, path) = sent_offer(&site).await;
    switch_on(&site, json!({"offer_enabled": true})).await;
    open(&site, &path, "Mozilla/5.0 Firefox/130.0").await;
    assert_eq!(openings(&site).await, 1);
    // The offer was valid for 30 days.
    assert_eq!(scan(&site, open_after(32)).await, 0);
    assert!(cards(&site).await.is_empty());
}

/// What a scan answers, or its error in words.
async fn try_scan(site: &T, time: DateTime<Utc>) -> Result<Value, String> {
    let ctx = Ctx {
        clock: Arc::new(FixedClock(time)),
        ..Ctx::system(Actor::job(karb_engine::proactive::JOB.perms))
    };
    let answer = site.state.commands.run(&ctx, "proactive.scan", json!({}));
    answer.await.map_err(|e| format!("{e:?}"))
}

async fn sql(site: &T, text: &'static str) {
    let done = sqlx::query(text).execute(&site.state.pool).await.unwrap();
    assert!(done.rows_affected() > 0, "{text}");
}

/// Beside the waiting booking a second one, an hour earlier, whose service has
/// a number for a name: no message can be written for it.
async fn odd_booking(site: &T) {
    sql(
        site,
        "INSERT INTO appointments_service (id, search_key, version, data, created_by, created_at, updated_at)
         SELECT 'odd', '', 1, json_set(data, '$.name', 5), created_by, created_at, updated_at
         FROM appointments_service LIMIT 1",
    )
    .await;
    sql(
        site,
        "INSERT INTO appointments_booking (id, search_key, version, data, created_by, created_at, updated_at)
         SELECT 'odd', '', 1, json_set(data, '$.service', 'odd', '$.mobile', '09125559999',
                '$.tracking_code', 'N-odd', '$.idempotency_key', NULL, '$.cancel_token_hash', NULL,
                '$.start_at', '2026-12-16T05:00:00.000Z'), created_by, created_at, updated_at
         FROM appointments_booking LIMIT 1",
    )
    .await;
}

#[tokio::test]
async fn an_odd_booking_takes_nobody_elses_card() {
    let site = clinic().await;
    pending_booking(&site).await;
    odd_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    let out = try_scan(&site, tuesday_evening()).await;
    assert_eq!(out, Ok(json!({"filed": 1, "skipped": 1})));
    assert_eq!(cards(&site).await.len(), 1);
    // Again: no second card, and the odd one is still said.
    let out = try_scan(&site, tuesday_evening()).await;
    assert_eq!(out, Ok(json!({"filed": 0, "skipped": 1})));
}

#[tokio::test]
async fn an_odd_booking_stops_no_other_rule() {
    let site = clinic().await;
    pending_booking(&site).await;
    odd_booking(&site).await;
    sql(&site, "DELETE FROM appointments_booking WHERE id != 'odd'").await;
    // Its day is the scan's tomorrow, and the request is due.
    sql(
        &site,
        "UPDATE appointments_booking SET data = json_set(data, '$.local_date', '2026-12-24',
                '$.start_at', '2026-12-24T05:00:00.000Z')",
    )
    .await;
    lead(&site, LEAD_PHONE).await;
    switch_on(
        &site,
        json!({"booking_enabled": true, "booking_hour": 8, "lead_enabled": true}),
    )
    .await;
    let out = try_scan(&site, days_later()).await;
    // Of the bookings none went, so the job has failed; the request's card is
    // there all the same.
    assert!(
        out.as_ref()
            .is_err_and(|e| e.contains("not one row of booking could")),
        "{out:?}"
    );
    assert_eq!(cards(&site).await[0].1, "lead.followup.send");
}

#[tokio::test]
async fn an_odd_request_takes_nobody_elses_card() {
    let site = clinic().await;
    // Two of one number, one of them unreadable: whether the number was
    // answered can't be told, so neither gets a card.
    lead(&site, OTHER_PHONE).await;
    lead(&site, OTHER_PHONE).await;
    sql(
        &site,
        "UPDATE leads_lead SET data = json_set(data, '$.status', 7) WHERE id = (SELECT max(id) FROM leads_lead)",
    )
    .await;
    lead(&site, LEAD_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    let out = try_scan(&site, days_later()).await;
    assert_eq!(out, Ok(json!({"filed": 1, "skipped": 1})));
}

#[tokio::test]
async fn an_odd_offer_takes_nobody_elses_card() {
    let site = clinic().await;
    let (deal, id, path) = sent_offer(&site).await;
    open(&site, &path, "Mozilla/5.0 (Android 14) Firefox/130.0").await;
    // A second business with its deal and its opened offer.
    for text in [
        "INSERT INTO crm_crm_business (id, search_key, version, data, created_by, created_at, updated_at)
         SELECT 'odd', '', 1, json_set(data, '$.phone', '09125558888'), created_by, created_at, updated_at FROM crm_crm_business LIMIT 1",
        "INSERT INTO crm_crm_opportunity (id, search_key, version, data, created_by, created_at, updated_at)
         SELECT 'odd', '', 1, json_set(data, '$.business', 'odd', '$.demo_tag', ''), created_by, created_at, updated_at FROM crm_crm_opportunity LIMIT 1",
    ] {
        sql(&site, text).await;
    }
    let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info('crm_offer') WHERE name NOT IN ('id', 'opportunity_id', 'business_id', 'token')")
        .fetch_all(&site.state.pool)
        .await
        .unwrap();
    let columns = columns.join(", ");
    let copy = format!(
        "INSERT INTO crm_offer (opportunity_id, business_id, token, {columns}) SELECT 'odd', 'odd', 'odd', {columns} FROM crm_offer"
    );
    sqlx::query(sqlx::AssertSqlSafe(copy))
        .execute(&site.state.pool)
        .await
        .unwrap();
    sql(&site, "INSERT INTO crm_offer_seen (offer, opened_at) SELECT id, '2026-12-01T00:00:00.000Z' FROM crm_offer WHERE token = 'odd'").await;
    // Its business has no number of its own, and its one contact an unreadable one.
    sql(
        &site,
        "UPDATE crm_crm_business SET data = json_remove(data, '$.phone') WHERE id = 'odd'",
    )
    .await;
    let contact = json!({"business": "odd", "name": "ن", "phone": "09125558888"});
    create(&site.state, "crm_contact", contact).await;
    sql(
        &site,
        "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', 5)",
    )
    .await;
    switch_on(&site, json!({"offer_enabled": true})).await;
    let out = try_scan(&site, open_after(7)).await;
    assert_eq!(out, Ok(json!({"filed": 1, "skipped": 1})), "{deal} {id}");
}

/// When not one of them went, the job has failed; and the database's own
/// error stops the scan.
#[tokio::test]
async fn all_odd_or_a_failing_database_is_a_failed_scan() {
    let site = clinic().await;
    pending_booking(&site).await;
    odd_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    let broken = "CREATE TRIGGER broken BEFORE INSERT ON proactive_case BEGIN SELECT RAISE(ABORT, 'full'); END";
    sqlx::query(broken).execute(&site.state.pool).await.unwrap();
    let out = try_scan(&site, tuesday_evening()).await;
    assert!(out.as_ref().is_err_and(|e| e.contains("full")), "{out:?}");
    sql(&site, "DELETE FROM appointments_booking WHERE id != 'odd'").await;
    let out = try_scan(&site, tuesday_evening()).await;
    assert!(
        out.as_ref()
            .is_err_and(|e| e.contains("not one row of booking")),
        "{out:?}"
    );
}

#[tokio::test]
async fn the_morning_brief_counts_the_waiting_cards() {
    let site = clinic().await;
    lead(&site, LEAD_PHONE).await;
    switch_on(&site, json!({"lead_enabled": true})).await;
    assert_eq!(scan(&site, days_later()).await, 1);
    for (group, value) in [
        ("notify", json!({"sms_phone": "09129990000"})),
        (
            "brief",
            json!({"enabled": true, "hour": 11, "quiet_line": false}),
        ),
    ] {
        run(
            &site,
            days_later(),
            "settings.update",
            json!({"group": group, "version": 0, "value": value}),
        )
        .await;
    }
    let job = Ctx {
        clock: Arc::new(FixedClock(days_later())),
        ..Ctx::system(Actor::job(&["brief:system"]))
    };
    site.state
        .commands
        .run(&job, "brief.send", json!({}))
        .await
        .unwrap();
    let body = queued_to(&site, "09129990000").await.pop().unwrap();
    assert!(body.contains("۱ مورد در صندوق"), "{body}");
}

/// One waiting card whole: key, input, summary, provenance and how long it
/// stands. The store stamps both ends with the site's clock, not the scan's.
async fn whole_card(site: &T) -> (String, Value, String, String, Duration) {
    let (key, input, summary, provenance, from, ends): (
        String,
        String,
        String,
        String,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT key, input, summary, provenance, created_at, expires_at FROM proposal
         WHERE origin = 'proactive' AND status = 'pending'",
    )
    .fetch_one(&site.state.pool)
    .await
    .unwrap();
    let input = serde_json::from_str(&input).unwrap();
    (key, input, summary, provenance, t(&ends) - t(&from))
}

/// What the booking's case is today, pinned before it moves to its module:
/// the card ends when the booking starts.
#[tokio::test]
async fn a_booking_card_is_this_whole() {
    let site = clinic().await;
    let booking = pending_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    assert_eq!(scan(&site, tuesday_evening()).await, 1);
    let data: String = sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
        .bind(&booking)
        .fetch_one(&site.state.pool)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    let body = {
        let mut read = site
            .state
            .modules
            .read("appointments", &site.state.pool)
            .await
            .unwrap();
        karb_module_appointments::approval_text(&mut read, &data)
            .await
            .unwrap()
    };
    let (key, input, summary, provenance, stands) = whole_card(&site).await;
    assert_eq!(key, format!("booking:{booking}"));
    assert_eq!(input, json!({"booking": booking, "body": body}));
    assert_eq!(
        summary,
        format!(
            "یک نوبتِ فردا هنوز تأیید نشده است. «بفرست» آن را تأیید می‌کند و این پیامک را می‌فرستد:\n{body}"
        )
    );
    assert_eq!(provenance, "internal");
    let start = t(data["start_at"].as_str().unwrap());
    assert!(
        (stands - (start - tuesday_evening())).num_seconds().abs() <= 1,
        "{stands}"
    );
}

/// The same for the offer's case: it ends when the offer's last day does, in
/// the site's time.
#[tokio::test]
async fn an_offer_card_is_this_whole() {
    let site = clinic().await;
    let (_, id, path) = sent_offer(&site).await;
    switch_on(&site, json!({"offer_enabled": true})).await;
    open(&site, &path, "Mozilla/5.0 Firefox/130.0").await;
    let later = open_after(7);
    assert_eq!(scan(&site, later).await, 1);
    let opened: String = sqlx::query_scalar("SELECT opened_at FROM crm_offer_seen")
        .fetch_one(&site.state.pool)
        .await
        .unwrap();
    let days = karb_core::jalali::persian_digits(&(later - t(&opened)).num_days().to_string());
    let text = karb_module_crm::NUDGE_TEXT;
    let (key, input, summary, provenance, stands) = whole_card(&site).await;
    assert_eq!(key, format!("offer:{id}"));
    assert_eq!(input, json!({"id": id, "body": text}));
    assert_eq!(
        summary,
        format!(
            "صفحهٔ پیشنهاد «آرایشگاه خیالی» باز شده و {days} روز است پاسخی نیامده. متن آماده:\n{text}"
        )
    );
    assert_eq!(provenance, "internal");
    let until: String = sqlx::query_scalar("SELECT valid_until FROM crm_offer WHERE id = ?")
        .bind(id)
        .fetch_one(&site.state.pool)
        .await
        .unwrap();
    let last: chrono::NaiveDate = until.parse().unwrap();
    // The first moment of the next day in Tehran, three and a half hours
    // ahead of UTC.
    let end = last
        .succ_opt()
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        - Duration::minutes(210);
    assert!(
        (stands - (end - later)).num_seconds().abs() <= 1,
        "{stands}"
    );
}

/// And for the request's case, with the site's name and, where the send's
/// rules refuse the name, without it. It stands as long as a request is worth
/// chasing.
#[tokio::test]
async fn a_request_card_is_this_whole() {
    for (name, body) in [
        (
            None,
            "سلام. درخواست شما به سایت من رسیده است. چه زمانی با شما تماس بگیریم؟",
        ),
        (
            Some("کلینیک نمونه"),
            "سلام. درخواست شما به کلینیک نمونه رسیده است. چه زمانی با شما تماس بگیریم؟",
        ),
        (
            Some("example.ir"),
            "سلام. درخواست شما رسیده است. چه زمانی با شما تماس بگیریم؟",
        ),
    ] {
        let site = clinic().await;
        if let Some(name) = name {
            sqlx::query(
                r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES ('site', ?, 1)"#,
            )
            .bind(
                json!({"name": name, "tagline": "", "primary_color": "#000000",
                       "show_tagline": false})
                .to_string(),
            )
            .execute(&site.state.pool)
            .await
            .unwrap();
        }
        let id = lead(&site, LEAD_PHONE).await;
        switch_on(&site, json!({"lead_enabled": true})).await;
        assert_eq!(scan(&site, days_later()).await, 1);
        let (key, input, summary, provenance, stands) = whole_card(&site).await;
        assert_eq!(key, format!("lead:{id}"));
        assert_eq!(input, json!({"id": id, "body": body}), "{name:?}");
        assert_eq!(
            summary,
            format!("یک درخواست بیش از ۲۴ ساعت بی‌پاسخ مانده است. متن آماده:\n{body}")
        );
        assert_eq!(provenance, "internal");
        assert!(
            (stands - Duration::days(14)).num_seconds().abs() <= 1,
            "{stands}"
        );
    }
}

#[tokio::test]
async fn a_read_without_its_number_says_so_and_files_nothing() {
    let site = clinic().await;
    let reads = site.state.modules.screen_reads();
    for name in ["leads.unanswered", "crm.offers_unanswered"] {
        let mut read = karb_core::module_db::Read::begin(&site.state.pool)
            .await
            .unwrap();
        let narrow = json!({"now": days_later().to_rfc3339()});
        assert!(
            reads.ask_as_host(&mut read, name, narrow).await.is_err(),
            "{name}"
        );
    }
}

#[tokio::test]
async fn a_request_that_cannot_be_read_is_left_out_of_the_read_alone() {
    let site = clinic().await;
    let broken = lead(&site, LEAD_PHONE).await;
    let sound = lead(&site, OTHER_PHONE).await;
    sqlx::query("UPDATE leads_lead SET data = 'x' WHERE id = ?")
        .bind(&broken)
        .execute(&site.state.pool)
        .await
        .unwrap();
    let mut read = karb_core::module_db::Read::begin(&site.state.pool)
        .await
        .unwrap();
    let narrow = json!({"now": days_later().to_rfc3339(), "after": 24});
    let told = site
        .state
        .modules
        .screen_reads()
        .ask_as_host(&mut read, "leads.unanswered", narrow)
        .await
        .unwrap()
        .unwrap();
    let rows = told["waiting"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{}", rows.len());
    assert_eq!(rows[0]["subject"], sound.as_str());
}

/// A booking card that could not be sent this evening is not filed.
#[tokio::test]
async fn a_booking_in_quiet_hours_or_not_to_be_contacted_gets_no_card() {
    let site = clinic().await;
    pending_booking(&site).await;
    switch_on(&site, json!({"booking_enabled": true})).await;
    run(
        &site,
        now(),
        "crm.outreach.settings_set",
        json!({"optout_line": "برای لغو ۱۱", "quiet_from_hour": 17, "quiet_to_hour": 7}),
    )
    .await;
    assert_eq!(scan(&site, tuesday_evening()).await, 0);
    allow_sms(&site).await;
    do_not_contact(&site, MOBILE).await;
    assert_eq!(scan(&site, tuesday_evening()).await, 0);
    assert!(cards(&site).await.is_empty());
}

/// A request whose data is no JSON can't be searched for its number: it is
/// passed over there, not a reason to give no request a card.
#[tokio::test]
async fn a_request_that_is_no_json_takes_nobody_elses_card() {
    let site = clinic().await;
    let broken = lead(&site, LEAD_PHONE).await;
    lead(&site, OTHER_PHONE).await;
    sqlx::query("UPDATE leads_lead SET data = 'x' WHERE id = ?")
        .bind(&broken)
        .execute(&site.state.pool)
        .await
        .unwrap();
    switch_on(&site, json!({"lead_enabled": true})).await;
    let out = try_scan(&site, days_later()).await.unwrap();
    assert_eq!(out["filed"], 1, "{out}");
    assert_eq!(cards(&site).await.len(), 1);
}
