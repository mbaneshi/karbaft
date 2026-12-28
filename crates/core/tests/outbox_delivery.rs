//! What became of a sent text: the outbox keeps who took it and under which id,
//! asks for two days, and never sends a second one by itself.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{
    Capabilities, CapabilityError, Delivery, FakeMessenger, FakeSms, Report, SmsProvider,
};
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::module_db::Read;
use karb_core::outbox::{self, Stage};
use karb_core::{db, retention};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const TO: &str = "09121234567";

struct ManualClock(Mutex<DateTime<Utc>>);

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// Takes every message and says of each what `says` holds.
#[derive(Default)]
struct Teller {
    n: Mutex<u32>,
    /// Between the `t` and the number of its ids: which of two it is.
    mark: &'static str,
    /// Takes no message; the next provider does.
    full: Mutex<bool>,
    /// A question about this one fails, and the rest of the call with it.
    stuck: Mutex<Option<String>>,
    says: Mutex<HashMap<String, (Delivery, &'static str)>>,
    /// Every call of `reports`: the ids it was asked about.
    asked: Mutex<Vec<Vec<String>>>,
    silent: Mutex<bool>,
}

#[async_trait]
impl SmsProvider for Teller {
    fn id(&self) -> &'static str {
        "teller"
    }
    async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
        if *self.full.lock().unwrap() {
            return Err(CapabilityError::Quota);
        }
        let mut n = self.n.lock().unwrap();
        *n += 1;
        Ok(format!("t{}{n}", self.mark))
    }
    fn report_batch(&self) -> usize {
        2
    }
    async fn reports(&self, ids: &[String]) -> Result<Vec<Report>, CapabilityError> {
        self.asked.lock().unwrap().push(ids.to_vec());
        if *self.silent.lock().unwrap() {
            return Err(CapabilityError::Unavailable("asleep".into()));
        }
        let says = self.says.lock().unwrap();
        let stuck = self.stuck.lock().unwrap().clone();
        let heard = (ids.iter())
            .position(|id| Some(id) == stuck.as_ref())
            .unwrap_or(ids.len());
        if heard == 0 {
            return Err(CapabilityError::Unavailable("timed out".into()));
        }
        Ok(ids[..heard]
            .iter()
            .filter_map(|id| {
                says.get(id).map(|(state, code)| Report {
                    id: id.clone(),
                    state: *state,
                    code: (*code).to_owned(),
                })
            })
            .collect())
    }
}

struct Down;

#[async_trait]
impl SmsProvider for Down {
    fn id(&self) -> &'static str {
        "down"
    }
    async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
        Err(CapabilityError::Unavailable("down".into()))
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    teller: Arc<Teller>,
    caps: Capabilities,
}

impl T {
    async fn new() -> T {
        let dir = tempfile::tempdir().unwrap();
        let teller = Arc::new(Teller::default());
        T {
            pool: db::open(dir.path()).await.unwrap(),
            _dir: dir,
            clock: Arc::new(ManualClock(Mutex::new(
                Utc.with_ymd_and_hms(2026, 12, 25, 10, 0, 0).unwrap(),
            ))),
            caps: Capabilities::default()
                .with_messenger(Arc::new(FakeMessenger::default()))
                .with_sms(teller.clone()),
            teller,
        }
    }

    fn ctx(&self) -> Ctx {
        Ctx {
            lang: None,
            actor: Actor::system(),
            clock: self.clock.clone(),
            ids: Arc::new(UuidV7),
            cause: None,
        }
    }

    fn pass(&self, d: Duration) {
        *self.clock.0.lock().unwrap() += d;
    }

    fn says(&self, id: &str, state: Delivery, code: &'static str) {
        (self.teller.says.lock().unwrap()).insert(id.to_owned(), (state, code));
    }

    async fn queue(&self, channel: &str, to: &str) -> String {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        let id = outbox::enqueue(&mut tx, &self.ctx(), channel, to, "یادآوری فردا")
            .await
            .unwrap();
        tx.commit().await.unwrap();
        id
    }

    async fn send(&self) -> usize {
        outbox::run_due(&self.pool, &self.caps, self.clock.as_ref(), 20)
            .await
            .unwrap()
    }

    async fn ask(&self) -> (usize, u64) {
        outbox::ask_due(&self.pool, &self.caps, self.clock.as_ref())
            .await
            .unwrap()
    }

    /// provider, provider_id, provider_code, delivery, delivery_asked_at
    async fn row(&self, id: &str) -> [Option<String>; 5] {
        type Text = Option<String>;
        let r: (Text, Text, Text, Text, Text) = sqlx::query_as(
            "SELECT provider, provider_id, provider_code, delivery, delivery_asked_at
                 FROM outbox WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        [r.0, r.1, r.2, r.3, r.4]
    }

    async fn delivery(&self, id: &str) -> Option<String> {
        self.row(id).await[3].clone()
    }

    async fn stage(&self, id: &str) -> outbox::Progress {
        let mut conn = self.pool.acquire().await.unwrap();
        outbox::progress(&mut conn, &[id.to_owned()])
            .await
            .unwrap()
            .remove(id)
            .unwrap()
    }

    fn times_asked(&self) -> usize {
        self.teller.asked.lock().unwrap().len()
    }
}

fn some(s: &str) -> Option<String> {
    Some(s.to_owned())
}

#[tokio::test]
async fn the_row_keeps_who_took_it_and_only_a_teller_is_tracked() {
    let mut t = T::new().await;
    let (sms, bale) = (t.queue("sms", TO).await, t.queue("bale", "777").await);
    assert_eq!(t.stage(&sms).await.stage, Stage::Queued);
    assert_eq!(t.send().await, 2);
    assert_eq!(
        t.row(&sms).await,
        [some("teller"), some("t1"), None, some("awaiting"), None]
    );
    assert_eq!(t.stage(&sms).await.stage, Stage::Sent);
    let [provider, id, _, delivery, _] = t.row(&bale).await;
    assert_eq!((provider, delivery), (some("bale"), None));
    assert!(id.is_some());
    assert_eq!(t.stage(&bale).await.stage, Stage::Sent);

    // The first provider is down: the row names the one that took it. One
    // that cannot tell leaves its messages untracked.
    t.caps = Capabilities::default()
        .with_sms(Arc::new(Down))
        .with_sms(Arc::new(FakeSms::default()));
    let other = t.queue("sms", TO).await;
    t.send().await;
    assert_eq!(
        t.row(&other).await,
        [some("fake"), some("fake-1"), None, None, None]
    );
    t.pass(Duration::hours(1));
    assert_eq!(t.ask().await, (0, 0));
}

#[tokio::test]
async fn an_answer_settles_the_message_and_it_is_not_asked_about_again() {
    let t = T::new().await;
    let id = t.queue("sms", TO).await;
    t.send().await;
    assert_eq!(t.ask().await, (0, 0), "not in the first minute");
    t.pass(Duration::minutes(1));
    t.says("t1", Delivery::Awaiting, "4");
    assert_eq!(t.ask().await, (1, 0));
    assert_eq!(
        t.row(&id).await,
        [
            some("teller"),
            some("t1"),
            some("4"),
            some("awaiting"),
            some(&to_db(t.clock.now()))
        ]
    );
    t.says("t1", Delivery::Delivered, "10");
    t.pass(Duration::minutes(4));
    assert_eq!(
        t.ask().await,
        (0, 0),
        "every five minutes in the first hour"
    );
    t.pass(Duration::minutes(1));
    assert_eq!(t.ask().await, (1, 1));
    assert_eq!(t.stage(&id).await.stage, Stage::Delivered);
    t.pass(Duration::hours(3));
    assert_eq!(t.ask().await, (0, 0));
    assert_eq!(t.times_asked(), 2);
}

#[tokio::test]
async fn a_silent_provider_is_asked_hourly_and_after_two_days_nobody_knows() {
    let mut t = T::new().await;
    let id = t.queue("sms", TO).await;
    t.send().await;
    *t.teller.silent.lock().unwrap() = true;
    t.pass(Duration::hours(2));
    assert_eq!(t.ask().await, (1, 0));
    assert_eq!(t.delivery(&id).await, some("awaiting"));
    // Its silence is not hammered at the next run; an hour later it is asked.
    t.pass(Duration::minutes(59));
    assert_eq!(t.ask().await, (0, 0));
    t.pass(Duration::minutes(1));
    assert_eq!(t.ask().await, (1, 0));

    // A restart, and by then a provider this site no longer has.
    t.caps = Capabilities::default();
    t.pass(Duration::hours(44));
    assert_eq!(t.ask().await, (0, 0));
    assert_eq!(t.delivery(&id).await, some("awaiting"));
    t.pass(Duration::hours(1));
    assert_eq!(t.ask().await, (0, 1));
    assert_eq!(t.stage(&id).await.stage, Stage::Unknown);
    assert_eq!(t.times_asked(), 2);
}

#[tokio::test]
async fn a_long_list_is_asked_in_turns() {
    let t = T::new().await;
    for _ in 0..5 {
        t.queue("sms", TO).await;
    }
    t.send().await;
    t.pass(Duration::minutes(2));
    for _ in 0..3 {
        t.ask().await;
    }
    assert_eq!(t.ask().await, (0, 0), "all five had their turn");
    let mut seen = t.teller.asked.lock().unwrap().concat();
    seen.sort();
    assert_eq!(seen, ["t1", "t2", "t3", "t4", "t5"]);
}

#[tokio::test]
async fn one_message_nobody_can_answer_for_does_not_keep_the_others_waiting() {
    let t = T::new().await;
    let (bad, good) = (t.queue("sms", TO).await, t.queue("sms", TO).await);
    t.send().await;
    *t.teller.stuck.lock().unwrap() = t.row(&bad).await[1].clone();
    let id = t.row(&good).await[1].clone().unwrap();
    t.says(&id, Delivery::Delivered, "10");
    // Both are always asked in one call, and the order within it changes.
    for _ in 0..40 {
        t.pass(Duration::hours(1));
        t.ask().await;
    }
    assert_eq!(t.delivery(&good).await, some("delivered"));
    assert_eq!(t.delivery(&bad).await, some("awaiting"));
}

#[tokio::test]
async fn two_providers_of_one_kind_are_both_asked() {
    let mut t = T::new().await;
    let second = Arc::new(Teller {
        mark: "b",
        ..Teller::default()
    });
    t.caps = Capabilities::default()
        .with_sms(t.teller.clone())
        .with_sms(second.clone());
    let other = |state, code| {
        (second.says.lock().unwrap()).insert("tb1".to_owned(), (state, code));
    };
    *t.teller.full.lock().unwrap() = true;
    let id = t.queue("sms", TO).await;
    t.send().await;
    assert_eq!(t.row(&id).await[1], some("tb1"), "the second took it");

    // The first does not know it, the second cannot be reached: still open.
    t.says("tb1", Delivery::Unknown, "404");
    *second.silent.lock().unwrap() = true;
    t.pass(Duration::hours(1));
    assert_eq!(t.ask().await, (1, 0));
    assert_eq!(t.delivery(&id).await, some("awaiting"));

    // The second knows it: what the first does not know says nothing.
    *second.silent.lock().unwrap() = false;
    other(Delivery::Awaiting, "Sent");
    t.pass(Duration::hours(1));
    assert_eq!(t.ask().await, (1, 0));
    assert_eq!(t.row(&id).await[2], some("Sent"));
    other(Delivery::Delivered, "Delivered");
    t.pass(Duration::hours(1));
    assert_eq!(t.ask().await, (1, 1));
    assert_eq!(t.stage(&id).await.stage, Stage::Delivered);

    // One the first took is settled there; the second is not asked about it.
    *t.teller.full.lock().unwrap() = false;
    let mine = t.queue("sms", TO).await;
    t.send().await;
    t.says("t1", Delivery::Undelivered, "11");
    let before = second.asked.lock().unwrap().len();
    t.pass(Duration::minutes(5));
    assert_eq!(t.ask().await, (1, 1));
    assert_eq!(t.delivery(&mine).await, some("undelivered"));
    assert_eq!(second.asked.lock().unwrap().len(), before);

    // Nobody knows it when both say so.
    let lost = t.queue("sms", TO).await;
    t.send().await;
    t.says("t2", Delivery::Unknown, "404");
    (second.says.lock().unwrap()).insert("t2".to_owned(), (Delivery::Unknown, "404"));
    t.pass(Duration::minutes(5));
    assert_eq!(t.ask().await, (1, 1));
    assert_eq!(t.stage(&lost).await.stage, Stage::Unknown);
}

#[tokio::test]
async fn a_message_that_did_not_arrive_is_shown_and_never_sent_again() {
    let t = T::new().await;
    let id = t.queue("sms", TO).await;
    t.send().await;
    t.pass(Duration::minutes(5));
    t.says("t1", Delivery::Undelivered, "11");
    assert_eq!(t.ask().await, (1, 1));
    let stands = t.stage(&id).await;
    assert_eq!(
        (stands.stage, stands.why),
        (Stage::Undelivered, some("teller:11"))
    );

    t.pass(Duration::days(1));
    assert_eq!(t.send().await, 0);
    assert_eq!(*t.teller.n.lock().unwrap(), 1, "one text");
    let refused = outbox::Retry::new(t.pool.clone())
        .execute(&t.ctx(), outbox::RetryInput { id: id.clone() })
        .await;
    match refused {
        Err(CommandError::Invalid(e)) => {
            assert!(format!("{e:?}").contains("outbox.not_failed"), "{e:?}")
        }
        other => panic!("{other:?}"),
    }

    // Listed for the owner for a week, as what it is, and no failure.
    let now = t.clock.now();
    let list = outbox::failures(&t.pool, now, 10).await.unwrap();
    assert_eq!(list.len(), 1);
    assert!(list[0].undelivered && !list[0].retryable);
    assert_eq!(list[0].why, some("teller:11"));
    assert_eq!(list[0].recipient, "…567");
    assert_eq!(outbox::failed_count(&t.pool).await.unwrap(), 0);
    assert_eq!(outbox::undelivered_count(&t.pool, now).await.unwrap(), 1);
    let later = now + Duration::days(7);
    assert!(
        outbox::failures(&t.pool, later, 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(outbox::undelivered_count(&t.pool, later).await.unwrap(), 0);

    // The sweep takes the text and leaves what became of it.
    retention::sweep(&t.pool, &[], t.clock.clone())
        .await
        .unwrap();
    assert_eq!(t.delivery(&id).await, some("undelivered"));
}

#[tokio::test]
async fn an_answer_never_goes_back_and_touches_only_its_own_row() {
    let t = T::new().await;
    let (id, other) = (t.queue("sms", TO).await, t.queue("sms", TO).await);
    t.send().await;
    let say = async |provider: &str, of: &str, state: Delivery| {
        let mut conn = t.pool.acquire().await.unwrap();
        let report = Report {
            id: of.to_owned(),
            state,
            code: "x".to_owned(),
        };
        outbox::record_reports(&mut conn, provider, &[report])
            .await
            .unwrap()
    };
    let mine = t.row(&id).await[1].clone().unwrap();
    assert_eq!(say("elsewhere", &mine, Delivery::Delivered).await, 0);
    assert_eq!(say("teller", "t99", Delivery::Delivered).await, 0);
    assert_eq!(t.delivery(&id).await, some("awaiting"));
    assert_eq!(say("teller", &mine, Delivery::Unknown).await, 1);
    assert_eq!(say("teller", &mine, Delivery::Awaiting).await, 0);
    assert_eq!(t.delivery(&id).await, some("unknown"));
    assert_eq!(say("teller", &mine, Delivery::Undelivered).await, 1);
    // A phone that was off can be switched on.
    assert_eq!(say("teller", &mine, Delivery::Delivered).await, 1);
    for state in [Delivery::Undelivered, Delivery::Unknown, Delivery::Awaiting] {
        assert_eq!(say("teller", &mine, state).await, 0);
        assert_eq!(t.delivery(&id).await, some("delivered"));
    }
    assert_eq!(t.delivery(&other).await, some("awaiting"));
}

/// A row from before the columns, and a restored backup's, hold no provider:
/// nobody is asked and nothing is claimed.
#[tokio::test]
async fn a_message_sent_before_this_is_left_alone() {
    let t = T::new().await;
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at,
                             created_at, sent_at)
         VALUES ('old', 'sms', ?1, '', 'sent', 1, ?2, ?2, ?2)",
    )
    .bind(TO)
    .bind(to_db(t.clock.now() - Duration::days(3)))
    .execute(&t.pool)
    .await
    .unwrap();
    assert_eq!(t.ask().await, (0, 0));
    assert_eq!(t.row("old").await, [None, None, None, None, None]);
    assert_eq!(t.stage("old").await.stage, Stage::Sent);
}

/// A provider that answers with what it was given.
struct Echo;

#[async_trait]
impl SmsProvider for Echo {
    fn id(&self) -> &'static str {
        "echo"
    }
    async fn send(&self, to: &str, body: &str) -> Result<String, CapabilityError> {
        Err(CapabilityError::Other(anyhow::anyhow!(
            "refused {to}: {body}"
        )))
    }
}

#[tokio::test]
async fn what_did_not_go_out_is_the_owners_and_holds_no_number_and_no_text() {
    let mut t = T::new().await;
    t.caps = Capabilities::default().with_sms(Arc::new(Echo));
    t.queue("sms", TO).await;
    t.send().await;

    let mut read = Read::begin(&t.pool).await.unwrap();
    let refused = outbox::not_gone_out(&t.ctx(), &mut read, 50).await;
    assert!(matches!(refused, Err(CommandError::Forbidden { .. })));
    let mut ctx = t.ctx();
    ctx.actor = Actor::job(&["outbox:retry"]);
    let all = outbox::not_gone_out(&ctx, &mut read, 50).await.unwrap();
    assert_eq!(all.total, 1);
    let kept: (String,) = sqlx::query_as("SELECT last_error FROM outbox")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    for error in [kept.0, all.items[0].error.clone().unwrap()] {
        assert!(!error.contains("یادآوری فردا"), "{error}");
        assert!(error.contains("[TEXT]"), "{error}");
    }
    assert!(!all.items[0].error.as_ref().unwrap().contains(TO));
}

#[tokio::test]
async fn the_list_of_failures_holds_no_more_than_200() {
    let t = T::new().await;
    for i in 0..201 {
        sqlx::query(
            "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at)
             VALUES (?, 'sms', '', '', 'failed', 1, ?1, '2026-12-25T10:00:00.000Z')",
        )
        .bind(format!("f{i}"))
        .execute(&t.pool)
        .await
        .unwrap();
    }
    let mut ctx = t.ctx();
    ctx.actor = Actor::job(&["outbox:retry"]);
    let mut read = Read::begin(&t.pool).await.unwrap();
    let all = outbox::not_gone_out(&ctx, &mut read, 1000).await.unwrap();
    assert_eq!((all.items.len(), all.total), (200, 201));
}
