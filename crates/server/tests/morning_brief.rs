//! The owner's morning brief (`karb_server::brief`): off by default, once a
//! morning across restarts, at the hour in the site's zone, counts and links
//! only.
//!
//! Runs on every build: a module that is compiled out has no rows seeded and
//! no line expected.

use async_trait::async_trait;
use chrono::{DateTime, Timelike, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{Capabilities, FakeMessenger, FakeSms};
use karb_core::clock::{FixedClock, to_db};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::inbox::{InboxItem, InboxSource};
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_state};
use karb_server::brief::{MAX_CHARS, SMS_MAX_UNITS, notice_inbox};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

const NAME: &str = "مریم رضایی";
const PHONE: &str = "09123456789";
const STOP: &str = "برای قطع: تنظیمات ← گزارش صبحگاهی";
/// 08:00 on 2026-12-23 in Tehran (UTC+3:30).
const EIGHT: &str = "2026-12-23T04:30:00Z";

fn time(t: &str) -> DateTime<Utc> {
    t.parse().unwrap()
}

fn owner() -> Actor {
    Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

fn at(now: &str) -> Ctx {
    Ctx {
        lang: None,
        actor: owner(),
        clock: Arc::new(FixedClock(time(now))),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    }
}

async fn boot(config: Config) -> AppState {
    boot_with(config, providers()).await
}

/// A Bale bot and an SMS provider, both fake.
fn providers() -> Capabilities {
    Capabilities::default()
        .with_messenger(Arc::new(FakeMessenger::default()))
        .with_sms(Arc::new(FakeSms::default()))
}

async fn boot_with(config: Config, caps: Capabilities) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    build_state(config, modules, caps).await.unwrap()
}

async fn run(state: &AppState, now: &str, command: &str, input: Value) -> Value {
    state.commands.run(&at(now), command, input).await.unwrap()
}

/// A site with the owner's Bale chat linked.
async fn site(dir: &Path) -> AppState {
    let state = boot(Config::minimal(dir)).await;
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "notify", "version": 0, "value": {"bale_chat_id": "777"}}),
    )
    .await;
    state
}

async fn switch_on(state: &AppState, quiet_line: bool) {
    run(
        state,
        EIGHT,
        "settings.update",
        json!({"group": "brief", "version": 0,
               "value": {"enabled": true, "hour": 8, "quiet_line": quiet_line}}),
    )
    .await;
}

async fn send(state: &AppState, now: &str) {
    run(state, now, "brief.send", json!({})).await;
}

async fn briefs(state: &AppState) -> Vec<String> {
    sqlx::query_scalar("SELECT body FROM outbox WHERE body LIKE 'گزارش صبح%' ORDER BY rowid")
        .fetch_all(&state.pool)
        .await
        .unwrap()
}

/// A row written straight into a module's table, so no alert of its own is
/// queued and its age is chosen.
async fn row(state: &AppState, table: &str, id: &str, data: Value, created: &str) {
    let sql = format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', ?, ?)"
    );
    let created = to_db(time(created));
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data.to_string())
        .bind(&created)
        .bind(&created)
        .execute(&state.pool)
        .await
        .unwrap();
}

/// One unanswered lead (two days old), one new shop request, one booking today,
/// each only where its module is compiled in. A build with none of the three
/// gets an inbox draft, so that something still waits.
async fn waiting_work(state: &AppState) {
    if cfg!(feature = "appointments") {
        row(
            state,
            "appointments_provider",
            "p1",
            json!({"name": "دکتر", "active": true}),
            "2026-12-01T04:00:00Z",
        )
        .await;
    }
    if cfg!(feature = "leads") {
        row(
            state,
            "leads_lead",
            "l1",
            json!({"name": NAME, "phone": PHONE, "status": "new"}),
            "2026-12-21T04:00:00Z",
        )
        .await;
    }
    if cfg!(feature = "shop") {
        row(
            state,
            "shop_shop_request",
            "r1",
            json!({"name": NAME, "phone": PHONE, "status": "new"}),
            "2026-12-23T01:00:00Z",
        )
        .await;
    }
    if cfg!(feature = "appointments") {
        row(
            state,
            "appointments_booking",
            "b1",
            json!({"name": NAME, "mobile": PHONE, "status": "booked",
                   "provider": "p1", "local_date": "2026-12-23"}),
            "2026-12-20T04:00:00Z",
        )
        .await;
    }
    if !cfg!(any(
        feature = "leads",
        feature = "shop",
        feature = "appointments"
    )) {
        row(
            state,
            "crm_crm_outreach_draft",
            "d0",
            json!({"state": "draft"}),
            "2026-12-22T04:00:00Z",
        )
        .await;
    }
}

#[tokio::test]
async fn it_is_off_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    waiting_work(&state).await;
    send(&state, EIGHT).await;
    assert!(briefs(&state).await.is_empty());
}

#[tokio::test]
async fn an_empty_day_sends_nothing_and_stays_decided() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    send(&state, EIGHT).await;
    assert!(briefs(&state).await.is_empty());
    // Work arriving later that morning does not bring a late brief.
    waiting_work(&state).await;
    send(&state, "2026-12-23T05:00:00Z").await;
    assert!(briefs(&state).await.is_empty());
}

#[tokio::test]
async fn an_empty_day_sends_one_line_when_asked_to() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    send(&state, "2026-12-23T04:40:00Z").await;
    let got = briefs(&state).await;
    assert_eq!(got.len(), 1);
    assert_eq!(channels(&state).await, ["bale"]);
    assert_eq!(got[0].lines().count(), 2, "{}", got[0]);
    assert!(got[0].ends_with(STOP), "{}", got[0]);
}

#[tokio::test]
async fn a_quiet_morning_sends_no_sms_and_stays_decided() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(Config::minimal(dir.path())).await;
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "notify", "version": 0, "value": {"sms_phone": PHONE}}),
    )
    .await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    assert!(briefs(&state).await.is_empty());
    // Work arriving later that morning does not bring a late brief.
    waiting_work(&state).await;
    send(&state, "2026-12-23T05:00:00Z").await;
    assert!(briefs(&state).await.is_empty());
    // The next morning has something to say, so the SMS goes.
    send(&state, "2026-12-24T04:30:00Z").await;
    assert_eq!(channels(&state).await, ["sms"]);
}

#[tokio::test]
async fn it_holds_counts_and_links_and_no_name_or_number() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    send(&state, EIGHT).await;
    let got = briefs(&state).await;
    assert_eq!(got.len(), 1);
    let text = &got[0];
    for (compiled, line) in [
        (cfg!(feature = "leads"), "۱ درخواست بی‌پاسخ، قدیمی‌ترین ۲ روز"),
        (cfg!(feature = "shop"), "۱ درخواست خرید تازه"),
        (cfg!(feature = "appointments"), "۱ نوبت امروز"),
    ] {
        assert_eq!(text.contains(line), compiled, "{line}: {text}");
    }
    assert!(!text.contains("بخشی خوانده نشد"), "{text}");
    assert!(text.contains("admin/"), "{text}");
    assert!(!text.contains("مریم") && !text.contains("رضایی"), "{text}");
    assert!(
        !text.contains(PHONE) && !text.contains("9123456789"),
        "{text}"
    );
    assert!(text.chars().count() <= MAX_CHARS, "{text}");
}

#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn a_module_that_is_off_is_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    run(
        &state,
        EIGHT,
        "modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    send(&state, EIGHT).await;
    let got = briefs(&state).await;
    assert_eq!(got.len(), 1);
    assert!(!got[0].contains("خرید"), "{}", got[0]);
    assert!(got[0].contains("نوبت امروز"), "{}", got[0]);
}

#[tokio::test]
async fn two_restarts_on_one_morning_send_it_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    send(&state, EIGHT).await;
    drop(state);
    for now in ["2026-12-23T05:00:00Z", "2026-12-23T06:00:00Z"] {
        let state = boot(Config::minimal(dir.path())).await;
        send(&state, now).await;
        assert_eq!(briefs(&state).await.len(), 1, "{now}");
    }
    // The next morning has its own.
    let state = boot(Config::minimal(dir.path())).await;
    send(&state, "2026-12-24T04:30:00Z").await;
    assert_eq!(briefs(&state).await.len(), 2);
}

#[tokio::test]
async fn the_hour_is_read_in_the_sites_zone() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    // 07:59 in Tehran, then well past the window (12:00).
    send(&state, "2026-12-23T04:29:00Z").await;
    send(&state, "2026-12-23T08:30:00Z").await;
    assert!(briefs(&state).await.is_empty());
    drop(state);
    // In Dubai (UTC+4) 04:00Z is already 08:00.
    let mut config = Config::minimal(dir.path());
    config.timezone = "Asia/Dubai".into();
    let state = boot(config).await;
    send(&state, "2026-12-23T04:00:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
}

#[tokio::test]
async fn with_no_channel_nothing_is_recorded_and_a_later_link_still_gets_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(Config::minimal(dir.path())).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    assert!(briefs(&state).await.is_empty());
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "notify", "version": 0, "value": {"bale_chat_id": "777"}}),
    )
    .await;
    send(&state, "2026-12-23T04:40:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
}

/// One waiting inbox item: an outreach draft of the `crm` module.
async fn waiting_draft(state: &AppState) {
    row(
        state,
        "crm_crm_outreach_draft",
        "d1",
        json!({"state": "draft"}),
        "2026-12-22T04:00:00Z",
    )
    .await;
}

/// The queued inbox notices.
async fn notices(state: &AppState) -> usize {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE body LIKE '%منتظر تصمیم%'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    n as usize
}

async fn channels(state: &AppState) -> Vec<String> {
    sqlx::query_scalar("SELECT channel FROM outbox WHERE body LIKE 'گزارش صبح%' ORDER BY rowid")
        .fetch_all(&state.pool)
        .await
        .unwrap()
}

/// One thing waiting, whatever the time.
struct OneWaiting;

#[async_trait]
impl InboxSource for OneWaiting {
    fn name(&self) -> &'static str {
        "stub"
    }
    async fn waiting(&self, _: &Ctx, _: u32) -> anyhow::Result<Vec<InboxItem>> {
        Ok(Vec::new())
    }
    async fn count(&self) -> anyhow::Result<u64> {
        Ok(1)
    }
}

/// What the notice would count at `now`.
async fn noticeable(state: &AppState, now: &str) -> u64 {
    notice_inbox(
        vec![Arc::new(OneWaiting)],
        state.settings.clone(),
        state.pool.clone(),
        Arc::new(FixedClock(time(now))),
    )
    .unwrap()
    .count()
    .await
}

#[tokio::test]
async fn the_notice_is_held_only_until_the_sent_briefs_window_ends() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_draft(&state).await;
    // Before the brief goes, nothing is held.
    assert_eq!(noticeable(&state, EIGHT).await, 1);
    send(&state, "2026-12-23T05:00:00Z").await;
    let got = briefs(&state).await;
    assert!(got[0].contains("۱ مورد در صندوق تأیید"), "{}", got[0]);
    // 10:59, then 11:00 in Tehran.
    assert_eq!(noticeable(&state, "2026-12-23T07:29:00Z").await, 0);
    assert_eq!(noticeable(&state, "2026-12-23T07:30:00Z").await, 1);
}

#[tokio::test]
async fn a_missed_late_or_unsent_brief_holds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    // No channel: the brief cannot be queued.
    let state = boot(Config::minimal(dir.path())).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    assert_eq!(noticeable(&state, EIGHT).await, 1);
    // Switched on or run after the window.
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    send(&state, "2026-12-23T09:00:00Z").await;
    assert_eq!(noticeable(&state, "2026-12-23T09:00:00Z").await, 1);
}

#[tokio::test]
async fn the_servers_own_notice_job_is_held_after_a_brief() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    // The hold reads the real clock: the brief's hour is the current one.
    let now = chrono::Utc::now();
    let stamp = to_db(now);
    let hour = now.with_timezone(&state.config.tz()).hour();
    run(
        &state,
        &stamp,
        "settings.update",
        json!({"group": "brief", "version": 0,
               "value": {"enabled": true, "hour": hour, "quiet_line": true}}),
    )
    .await;
    waiting_draft(&state).await;
    send(&state, &stamp).await;
    run(&state, &stamp, "inbox.notice", json!({})).await;
    assert_eq!(notices(&state).await, 0);
}

#[tokio::test]
async fn with_the_brief_off_the_notice_runs_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    waiting_draft(&state).await;
    run(&state, EIGHT, "inbox.notice", json!({})).await;
    assert_eq!(notices(&state).await, 1);
}

#[tokio::test]
async fn with_bale_and_sms_both_set_only_bale_is_used() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(Config::minimal(dir.path())).await;
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "notify", "version": 0,
               "value": {"bale_chat_id": "777", "sms_phone": PHONE}}),
    )
    .await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    send(&state, EIGHT).await;
    assert_eq!(channels(&state).await, ["bale"]);
}

#[tokio::test]
async fn with_no_bale_the_sms_has_no_link_and_fits_two_parts() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(Config::minimal(dir.path())).await;
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "notify", "version": 0, "value": {"sms_phone": PHONE}}),
    )
    .await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    waiting_draft(&state).await;
    send(&state, EIGHT).await;
    assert_eq!(channels(&state).await, ["sms"]);
    let text = briefs(&state).await.remove(0);
    assert!(!text.contains("http") && !text.contains("admin"), "{text}");
    assert!(text.encode_utf16().count() <= SMS_MAX_UNITS, "{text}");
    assert_eq!(
        text.contains("نوبت امروز"),
        cfg!(feature = "appointments"),
        "{text}"
    );
}

#[tokio::test]
async fn the_window_is_three_hours_from_the_set_hour() {
    for (now, sent) in [
        // 10:59 and 11:00 in Tehran, for the hour 8.
        ("2026-12-23T07:29:00Z", 1),
        ("2026-12-23T07:30:00Z", 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let state = site(dir.path()).await;
        switch_on(&state, true).await;
        send(&state, now).await;
        assert_eq!(briefs(&state).await.len(), sent, "{now}");
    }
}

#[tokio::test]
async fn a_late_hour_has_its_three_hours_across_midnight_and_sends_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    run(
        &state,
        EIGHT,
        "settings.update",
        json!({"group": "brief", "version": 0,
               "value": {"enabled": true, "hour": 23, "quiet_line": true}}),
    )
    .await;
    // 01:30 on the 24th in Tehran: still the window of the 23rd.
    send(&state, "2026-12-23T22:00:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
    // 00:30 belongs to the same window: not a second one.
    send(&state, "2026-12-23T21:00:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
    // 02:00 is past it. 23:00 on the 24th is the calendar day that already
    // had one at 01:30; 23:00 on the 25th is the next.
    send(&state, "2026-12-23T22:30:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
    send(&state, "2026-12-24T19:30:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
    send(&state, "2026-12-25T19:30:00Z").await;
    assert_eq!(briefs(&state).await.len(), 2);
}

#[tokio::test]
async fn an_unreadable_part_says_so_and_costs_only_its_line() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    waiting_work(&state).await;
    // The inbox's crm source and nothing else loses its table.
    sqlx::query("DROP TABLE crm_crm_outreach_draft")
        .execute(&state.pool)
        .await
        .unwrap();
    send(&state, EIGHT).await;
    let text = briefs(&state).await.remove(0);
    assert!(text.contains("بخشی خوانده نشد"), "{text}");
    assert_eq!(
        text.contains("نوبت امروز"),
        cfg!(feature = "appointments"),
        "{text}"
    );
    assert!(!text.contains("چیز تازه‌ای"), "{text}");
}

#[tokio::test]
async fn an_unreadable_inbox_on_an_empty_day_is_not_called_quiet() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    sqlx::query("DROP TABLE crm_crm_outreach_draft")
        .execute(&state.pool)
        .await
        .unwrap();
    send(&state, EIGHT).await;
    let text = briefs(&state).await.remove(0);
    assert!(text.contains("بخشی خوانده نشد"), "{text}");
    assert!(!text.contains("چیز تازه‌ای"), "{text}");
}

#[cfg(all(feature = "leads", feature = "appointments"))]
#[tokio::test]
async fn each_number_is_what_its_screen_shows() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    for (id, status, provider) in [
        ("b2", "attended", "p1"),
        ("b3", "pending_payment", "p1"),
        ("b4", "cancelled", "p1"),
        // No column on the day screen.
        ("b5", "booked", "gone"),
    ] {
        row(
            &state,
            "appointments_booking",
            id,
            json!({"status": status, "provider": provider, "local_date": "2026-12-23"}),
            "2026-12-20T04:00:00Z",
        )
        .await;
    }
    // Answered: not in the `?status=new` list.
    row(
        &state,
        "leads_lead",
        "l2",
        json!({"status": "contacted"}),
        "2026-12-20T04:00:00Z",
    )
    .await;
    send(&state, EIGHT).await;
    let text = briefs(&state).await.remove(0);
    assert!(text.contains("۳ نوبت امروز"), "{text}");
    assert!(text.contains("۱ درخواست بی‌پاسخ"), "{text}");
}

#[tokio::test]
async fn every_brief_says_how_to_stop_it_within_the_limits() {
    for (notify, limit) in [
        (json!({"bale_chat_id": "777"}), MAX_CHARS),
        (json!({"sms_phone": PHONE}), SMS_MAX_UNITS),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(Config::minimal(dir.path())).await;
        run(
            &state,
            EIGHT,
            "settings.update",
            json!({"group": "notify", "version": 0, "value": notify}),
        )
        .await;
        switch_on(&state, false).await;
        waiting_work(&state).await;
        waiting_draft(&state).await;
        send(&state, EIGHT).await;
        let text = briefs(&state).await.remove(0);
        assert!(text.ends_with(STOP), "{text}");
        assert!(text.encode_utf16().count() <= limit, "{text}");
    }
}

async fn set(state: &AppState, group: &str, version: i64, value: Value) {
    run(
        state,
        EIGHT,
        "settings.update",
        json!({"group": group, "version": version, "value": value}),
    )
    .await;
}

/// `(status, body)` of every queued brief.
async fn rows(state: &AppState) -> Vec<(String, String)> {
    sqlx::query_as("SELECT status, body FROM outbox WHERE channel IN ('bale', 'sms')")
        .fetch_all(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn nothing_is_queued_for_a_channel_the_site_cannot_send_on() {
    let both = json!({"bale_chat_id": "777", "sms_phone": PHONE});
    let dir = tempfile::tempdir().unwrap();
    let state = boot_with(Config::minimal(dir.path()), Capabilities::default()).await;
    set(&state, "notify", 0, both).await;
    switch_on(&state, false).await;
    waiting_work(&state).await;
    send(&state, EIGHT).await;
    assert!(rows(&state).await.is_empty());
    drop(state);
    // The day was not decided: a provider set up within the window sends it,
    // here by SMS since there is still no bot.
    let caps = Capabilities::default().with_sms(Arc::new(FakeSms::default()));
    let state = boot_with(Config::minimal(dir.path()), caps).await;
    send(&state, "2026-12-23T04:40:00Z").await;
    assert_eq!(channels(&state).await, ["sms"]);
}

#[tokio::test]
async fn a_brief_that_did_not_leave_on_its_day_never_leaves() {
    let dir = tempfile::tempdir().unwrap();
    let messenger = Arc::new(FakeMessenger::default());
    messenger
        .down
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let caps = Capabilities::default().with_messenger(messenger.clone());
    let state = boot_with(Config::minimal(dir.path()), caps).await;
    set(&state, "notify", 0, json!({"bale_chat_id": "777"})).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    run(&state, EIGHT, "outbox.send", json!({})).await;
    assert_eq!(rows(&state).await[0].0, "pending");
    // The bot is back the next morning: yesterday's brief is gone.
    messenger
        .down
        .store(false, std::sync::atomic::Ordering::SeqCst);
    run(&state, "2026-12-24T04:00:00Z", "outbox.send", json!({})).await;
    assert!(messenger.sent.lock().unwrap().is_empty());
    assert!(rows(&state).await.is_empty());
}

#[tokio::test]
async fn a_failed_brief_of_an_earlier_day_cannot_be_retried() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    sqlx::query("UPDATE outbox SET status = 'failed'")
        .execute(&state.pool)
        .await
        .unwrap();
    // The same day keeps its text, the next day does not.
    run(&state, "2026-12-23T12:00:00Z", "outbox.send", json!({})).await;
    assert!(!rows(&state).await[0].1.is_empty());
    run(&state, "2026-12-24T04:00:00Z", "outbox.send", json!({})).await;
    assert_eq!(rows(&state).await, [("failed".to_owned(), String::new())]);
}

#[tokio::test]
async fn a_brief_that_left_stands_for_the_days_inbox_notice() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, false).await;
    waiting_draft(&state).await;
    send(&state, EIGHT).await;
    run(&state, EIGHT, "outbox.send", json!({})).await;
    assert_eq!(rows(&state).await[0].0, "sent");
    // Well after the window, and up to a day and ten minutes later.
    assert_eq!(noticeable(&state, "2026-12-23T12:00:00Z").await, 0);
    assert_eq!(noticeable(&state, "2026-12-24T04:39:00Z").await, 0);
    assert_eq!(noticeable(&state, "2026-12-24T04:40:00Z").await, 1);
}

#[tokio::test]
async fn a_brief_without_the_inboxs_number_holds_no_notice() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    switch_on(&state, true).await;
    send(&state, EIGHT).await;
    run(&state, EIGHT, "outbox.send", json!({})).await;
    assert_eq!(noticeable(&state, EIGHT).await, 1);
}

/// An owner account with a live chat link, as the account page leaves it.
async fn linked_owner(state: &AppState, external_ref: &str, expires: &str) {
    // Made at run time: no secret literal in the source.
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let id = karb_core::auth::create_user(&state.pool, "boss", &password, "admin")
        .await
        .unwrap()
        .sub;
    sqlx::query(
        "INSERT INTO chat_link (id, user_id, external_ref, token_hash, created_at, expires_at)
         VALUES ('c1', ?, ?, 'h', '2026-12-01T00:00:00.000Z', ?)",
    )
    .bind(id)
    .bind(external_ref)
    .bind(to_db(time(expires)))
    .execute(&state.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn an_owners_linked_chat_is_used_when_the_setting_is_empty() {
    for (expires, sent) in [("2027-01-01T00:00:00Z", 1), ("2026-12-01T00:00:00Z", 0)] {
        let dir = tempfile::tempdir().unwrap();
        let state = boot(Config::minimal(dir.path())).await;
        linked_owner(&state, "bale:555", expires).await;
        switch_on(&state, true).await;
        send(&state, EIGHT).await;
        let to: Vec<(String, String)> = sqlx::query_as("SELECT channel, recipient FROM outbox")
            .fetch_all(&state.pool)
            .await
            .unwrap();
        assert_eq!(to.len(), sent, "{expires}");
        assert!(to.iter().all(|(c, r)| c == "bale" && r == "555"), "{to:?}");
    }
}

#[tokio::test]
async fn a_changed_hour_never_brings_a_second_brief_that_day() {
    let dir = tempfile::tempdir().unwrap();
    let state = site(dir.path()).await;
    set(
        &state,
        "brief",
        0,
        json!({"enabled": true, "hour": 23, "quiet_line": true}),
    )
    .await;
    // 01:30 on the 24th: the late window of the 23rd.
    send(&state, "2026-12-23T22:00:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
    set(
        &state,
        "brief",
        1,
        json!({"enabled": true, "hour": 8, "quiet_line": true}),
    )
    .await;
    // 08:00 and, after another change, 10:00 on the same 24th.
    send(&state, "2026-12-24T04:30:00Z").await;
    set(
        &state,
        "brief",
        2,
        json!({"enabled": true, "hour": 10, "quiet_line": true}),
    )
    .await;
    send(&state, "2026-12-24T06:30:00Z").await;
    assert_eq!(briefs(&state).await.len(), 1);
}

/// An account-page link may belong to another bot than the site's, so SMS
/// comes first where it can send.
#[tokio::test]
async fn sms_comes_before_a_chat_linked_on_the_account_page() {
    let bot_only = || Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    for (caps, channel) in [(providers(), "sms"), (bot_only(), "bale")] {
        let dir = tempfile::tempdir().unwrap();
        let state = boot_with(Config::minimal(dir.path()), caps).await;
        set(&state, "notify", 0, json!({"sms_phone": PHONE})).await;
        linked_owner(&state, "bale:555", "2027-01-01T00:00:00Z").await;
        switch_on(&state, false).await;
        waiting_work(&state).await;
        send(&state, EIGHT).await;
        assert_eq!(channels(&state).await, [channel]);
    }
}
