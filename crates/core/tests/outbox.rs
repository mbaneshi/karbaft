use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::ids::UuidV7;
use karb_core::outbox;
use sqlx::SqlitePool;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// A clock the test moves by hand.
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
    T {
        _dir: dir,
        pool,
        clock,
        ctx,
        fake,
        caps,
    }
}

async fn enqueue(t: &T, recipient: &str, body: &str) -> String {
    let mut tx = t.pool.begin().await.unwrap();
    let id = outbox::enqueue(&mut tx, &t.ctx, "bale", recipient, body)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    id
}

type Row = (String, i64, String, Option<String>, Option<String>);

async fn row(pool: &SqlitePool, id: &str) -> Row {
    sqlx::query_as("SELECT status, attempts, next_at, last_error, sent_at FROM outbox WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn at(clock: &ManualClock, d: Duration) -> String {
    karb_core::clock::to_db(clock.now() + d)
}

#[tokio::test]
async fn enqueue_is_part_of_caller_tx() {
    let t = setup().await;
    let mut tx = t.pool.begin().await.unwrap();
    outbox::enqueue(&mut tx, &t.ctx, "bale", "777", "hi")
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM outbox")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);

    let id = enqueue(&t, "777", "hi").await;
    let (status, attempts, next_at, last_error, sent_at) = row(&t.pool, &id).await;
    assert_eq!(status, "pending");
    assert_eq!(attempts, 0);
    assert_eq!(next_at, at(&t.clock, Duration::zero()));
    assert_eq!(last_error, None);
    assert_eq!(sent_at, None);
}

#[tokio::test]
async fn run_due_sends_and_marks_sent() {
    let t = setup().await;
    let id = enqueue(&t, "777", "سرنخ تازه").await;
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(
        *t.fake.sent.lock().unwrap(),
        vec![("777".to_owned(), "سرنخ تازه".to_owned())]
    );
    let (status, attempts, _, last_error, sent_at) = row(&t.pool, &id).await;
    assert_eq!(status, "sent");
    assert_eq!(attempts, 1);
    assert_eq!(last_error, None);
    assert_eq!(sent_at, Some(at(&t.clock, Duration::zero())));

    // a sent row is never sent again
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(t.fake.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn unavailable_backs_off_30s_then_2m() {
    let t = setup().await;
    let id = enqueue(&t, "777", "hi").await;
    t.fake.down.store(true, Ordering::SeqCst);

    outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    let (status, attempts, next_at, last_error, _) = row(&t.pool, &id).await;
    assert_eq!((status.as_str(), attempts), ("pending", 1));
    assert_eq!(next_at, at(&t.clock, Duration::seconds(30)));
    assert!(last_error.unwrap().contains("unavailable"));

    // not due yet: nothing is attempted
    t.clock.advance(Duration::seconds(29));
    outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(row(&t.pool, &id).await.1, 1);

    t.clock.advance(Duration::seconds(1));
    outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    let (status, attempts, next_at, _, _) = row(&t.pool, &id).await;
    assert_eq!((status.as_str(), attempts), ("pending", 2));
    assert_eq!(next_at, at(&t.clock, Duration::minutes(2)));

    // back up: the next due run delivers
    t.fake.down.store(false, Ordering::SeqCst);
    t.clock.advance(Duration::minutes(2));
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let (status, attempts, _, _, _) = row(&t.pool, &id).await;
    assert_eq!((status.as_str(), attempts), ("sent", 3));
}

#[tokio::test]
async fn six_failures_mark_failed() {
    let t = setup().await;
    let id = enqueue(&t, "777", "hi").await;
    t.fake.down.store(true, Ordering::SeqCst);
    let waits = [30, 120, 600, 3600, 21600];
    for (i, w) in waits.iter().enumerate() {
        outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
            .await
            .unwrap();
        let (status, attempts, next_at, _, _) = row(&t.pool, &id).await;
        assert_eq!((status.as_str(), attempts), ("pending", i as i64 + 1));
        assert_eq!(next_at, at(&t.clock, Duration::seconds(*w)));
        t.clock.advance(Duration::seconds(*w));
    }
    outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    let (status, attempts, _, last_error, _) = row(&t.pool, &id).await;
    assert_eq!((status.as_str(), attempts), ("failed", 6));
    assert!(last_error.is_some());

    // failed rows are never retried
    t.fake.down.store(false, Ordering::SeqCst);
    t.clock.advance(Duration::days(1));
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert!(t.fake.sent.lock().unwrap().is_empty());
}

#[tokio::test]
async fn invalid_recipient_fails_immediately() {
    let t = setup().await;
    let bad = enqueue(&t, "0", "hi").await;
    let good = enqueue(&t, "777", "hi").await;
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let (status, attempts, _, last_error, sent_at) = row(&t.pool, &bad).await;
    assert_eq!((status.as_str(), attempts), ("failed", 1));
    assert_eq!(last_error.as_deref(), Some("invalid recipient"));
    assert_eq!(sent_at, None);
    assert_eq!(row(&t.pool, &good).await.0, "sent");
}

#[tokio::test]
async fn no_messenger_leaves_pending() {
    let t = setup().await;
    let id = enqueue(&t, "777", "hi").await;
    let n = outbox::run_due(&t.pool, &Capabilities::default(), t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 0);
    let (status, attempts, _, _, _) = row(&t.pool, &id).await;
    assert_eq!((status.as_str(), attempts), ("pending", 0));
}

#[tokio::test]
async fn limit_caps_one_run_and_last_error_is_truncated() {
    let t = setup().await;
    for i in 0..3 {
        enqueue(&t, "777", &format!("m{i}")).await;
    }
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 2)
        .await
        .unwrap();
    assert_eq!(n, 2);
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 2)
        .await
        .unwrap();
    assert_eq!(n, 1);

    let id = enqueue(&t, "777", "hi").await;
    *t.fake.fail_message.lock().unwrap() = Some("x".repeat(1000));
    t.fake.down.store(true, Ordering::SeqCst);
    outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    let last_error = row(&t.pool, &id).await.3.unwrap();
    assert_eq!(last_error.chars().count(), 300);
}

#[tokio::test]
async fn enqueue_rejects_unknown_channel() {
    let t = setup().await;
    let mut tx = t.pool.begin().await.unwrap();
    assert!(
        outbox::enqueue(&mut tx, &t.ctx, "pigeon", "777", "hi")
            .await
            .is_err()
    );
}

/// Each send takes 50 s of clock time and records the row's `next_at` (the
/// lease) as seen while sending.
struct Paced {
    clock: Arc<ManualClock>,
    pool: SqlitePool,
    down: bool,
    calls: Mutex<Vec<(String, String)>>,
}

#[async_trait::async_trait]
impl karb_core::capability::MessengerProvider for Paced {
    fn id(&self) -> &str {
        "paced"
    }
    async fn send(
        &self,
        chat_id: &str,
        _: &str,
    ) -> Result<String, karb_core::capability::CapabilityError> {
        let lease: String = sqlx::query_scalar("SELECT next_at FROM outbox WHERE recipient = ?")
            .bind(chat_id)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        self.calls.lock().unwrap().push((chat_id.to_owned(), lease));
        self.clock.advance(Duration::seconds(50));
        if self.down {
            Err(karb_core::capability::CapabilityError::Unavailable(
                "down".into(),
            ))
        } else {
            Ok("id".into())
        }
    }
    async fn updates(
        &self,
        _: i64,
    ) -> Result<Vec<karb_core::capability::Update>, karb_core::capability::CapabilityError> {
        Ok(Vec::new())
    }
}

#[tokio::test]
async fn lease_and_sent_at_use_each_rows_own_time() {
    let t = setup().await;
    let start = t.clock.now();
    let ids = [
        enqueue(&t, "1", "a").await,
        enqueue(&t, "2", "b").await,
        enqueue(&t, "3", "c").await,
    ];
    let paced = Arc::new(Paced {
        clock: t.clock.clone(),
        pool: t.pool.clone(),
        down: false,
        calls: Mutex::new(Vec::new()),
    });
    let caps = Capabilities::default().with_messenger(paced.clone());
    let n = outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 3);
    let to_db = karb_core::clock::to_db;
    for (k, id) in ids.iter().enumerate() {
        let claimed_at = start + Duration::seconds(50 * k as i64);
        // the lease is taken from the moment this row was claimed
        assert_eq!(
            paced.calls.lock().unwrap()[k].1,
            to_db(claimed_at + Duration::seconds(120)),
            "lease of row {k}"
        );
        // sent_at is when its send returned
        let sent_at = row(&t.pool, id).await.4;
        assert_eq!(sent_at, Some(to_db(claimed_at + Duration::seconds(50))));
    }
}

#[tokio::test]
async fn unavailable_stops_the_batch_and_backs_off_from_attempt_time() {
    let t = setup().await;
    let start = t.clock.now();
    let first = enqueue(&t, "1", "a").await;
    let second = enqueue(&t, "2", "b").await;
    let paced = Arc::new(Paced {
        clock: t.clock.clone(),
        pool: t.pool.clone(),
        down: true,
        calls: Mutex::new(Vec::new()),
    });
    let caps = Capabilities::default().with_messenger(paced.clone());
    outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    // the provider is down: one timeout per run, not one per row
    assert_eq!(paced.calls.lock().unwrap().len(), 1);
    let (status, attempts, next_at, _, _) = row(&t.pool, &first).await;
    assert_eq!((status.as_str(), attempts), ("pending", 1));
    // 30 s after the attempt finished, not after the run started
    assert_eq!(
        next_at,
        karb_core::clock::to_db(start + Duration::seconds(50 + 30))
    );
    // the untried row is untouched and still due
    let (status, attempts, next_at, _, _) = row(&t.pool, &second).await;
    assert_eq!((status.as_str(), attempts), ("pending", 0));
    assert_eq!(next_at, karb_core::clock::to_db(start));
}

/// A provider whose token was revoked: every call is rejected.
#[derive(Default)]
struct BadToken {
    calls: std::sync::atomic::AtomicUsize,
}

#[async_trait::async_trait]
impl karb_core::capability::MessengerProvider for BadToken {
    fn id(&self) -> &str {
        "bad-token"
    }
    async fn send(
        &self,
        _: &str,
        _: &str,
    ) -> Result<String, karb_core::capability::CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Err(karb_core::capability::CapabilityError::Auth)
    }
    async fn updates(
        &self,
        _: i64,
    ) -> Result<Vec<karb_core::capability::Update>, karb_core::capability::CapabilityError> {
        Err(karb_core::capability::CapabilityError::Auth)
    }
}

#[tokio::test]
async fn rejected_token_stops_the_batch_and_keeps_rows_pending() {
    let t = setup().await;
    let start = t.clock.now();
    let first = enqueue(&t, "1", "a").await;
    let second = enqueue(&t, "2", "b").await;
    let bad = Arc::new(BadToken::default());
    let caps = Capabilities::default().with_messenger(bad.clone());
    let n = outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 0);
    // a bad token is site-wide: one call per run, not one per row
    assert_eq!(bad.calls.load(Ordering::SeqCst), 1);
    // the tried row is not failed nor charged an attempt; it waits 10 min
    let (status, attempts, next_at, last_error, _) = row(&t.pool, &first).await;
    assert_eq!((status.as_str(), attempts), ("pending", 0));
    assert_eq!(
        last_error.as_deref(),
        Some("provider rejected the credentials")
    );
    assert_eq!(next_at, at(&t.clock, Duration::seconds(600)));
    // the untried row is untouched
    let (status, attempts, next_at, _, _) = row(&t.pool, &second).await;
    assert_eq!((status.as_str(), attempts), ("pending", 0));
    assert_eq!(next_at, karb_core::clock::to_db(start));

    // many runs later the rows are still there, not failed one by one
    for _ in 0..10 {
        t.clock.advance(Duration::seconds(600));
        outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
            .await
            .unwrap();
    }
    assert_eq!(row(&t.pool, &first).await.0, "pending");
    assert_eq!(row(&t.pool, &second).await.0, "pending");

    // once the token is fixed, both go out
    t.clock.advance(Duration::seconds(600));
    let n = outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

#[tokio::test]
async fn sms_rows_go_out_through_the_sms_capability() {
    let t = setup().await;
    let sms = Arc::new(karb_core::capability::FakeSms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let mut tx = t.pool.begin().await.unwrap();
    let id = outbox::enqueue(&mut tx, &t.ctx, "sms", "09123456789", "سرنخ تازه")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // Without an sms provider the row waits untouched.
    assert_eq!(
        outbox::run_due(&t.pool, &t.caps, t.clock.as_ref(), 20)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
            .await
            .unwrap(),
        1
    );
    assert_eq!(row(&t.pool, &id).await.0, "sent");
    assert_eq!(
        *sms.sent.lock().unwrap(),
        vec![("09123456789".to_string(), "سرنخ تازه".to_string())]
    );
}

/// One answer for every message it is asked about; none is an error.
struct Says(Option<outbox::Delivery>);

#[async_trait::async_trait]
impl outbox::DeliveryCheck for Says {
    async fn check(&self, _: &str, _: DateTime<Utc>) -> anyhow::Result<outbox::Delivery> {
        self.0.clone().ok_or_else(|| anyhow::anyhow!("cannot say"))
    }
}

async fn enqueue_for(t: &T, module: &str) -> String {
    let mut tx = t.pool.begin().await.unwrap();
    let id = outbox::enqueue_checked(&mut tx, &t.ctx, module, "bale", "777", module)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    id
}

#[tokio::test]
async fn a_module_is_asked_about_its_own_messages_only() {
    use outbox::Delivery;
    let t = setup().await;
    let later = t.clock.now() + Duration::hours(8);
    let held = enqueue_for(&t, "later").await;
    let dropped = enqueue_for(&t, "drop").await;
    let broken = enqueue_for(&t, "broken").await;
    let unknown = enqueue_for(&t, "gone").await;
    let fine = enqueue_for(&t, "fine").await;
    // Queued by no module with a check: a sign-in code, for one.
    let plain = enqueue(&t, "777", "code").await;
    let check = |module: &str, answer| {
        let check: Arc<dyn outbox::DeliveryCheck> = Arc::new(Says(answer));
        (module.to_owned(), check)
    };
    let checks = vec![
        check("later", Some(Delivery::Later(later))),
        check("drop", Some(Delivery::Drop("too old".into()))),
        check("broken", None),
        check("fine", Some(Delivery::Send)),
    ];
    let sent = outbox::run_due_checked(&t.pool, &t.caps, t.clock.as_ref(), 10, &checks)
        .await
        .unwrap();
    assert_eq!(sent, 2);
    for id in [&fine, &plain] {
        assert_eq!(row(&t.pool, id).await.0, "sent");
    }
    let (status, attempts, next_at, ..) = row(&t.pool, &held).await;
    assert_eq!((status.as_str(), attempts), ("pending", 0));
    assert_eq!(next_at, karb_core::clock::to_db(later));
    let (status, attempts, _, error, _) = row(&t.pool, &dropped).await;
    assert_eq!((status.as_str(), attempts), ("failed", 0));
    assert_eq!(error.as_deref(), Some("stopped: too old"));
    // A stop is listed, counts toward no failure and cannot be sent again.
    assert_eq!(outbox::failed_count(&t.pool).await.unwrap(), 0);
    let listed = outbox::failures(&t.pool, 10).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].stopped && !listed[0].retryable);
    assert_eq!(listed[0].error.as_deref(), Some("too old"));
    for id in [&broken, &unknown] {
        let (status, attempts, _, error, _) = row(&t.pool, id).await;
        assert_eq!((status.as_str(), attempts), ("pending", 0));
        assert_eq!(error.as_deref(), Some(outbox::CHECK_FAILED));
    }
}
