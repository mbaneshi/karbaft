use async_trait::async_trait;
use chrono::{DateTime, Duration as Delta, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{
    AiCall, AiGate, AiProvider, AiRequest, AiResponse, AiSender, AiSettings, CapabilityError,
    FakeAi, Message, Redactor,
};
use karb_core::clock::Clock;
use karb_core::command::Command;
use karb_core::ctx::Ctx;
use karb_core::settings::commands::{UpdateSettings, UpdateSettingsInput};
use karb_engine::alert::{Alert, FakeAlertSink};
use karb_engine::gateway::{Gateway, GuardLimits, Guarded};
use karb_engine::{Budgets, Routing};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;

struct ManualClock(Mutex<DateTime<Utc>>);

impl ManualClock {
    fn advance(&self, d: Delta) {
        *self.0.lock().unwrap() += d;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// `FakeAi` always says "fake"; routing needs distinct ids. While `hold` is
/// set, a call announces itself on `started` and then waits for `release`.
struct Named {
    id: &'static str,
    inner: Arc<FakeAi>,
    hold: Arc<AtomicBool>,
    started: Arc<Notify>,
    release: Arc<Notify>,
}

#[async_trait]
impl AiProvider for Named {
    fn id(&self) -> &str {
        self.id
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        let r = self.inner.complete(req).await;
        if self.hold.load(Ordering::SeqCst) {
            self.started.notify_one();
            self.release.notified().await;
        }
        r
    }
}

fn unavailable() -> Result<AiResponse, CapabilityError> {
    Err(CapabilityError::Unavailable("5xx".into()))
}

fn ok(text: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: text.into(),
        tool_calls: vec![],
        usage: None,
    })
}

fn fake(script: Vec<Result<AiResponse, CapabilityError>>) -> Arc<FakeAi> {
    let f = FakeAi::default();
    f.script.lock().unwrap().extend(script);
    Arc::new(f)
}

fn named(id: &'static str, inner: &Arc<FakeAi>) -> Named {
    Named {
        id,
        inner: inner.clone(),
        hold: Arc::default(),
        started: Arc::default(),
        release: Arc::default(),
    }
}

struct T {
    guarded: Arc<Guarded>,
    clock: Arc<ManualClock>,
    sink: Arc<FakeAlertSink>,
}

fn guard(provider: Named) -> T {
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 8, 0, 0).unwrap(),
    )));
    let sink = Arc::new(FakeAlertSink::default());
    let guarded = Arc::new(Guarded::new(
        Arc::new(provider),
        clock.clone(),
        sink.clone(),
        Arc::new(|_| Duration::ZERO),
        GuardLimits::from(&Budgets::default()),
    ));
    T {
        guarded,
        clock,
        sink,
    }
}

fn ask() -> AiRequest {
    AiRequest {
        messages: vec![Message::user("hi")],
        tools: vec![],
        ..Default::default()
    }
}

fn seen(f: &FakeAi) -> usize {
    f.seen.lock().unwrap().len()
}

fn is_breaker_open(e: &CapabilityError) -> bool {
    matches!(e, CapabilityError::Unavailable(m) if m == "breaker open")
}

#[tokio::test]
async fn retries_unavailable_then_succeeds() {
    let f = fake(vec![unavailable(), Err(CapabilityError::Quota), ok("done")]);
    let t = guard(named("p1", &f));
    let r = t.guarded.complete(&ask()).await.unwrap();
    assert_eq!(r.content, "done");
    assert_eq!(seen(&f), 3);
    assert!(t.sink.sent().is_empty());
}

#[tokio::test]
async fn auth_error_not_retried() {
    let f = fake(vec![Err(CapabilityError::Auth), ok("late")]);
    let t = guard(named("p1", &f));
    let e = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth));
    assert_eq!(seen(&f), 1);
}

#[tokio::test]
async fn breaker_opens_after_three_failures_for_15_minutes() {
    // 3 failed attempts open it; the half-open probe fails and re-opens it.
    let f = fake(vec![
        unavailable(),
        unavailable(),
        unavailable(),
        unavailable(),
    ]);
    let t = guard(named("p1", &f));

    let e = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)) && !is_breaker_open(&e));
    assert_eq!(seen(&f), 3, "one call, three attempts");
    assert_eq!(
        t.sink.sent(),
        vec![Alert::BreakerOpen {
            provider: "p1".into()
        }]
    );

    // open: fails fast, provider untouched
    let e = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(is_breaker_open(&e));
    t.clock.advance(Delta::minutes(14));
    let e = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(is_breaker_open(&e));
    assert_eq!(seen(&f), 3);

    // after 15 minutes one probe, one attempt; it fails and re-opens
    t.clock.advance(Delta::minutes(1));
    let e = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(!is_breaker_open(&e));
    assert_eq!(seen(&f), 4, "a probe gets a single attempt");
    assert!(is_breaker_open(
        &t.guarded.complete(&ask()).await.unwrap_err()
    ));
    assert_eq!(t.sink.sent().len(), 1, "no new alert for a failed probe");

    // another 15 minutes: the probe succeeds and closes the breaker
    t.clock.advance(Delta::minutes(15));
    assert_eq!(t.guarded.complete(&ask()).await.unwrap().content, "باشه.");
    assert_eq!(t.guarded.complete(&ask()).await.unwrap().content, "باشه.");
}

#[tokio::test]
async fn half_open_allows_single_probe() {
    let f = fake(vec![unavailable(), unavailable(), unavailable()]);
    let provider = named("p1", &f);
    let (hold, started, release) = (
        provider.hold.clone(),
        provider.started.clone(),
        provider.release.clone(),
    );
    let t = guard(provider);
    t.guarded.complete(&ask()).await.unwrap_err();
    assert_eq!(seen(&f), 3);
    assert!(is_breaker_open(
        &t.guarded.complete(&ask()).await.unwrap_err()
    ));

    // two concurrent calls once the 15 minutes are over; the provider holds
    // the first one open until the second has been made
    t.clock.advance(Delta::minutes(15));
    hold.store(true, Ordering::SeqCst);
    let probe = {
        let g = t.guarded.clone();
        tokio::spawn(async move { g.complete(&ask()).await })
    };
    started.notified().await; // the probe is inside the provider
    let second = t.guarded.complete(&ask()).await.unwrap_err();
    assert!(is_breaker_open(&second));
    assert_eq!(seen(&f), 4, "exactly one request reached the provider");
    release.notify_one();
    assert_eq!(probe.await.unwrap().unwrap().content, "باشه.");
    // the successful probe closed the breaker
    hold.store(false, Ordering::SeqCst);
    assert!(t.guarded.complete(&ask()).await.is_ok());
}

#[tokio::test]
async fn class_routes_in_configured_order_and_fails_over() {
    let f1 = fake(vec![unavailable(), unavailable(), unavailable()]);
    let f2 = fake(vec![ok("from p2")]);
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 8, 0, 0).unwrap(),
    )));
    let sink = Arc::new(FakeAlertSink::default());
    let wrap = |p: Named| -> Arc<dyn AiProvider> {
        Arc::new(Guarded::new(
            Arc::new(p),
            clock.clone(),
            sink.clone(),
            Arc::new(|_| Duration::ZERO),
            GuardLimits::from(&Budgets::default()),
        ))
    };
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert("p1".into(), wrap(named("p1", &f1)));
    providers.insert("p2".into(), wrap(named("p2", &f2)));
    let routing = Routing {
        classes: BTreeMap::from([(
            "chat".to_owned(),
            BTreeMap::from([
                (
                    "n1".to_owned(),
                    vec!["p1".to_owned(), "gone".to_owned(), "p2".to_owned()],
                ),
                ("n2".to_owned(), vec!["p2".to_owned()]),
            ]),
        )]),
    };
    let gw = Gateway::new(routing, "n1", providers);
    // A routed chain is sent through only by the gate.
    let gate = gate_over(gw.sender_for("chat").unwrap(), None).await;
    let call = AiCall {
        request: ask(),
        turn_ref: "t1".into(),
        call_index: 0,
        conversation_id: "c1".into(),
        owner: "u1".into(),
    };
    let r = gate
        .call(
            &Ctx::system(Actor::system()),
            call,
            &mut Redactor::default(),
        )
        .await
        .unwrap();
    assert_eq!(r.content, "from p2");
    assert_eq!(r.usage, None);
    assert_eq!(seen(&f1), 3, "p1 got its three attempts first");
    assert_eq!(seen(&f2), 1);
}

/// A model on the site's own machines.
struct Local;

#[async_trait]
impl AiProvider for Local {
    fn id(&self) -> &str {
        "local"
    }
    fn is_local(&self) -> bool {
        true
    }
    async fn complete(&self, _: &AiRequest) -> Result<AiResponse, CapabilityError> {
        ok("from the local model")
    }
}

#[tokio::test]
async fn a_guarded_provider_stays_local_and_a_local_only_site_reaches_only_it() {
    let online = fake(vec![]);
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 8, 0, 0).unwrap(),
    )));
    let sink = Arc::new(FakeAlertSink::default());
    let wrap = |p: Arc<dyn AiProvider>| -> Arc<dyn AiProvider> {
        Arc::new(Guarded::new(
            p,
            clock.clone(),
            sink.clone(),
            Arc::new(|_| Duration::ZERO),
            GuardLimits::from(&Budgets::default()),
        ))
    };
    let (p1, p2) = (wrap(Arc::new(named("p1", &online))), wrap(Arc::new(Local)));
    assert!(!p1.is_local());
    assert!(p2.is_local());

    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert("p1".into(), p1);
    providers.insert("p2".into(), p2);
    let routing = Routing {
        classes: BTreeMap::from([(
            "chat".to_owned(),
            BTreeMap::from([("n1".to_owned(), vec!["p1".to_owned(), "p2".to_owned()])]),
        )]),
    };
    let gw = Gateway::new(routing, "n1", providers);
    let gate = gate_over(gw.sender_for("chat").unwrap(), Some("local_only")).await;
    let call = AiCall {
        request: ask(),
        turn_ref: "t1".into(),
        call_index: 0,
        conversation_id: "c1".into(),
        owner: "u1".into(),
    };
    let r = gate
        .call(
            &Ctx::system(Actor::system()),
            call,
            &mut Redactor::default(),
        )
        .await
        .unwrap();
    assert_eq!(r.content, "from the local model");
    assert_eq!(
        seen(&online),
        0,
        "the online provider ahead of it saw nothing"
    );
}

/// The AI gate over `sender`, on a fresh database: the wallet is in free
/// mode, and the site's `ai` setting is `mode` when given, else never saved
/// (online).
async fn gate_over(sender: AiSender, mode: Option<&str>) -> AiGate {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    let mut registry = karb_core::settings::Registry::new();
    registry.register::<AiSettings>();
    let settings = karb_core::settings::SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    if let Some(mode) = mode {
        UpdateSettings::new(settings.clone())
            .execute(
                &Ctx::system(Actor::system()),
                UpdateSettingsInput {
                    group: "ai".into(),
                    value: serde_json::json!({"mode": mode}),
                    version: 0,
                },
            )
            .await
            .unwrap();
    }
    AiGate::new(pool, Arc::new(settings), sender)
}

#[tokio::test]
async fn unknown_class_has_no_sender() {
    let f = fake(vec![]);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert("p1".into(), Arc::new(named("p1", &f)));
    let routing = Routing {
        classes: BTreeMap::from([
            (
                "chat".to_owned(),
                BTreeMap::from([("n1".to_owned(), vec!["p1".to_owned()])]),
            ),
            (
                "empty".to_owned(),
                BTreeMap::from([("n1".to_owned(), vec!["missing".to_owned()])]),
            ),
        ]),
    };
    let gw = Gateway::new(routing, "n1", providers);
    assert!(gw.sender_for("nope").is_none());
    assert!(gw.sender_for("empty").is_none(), "no provider remains");
    assert!(gw.sender_for("chat").is_some());
    let other_node = Gateway::new(
        Routing {
            classes: BTreeMap::from([(
                "chat".to_owned(),
                BTreeMap::from([("n1".to_owned(), vec!["p1".to_owned()])]),
            )]),
        },
        "n9",
        BTreeMap::new(),
    );
    assert!(other_node.sender_for("chat").is_none());
}
