use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, FakeMessenger, Update};
use karb_core::clock::Clock;
use karb_core::command::{Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::notify::{self, LinkCode, NotifySettings};
use karb_core::policy::RolePolicy;
use karb_core::settings::{Registry, SettingsStore};
use karb_pages::settings::site::SiteSettings;
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

struct ManualClock(Mutex<DateTime<Utc>>);
impl ManualClock {
    fn advance(&self, d: Duration) {
        *self.0.lock().unwrap() += d;
    }
}
impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    ctx: Ctx,
    fake: Arc<FakeMessenger>,
    caps: Capabilities,
    store: SettingsStore,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 6, 10, 0, 0).unwrap(),
    )));
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let fake = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default().with_messenger(fake.clone());
    let mut reg = Registry::new();
    reg.register::<SiteSettings>();
    reg.register::<NotifySettings>();
    let store = SettingsStore::new(pool.clone(), Arc::new(reg), Bus::new());
    T {
        _dir: dir,
        pool,
        clock,
        ctx,
        fake,
        caps,
        store,
    }
}

fn human_ctx(t: &T) -> Ctx {
    Ctx {
        actor: Actor {
            sub: "u".into(),
            username: "u".into(),
            perms: vec!["notify:write".into()],
            kind: karb_core::auth::ActorKind::Human,
        },
        ..t.ctx.clone()
    }
}

async fn insert_code(t: &T, code: &str, expires_in: Duration, used: bool) {
    let exp = karb_core::clock::to_db(t.clock.now() + expires_in);
    let used_at = used.then(|| karb_core::clock::to_db(t.clock.now()));
    sqlx::query("INSERT INTO notify_link_codes (code, expires_at, used_at) VALUES (?, ?, ?)")
        .bind(code)
        .bind(exp)
        .bind(used_at)
        .execute(&t.pool)
        .await
        .unwrap();
}

fn say(t: &T, id: i64, chat: &str, text: &str) {
    t.fake.inbox.lock().unwrap().push(Update {
        update_id: id,
        chat_id: chat.into(),
        text: text.into(),
        ..Default::default()
    });
}

async fn linked(t: &T) -> Option<String> {
    t.store
        .get_typed::<NotifySettings>()
        .await
        .unwrap()
        .bale_chat_id
}

#[tokio::test]
async fn link_code_is_six_digits_and_expires() {
    let t = setup().await;
    let cmd = LinkCode::new(t.pool.clone());
    let out = cmd.execute(&t.ctx, Default::default()).await.unwrap();
    let code = out.code.clone();
    assert_eq!(code.len(), 6);
    assert!(code.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(out.expires_at, "2026-12-06T10:10:00.000Z");
    // A new code invalidates the earlier unused one.
    let second = cmd.execute(&t.ctx, Default::default()).await.unwrap();
    let live: Vec<(String,)> =
        sqlx::query_as("SELECT code FROM notify_link_codes WHERE used_at IS NULL")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(live, vec![(second.code.clone(),)]);
    // After 10 minutes it no longer links.
    t.clock.advance(Duration::minutes(10));
    say(&t, 1, "777", &second.code);
    let mut off = 0;
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(linked(&t).await, None);
}

#[tokio::test]
async fn link_code_is_ask_for_agents_and_runs_for_humans() {
    let t = setup().await;
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    cmds.register(LinkCode::new(t.pool.clone()));
    let out = cmds
        .run(&human_ctx(&t), "notify.link_code", json!({}))
        .await
        .unwrap();
    assert_eq!(out["code"].as_str().unwrap().len(), 6);
}

#[tokio::test]
async fn poll_links_matches_code_and_stores_chat() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    say(&t, 5, "777", " ۱۲۳۴۵۶ ");
    let mut off = 0;
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(off, 6);
    assert_eq!(linked(&t).await.as_deref(), Some("777"));
    let (event, actor): (String, String) = sqlx::query_as(
        "SELECT event, actor_kind FROM event_log WHERE entity_type = 'settings' AND entity_id = 'notify'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        (event.as_str(), actor.as_str()),
        ("settings.updated", "system")
    );
    let (cause, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT e.cause, s.version FROM event_log e JOIN settings s ON s.\"group\" = 'notify'
         WHERE e.entity_type = 'settings' AND e.entity_id = 'notify'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!((cause.as_deref(), version), (Some(notify::LINK_CAUSE), 1));
    let revisions: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM revisions WHERE entity = 'settings' AND entity_id = 'notify'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(revisions, 1);
    let (recipient, body): (String, String) =
        sqlx::query_as("SELECT recipient, body FROM outbox WHERE channel = 'bale'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(recipient, "777");
    assert_eq!(body, "گفتگوی بله به سایت سایت من وصل شد.");
    // Single use: replaying the code does nothing.
    say(&t, 6, "888", "123456");
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(off, 7);
    assert_eq!(linked(&t).await.as_deref(), Some("777"));
    assert_eq!(
        karb_core::eventlog::verify(&t.pool)
            .await
            .unwrap()
            .first_bad_seq,
        None
    );
}

/// Whoever's context the poller is handed, the link is the system's own act.
/// The database's error while a chat is linked keeps its kind and its words.
#[tokio::test]
async fn the_databases_error_at_a_link_is_no_rows() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(5), false).await;
    sqlx::query(
        "CREATE TRIGGER full BEFORE INSERT ON settings
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    say(&t, 5, "777", "123456");
    let e = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut 0)
        .await
        .unwrap_err();
    let words = format!("{e:#}");
    assert!(
        words.contains("linking the Bale chat: ") && words.contains("disk full"),
        "{words}"
    );
    assert_eq!(CommandError::Other(e).row_fault(), None);
}

#[tokio::test]
async fn a_link_is_recorded_as_the_system_whoever_polls() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    say(&t, 1, "777", "123456");
    let n = notify::poll_links(&t.store, &t.caps, &human_ctx(&t), &mut 0)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let actor: String = sqlx::query_scalar(
        "SELECT actor_kind FROM event_log WHERE entity_type = 'settings' AND entity_id = 'notify'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(actor, "system");
}

/// The poller asks this before it calls Bale at all.
#[tokio::test]
async fn a_code_is_live_until_its_time_and_not_after() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    let live = async |minutes| {
        let at = t.clock.now() + Duration::minutes(minutes);
        notify::has_live_code(&t.pool, at).await.unwrap()
    };
    assert!(live(9).await);
    assert!(!live(10).await);
}

#[tokio::test]
async fn expired_or_used_code_ignored() {
    let t = setup().await;
    insert_code(&t, "111111", Duration::minutes(-1), false).await;
    insert_code(&t, "222222", Duration::minutes(10), true).await;
    say(&t, 1, "777", "111111");
    say(&t, 2, "777", "222222");
    say(&t, 3, "777", "hello");
    let mut off = 0;
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(off, 4);
    assert_eq!(linked(&t).await, None);
    let (c,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM outbox")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(c, 0);
}

#[tokio::test]
async fn owner_without_link_writes_nothing() {
    let t = setup().await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(!notify::owner(&mut tx, &t.ctx, "hi").await.unwrap());
    tx.commit().await.unwrap();
    let (c,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM outbox")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(c, 0);
}

#[tokio::test]
async fn owner_with_link_enqueues_in_tx() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    say(&t, 1, "777", "123456");
    let mut off = 0;
    notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    sqlx::query("DELETE FROM outbox")
        .execute(&t.pool)
        .await
        .unwrap();

    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(notify::owner(&mut tx, &t.ctx, "سرنخ جدید").await.unwrap());
    tx.rollback().await.unwrap(); // nothing is written
    let (c,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM outbox")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(c, 0);

    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(notify::owner(&mut tx, &t.ctx, "سرنخ جدید").await.unwrap());
    tx.commit().await.unwrap();
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT recipient, body FROM outbox WHERE channel = 'bale'")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(rows, vec![("777".to_string(), "سرنخ جدید".to_string())]);
}

#[tokio::test]
async fn five_wrong_guesses_burn_the_code() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    for i in 1..=5 {
        say(&t, i, "999", &format!("00000{i}"));
    }
    say(&t, 6, "999", "hello"); // chatter does not count
    say(&t, 7, "777", "123456");
    let mut off = 0;
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(linked(&t).await, None);
}

#[tokio::test]
async fn chatter_and_four_misses_do_not_burn() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    for i in 1..=4 {
        say(&t, i, "999", &format!("00000{i}"));
    }
    for i in 5..=9 {
        say(&t, i, "999", "salam");
    }
    say(&t, 10, "777", "123456");
    let mut off = 0;
    let n = notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn issuing_a_code_is_logged_without_the_code() {
    let t = setup().await;
    let out = LinkCode::new(t.pool.clone())
        .execute(&t.ctx, Default::default())
        .await
        .unwrap();
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT event, before, after FROM event_log WHERE entity_type = 'notify_link_code'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "link_code.issued");
    let all: String = sqlx::query_scalar(
        "SELECT group_concat(coalesce(before,'') || coalesce(after,'') || id || entity_id, '|') FROM event_log",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert!(all.contains(&out.expires_at));
    assert!(!all.contains(&out.code));
}

#[tokio::test]
async fn link_emits_settings_changed() {
    let t = setup().await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    say(&t, 1, "777", "123456");
    let bus = Bus::new();
    let mut rx = bus.subscribe();
    let mut reg = Registry::new();
    reg.register::<SiteSettings>();
    reg.register::<NotifySettings>();
    let store = SettingsStore::new(t.pool.clone(), Arc::new(reg), bus);
    let mut off = 0;
    notify::poll_links(&store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    assert_eq!(
        rx.try_recv().unwrap(),
        karb_core::events::Event::SettingsChanged {
            group: "notify".into()
        }
    );
}

async fn seed_notify(t: &T, value: serde_json::Value) {
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('notify', ?, 1)"#)
        .bind(value.to_string())
        .execute(&t.pool)
        .await
        .unwrap();
}

async fn outbox_rows(t: &T) -> Vec<(String, String, String)> {
    sqlx::query_as("SELECT channel, recipient, body FROM outbox ORDER BY channel")
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn owner_fans_out_to_bale_and_sms() {
    let t = setup().await;
    seed_notify(
        &t,
        json!({"bale_chat_id": "777", "sms_phone": "۰۹۱۲ ۳۴۵ ۶۷۸۹"}),
    )
    .await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(notify::owner(&mut tx, &t.ctx, "سرنخ جدید").await.unwrap());
    tx.commit().await.unwrap();
    assert_eq!(
        outbox_rows(&t).await,
        vec![
            ("bale".into(), "777".into(), "سرنخ جدید".into()),
            ("sms".into(), "09123456789".into(), "سرنخ جدید".into()),
        ]
    );
}

#[tokio::test]
async fn owner_with_only_sms_still_notifies() {
    let t = setup().await;
    seed_notify(&t, json!({"sms_phone": "09123456789"})).await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(notify::owner(&mut tx, &t.ctx, "hi").await.unwrap());
    tx.commit().await.unwrap();
    let rows = outbox_rows(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "sms");
}

#[tokio::test]
async fn owner_via_limits_the_channels() {
    let t = setup().await;
    seed_notify(
        &t,
        json!({"bale_chat_id": "777", "sms_phone": "09123456789"}),
    )
    .await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(
        notify::owner_via(&mut tx, &t.ctx, "b", true, false)
            .await
            .unwrap()
    );
    assert!(
        notify::owner_via(&mut tx, &t.ctx, "s", false, true)
            .await
            .unwrap()
    );
    assert!(
        !notify::owner_via(&mut tx, &t.ctx, "x", false, false)
            .await
            .unwrap()
    );
    tx.commit().await.unwrap();
    assert_eq!(
        outbox_rows(&t).await,
        vec![
            ("bale".into(), "777".into(), "b".into()),
            ("sms".into(), "09123456789".into(), "s".into()),
        ]
    );
}

/// Asking for a channel that is not set up queues nothing.
#[tokio::test]
async fn owner_via_skips_a_channel_not_set_up() {
    let t = setup().await;
    seed_notify(&t, json!({"sms_phone": "09123456789"})).await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(
        !notify::owner_via(&mut tx, &t.ctx, "b", true, false)
            .await
            .unwrap()
    );
    tx.commit().await.unwrap();
    assert!(outbox_rows(&t).await.is_empty());
}

#[tokio::test]
async fn linking_bale_keeps_the_sms_number() {
    let t = setup().await;
    seed_notify(&t, json!({"sms_phone": "09123456789"})).await;
    insert_code(&t, "123456", Duration::minutes(10), false).await;
    say(&t, 1, "777", "123456");
    let mut off = 0;
    notify::poll_links(&t.store, &t.caps, &t.ctx, &mut off)
        .await
        .unwrap();
    let s = t.store.get_typed::<NotifySettings>().await.unwrap();
    assert_eq!(s.bale_chat_id.as_deref(), Some("777"));
    assert_eq!(s.sms_phone.as_deref(), Some("09123456789"));
}

#[test]
fn sms_number_must_be_an_iranian_mobile() {
    use karb_core::settings::SettingsGroup;
    let with = |p: &str| NotifySettings {
        sms_phone: Some(p.into()),
        ..Default::default()
    };
    assert!(with("09123456789").check().is_ok());
    assert!(with("").check().is_ok(), "empty means off");
    let err = with("12345").check().unwrap_err();
    assert!(err.codes.contains_key("/sms_phone"), "{err:?}");
}
