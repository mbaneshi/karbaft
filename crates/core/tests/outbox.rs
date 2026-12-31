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
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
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
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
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
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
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
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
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

/// A messenger that takes the message, and holds the database's write lock
/// for a moment while it answers: the write that records "sent" meets a
/// locked database, as it does under a burst or while a backup runs.
struct TakesThenLocks {
    sent: Mutex<Vec<String>>,
    locker: SqlitePool,
}

#[async_trait::async_trait]
impl karb_core::capability::MessengerProvider for TakesThenLocks {
    fn id(&self) -> &str {
        "locking-fake"
    }
    async fn send(
        &self,
        _chat_id: &str,
        text: &str,
    ) -> Result<String, karb_core::capability::CapabilityError> {
        self.sent.lock().unwrap().push(text.to_owned());
        let mut conn = self.locker.acquire().await.unwrap();
        sqlx::query("BEGIN IMMEDIATE")
            .execute(&mut *conn)
            .await
            .unwrap();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            sqlx::query("COMMIT").execute(&mut *conn).await.unwrap();
        });
        Ok("m-1".to_owned())
    }
    async fn updates(
        &self,
        _offset: i64,
    ) -> Result<Vec<karb_core::capability::Update>, karb_core::capability::CapabilityError> {
        Ok(vec![])
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_message_the_provider_took_is_not_sent_again_when_recording_it_meets_a_lock() {
    let t = setup().await;
    let id = enqueue(&t, "777", "hi").await;
    // The run's pool gives up on a locked database at once (no busy wait), so
    // the single write that records "sent" fails the first time it is tried.
    let file = t._dir.path().join(db::DB_FILE);
    let impatient = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(&file)
                .busy_timeout(std::time::Duration::ZERO),
        )
        .await
        .unwrap();
    let messenger = Arc::new(TakesThenLocks {
        sent: Mutex::new(vec![]),
        locker: t.pool.clone(),
    });
    let caps = Capabilities::default().with_messenger(messenger.clone());

    let sent = outbox::run_due(&impatient, &caps, &*t.clock, 10)
        .await
        .expect("recording is tried again, not given up on after one failure");
    assert_eq!(sent, 1);
    assert_eq!(row(&t.pool, &id).await.0, "sent");

    // Once the lease has passed, a later run finds nothing to send again.
    t.clock.advance(Duration::minutes(10));
    let again = outbox::run_due(&t.pool, &caps, &*t.clock, 10)
        .await
        .unwrap();
    assert_eq!(again, 0);
    assert_eq!(messenger.sent.lock().unwrap().len(), 1, "one message out");
}

/// An SMS provider that takes the request and never answers in time.
struct NoAnswer(std::sync::atomic::AtomicUsize);

#[async_trait::async_trait]
impl karb_core::capability::SmsProvider for NoAnswer {
    fn id(&self) -> &'static str {
        "no-answer"
    }
    async fn send(
        &self,
        _: &str,
        _: &str,
    ) -> Result<String, karb_core::capability::CapabilityError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(karb_core::capability::CapabilityError::Unknown(
            "timed out".into(),
        ))
    }
}

/// No answer from the provider: the message may have arrived. The row is
/// final (failed, so it is not counted as sent and a person can retry it),
/// its delivery is unknown (not "did not arrive"), it is not sent again on
/// its own, and the run stops: the other due rows wait for the next run.
#[tokio::test]
async fn no_answer_from_the_provider_is_final_and_stops_the_run() {
    let t = setup().await;
    let hang = Arc::new(NoAnswer(Default::default()));
    let after = Arc::new(karb_core::capability::FakeSms::default());
    let caps = Capabilities::default()
        .with_sms(hang.clone())
        .with_sms(after.clone());
    let mut ids = vec![];
    for n in 0..3 {
        let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        ids.push(
            outbox::enqueue(&mut tx, &t.ctx, "sms", "09123456789", &format!("پیام {n}"))
                .await
                .unwrap(),
        );
        tx.commit().await.unwrap();
    }
    assert_eq!(
        outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
            .await
            .unwrap(),
        0
    );
    // One row tried, once; no other provider was asked.
    assert_eq!(hang.0.load(Ordering::SeqCst), 1);
    assert!(after.sent.lock().unwrap().is_empty());
    let statuses: Vec<String> = {
        let mut v = vec![];
        for id in &ids {
            v.push(row(&t.pool, id).await.0);
        }
        v
    };
    assert_eq!(statuses, ["failed", "pending", "pending"]);
    let (error, delivery): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT last_error, delivery FROM outbox WHERE id = ?")
            .bind(&ids[0])
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert!(
        error.as_deref().unwrap_or("").contains("may have arrived"),
        "{error:?}"
    );
    assert_eq!(delivery.as_deref(), Some("unknown"));
    // Read as "not known", never as "not sent".
    let mut conn = t.pool.acquire().await.unwrap();
    let stage = outbox::progress(&mut conn, &ids[..1]).await.unwrap()[&ids[0]].stage;
    assert_eq!(stage, outbox::Stage::Unknown);
    drop(conn);
    // Not sent again on its own, even much later.
    t.clock.advance(Duration::hours(2));
    outbox::run_due(&t.pool, &caps, t.clock.as_ref(), 20)
        .await
        .unwrap();
    assert_eq!(row(&t.pool, &ids[0]).await.0, "failed");
}

/// A messenger whose next answers are set by the test; it keeps what it was
/// asked to send.
#[derive(Default)]
struct Moody {
    mood: Mutex<&'static str>,
    asked: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl karb_core::capability::MessengerProvider for Moody {
    fn id(&self) -> &str {
        "moody"
    }
    async fn send(
        &self,
        _: &str,
        text: &str,
    ) -> Result<String, karb_core::capability::CapabilityError> {
        use karb_core::capability::CapabilityError as E;
        self.asked.lock().unwrap().push(text.to_owned());
        match *self.mood.lock().unwrap() {
            "" => Err(E::Unknown("timed out".into())),
            "down" => Err(E::Unavailable("no connection".into())),
            "refuses" => Err(E::InvalidRecipient),
            _ => Ok("1".into()),
        }
    }
    async fn updates(
        &self,
        _: i64,
    ) -> Result<Vec<karb_core::capability::Update>, karb_core::capability::CapabilityError> {
        Ok(vec![])
    }
}

/// A site whose `outbox.send` job runs every 5 seconds against `Moody`.
struct Paused {
    t: T,
    moody: Arc<Moody>,
    job: outbox::SendDue,
}

impl Paused {
    async fn with(messages: usize) -> Paused {
        let t = setup().await;
        let moody = Arc::new(Moody::default());
        let caps = Capabilities::default()
            .with_messenger(moody.clone())
            .with_sms(Arc::new(karb_core::capability::FakeSms::default()));
        for n in 0..messages {
            enqueue(&t, "777", &format!("پیام {n}")).await;
        }
        let job = outbox::SendDue::new(t.pool.clone(), caps, 20);
        Paused { t, moody, job }
    }

    fn mood(&self, mood: &'static str) {
        *self.moody.mood.lock().unwrap() = mood;
    }

    fn asked(&self) -> usize {
        self.moody.asked.lock().unwrap().len()
    }

    async fn run(&self) {
        use karb_core::command::Command;
        let input = serde_json::from_value(serde_json::json!({})).unwrap();
        self.job.execute(&self.t.ctx, input).await.unwrap();
    }

    /// Runs the job every 5 seconds until the provider is asked again; how
    /// many seconds that took.
    async fn until_asked(&self) -> i64 {
        let before = self.asked();
        for n in 1..=1000 {
            self.t.clock.advance(Duration::seconds(5));
            self.run().await;
            if self.asked() > before {
                return n * 5;
            }
        }
        panic!("never asked again");
    }
}

/// A provider that answers nothing costs one message a pause, not one a run,
/// and the pause grows; a message it takes ends that.
#[tokio::test]
async fn after_no_answer_the_channel_pauses_and_longer_when_it_repeats() {
    let p = Paused::with(9).await;
    p.run().await;
    assert_eq!(p.asked(), 1);
    let mut minutes = vec![];
    for _ in 0..7 {
        minutes.push(p.until_asked().await / 60);
    }
    assert_eq!(minutes, [1, 2, 4, 8, 16, 30, 30]);

    // It works again: the last one goes, and what comes after it at once.
    p.mood("works");
    assert_eq!(p.until_asked().await, 30 * 60);
    enqueue(&p.t, "777", "تازه").await;
    assert_eq!(p.until_asked().await, 5);

    // The next silence starts from one minute.
    p.mood("");
    enqueue(&p.t, "777", "الف").await;
    enqueue(&p.t, "777", "ب").await;
    assert_eq!(p.until_asked().await, 5);
    assert_eq!(p.until_asked().await, 60);
}

/// "Send again" in the middle of a pause: nothing goes out, and the pause is
/// neither shorter nor forgotten.
#[tokio::test]
async fn send_again_by_hand_waits_for_the_pause_too() {
    use karb_core::command::Command;
    let p = Paused::with(2).await;
    p.run().await;
    p.t.clock.advance(Duration::seconds(30));
    let id: String = sqlx::query_scalar("SELECT id FROM outbox WHERE status = 'failed'")
        .fetch_one(&p.t.pool)
        .await
        .unwrap();
    let again = serde_json::from_value(serde_json::json!({ "id": id })).unwrap();
    outbox::Retry::new(p.t.pool.clone())
        .execute(&p.t.ctx, again)
        .await
        .unwrap();
    p.run().await;
    assert_eq!(p.asked(), 1, "it went out in the pause");
    assert_eq!(p.until_asked().await, 30);
    // The second silence in a row, though the first row is queued again.
    assert_eq!(p.until_asked().await, 120);
}

/// A refusal is an answer: the provider is there, so the count starts anew. No
/// connection says nothing about that and leaves the count as it is.
#[tokio::test]
async fn any_clear_answer_ends_the_pause_and_no_connection_does_not() {
    for (mood, then) in [("refuses", 60), ("down", 120)] {
        let p = Paused::with(4).await;
        p.run().await;
        p.mood(mood);
        // Refused: all three in one run. Not connected: one, tried again later.
        assert_eq!(p.until_asked().await, 60, "{mood}");
        p.mood("");
        enqueue(&p.t, "777", "الف").await;
        enqueue(&p.t, "777", "ب").await;
        assert_eq!(p.until_asked().await, 5, "{mood}");
        assert_eq!(p.until_asked().await, then, "{mood}");
    }
}

/// Bale's silence does not hold a text message.
#[tokio::test]
async fn a_pause_holds_one_channel_only() {
    let p = Paused::with(2).await;
    p.run().await;
    let mut tx = p.t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let sms = outbox::enqueue(&mut tx, &p.t.ctx, "sms", "09123456789", "پیامک")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    p.t.clock.advance(Duration::seconds(5));
    p.run().await;
    assert_eq!(row(&p.t.pool, &sms).await.0, "sent");
    assert_eq!(p.asked(), 1);
}

/// The server's clock goes back an hour in a pause: the pause is not an hour
/// longer. One that has more than the longest pause left is no pause.
#[tokio::test]
async fn a_clock_that_goes_back_does_not_stretch_the_pause() {
    let p = Paused::with(1).await;
    p.run().await;
    p.t.clock.advance(Duration::hours(-1));
    enqueue(&p.t, "777", "تازه").await;
    p.mood("works");
    assert_eq!(p.until_asked().await, 5);
}
