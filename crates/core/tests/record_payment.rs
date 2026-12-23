//! Online payment for a module's own record, with a fake consumer (`sale`)
//! against the fake gateway.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{
    FakePayments, Inquiry, PaymentError, PaymentProvider, PaymentStart, Verified,
};
use karb_core::clock::FixedClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::{Db, Tx};
use karb_core::payment::{
    CloseAttempt, GatewayAnswer, HeldPayments, Paid, PaidFuture, Payable, Payments, RecordPayment,
    Settlement,
};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Sale {
    title: String,
    /// `new`, `paid`, `cancelled`; `busy` and `broken` make the hook fail
    /// after it wrote, in passing and for good.
    status: String,
    total_rial: i64,
}

impl Entity for Sale {
    const TYPE: &'static str = "sale";
    const LABEL: &'static str = "فروش";
    const LABEL_PLURAL: &'static str = "فروش‌ها";
    const TITLE_FIELD: &'static str = "title";
}

async fn sale_of(tx: &mut Tx, id: &str) -> Result<(Value, i64), CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM shopfake_sale WHERE id = ?")
            .bind(id)
            .fetch_optional(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
    let (data, version) = row.ok_or(CommandError::EntityNotFound)?;
    Ok((
        serde_json::from_str(&data).map_err(anyhow::Error::from)?,
        version,
    ))
}

fn refuse(code: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, code.to_owned()))
}

fn paid<'a>(tx: &'a mut Tx, ctx: &'a Ctx, p: Paid<'a>) -> PaidFuture<'a> {
    Box::pin(async move {
        let (mut data, version) = sale_of(tx, p.record_id).await?;
        let status = data["status"].as_str().unwrap_or_default().to_owned();
        match status.as_str() {
            "paid" => return Err(refuse("already_paid")),
            "cancelled" => return Err(refuse("cancelled")),
            _ => {}
        }
        if data["total_rial"].as_i64() != Some(p.amount_rial) {
            return Err(refuse("total_changed"));
        }
        data["status"] = json!("paid");
        tx.update(ctx, "sale", p.record_id, data, version).await?;
        match status.as_str() {
            "busy" => Err(CommandError::Other(
                sqlx::Error::Io(std::io::Error::other("busy")).into(),
            )),
            "broken" => Err(CommandError::Other(anyhow::anyhow!("broken"))),
            _ => Ok(()),
        }
    })
}

/// What a public page's "pay online" runs.
struct Pay {
    db: Db,
}

#[derive(Deserialize, JsonSchema)]
struct PayIn {
    id: String,
}

#[async_trait]
impl Command for Pay {
    const NAME: &'static str = "sale.pay";
    const DESCRIPTION: &'static str = "Pay a sale online.";
    const PERMISSION: &'static str = "sale:pay";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const VISITOR: bool = true;
    type Input = PayIn;
    type Output = String;

    async fn execute(&self, ctx: &Ctx, i: PayIn) -> Result<String, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let (data, _) = sale_of(&mut tx, &i.id).await?;
        let total = data["total_rial"].as_i64().unwrap_or(0);
        tx.commit_for_payment(ctx, "sale", &i.id, total).await
    }
}

struct Shop;

impl Module for Shop {
    fn manifest(&self) -> &'static str {
        "id = \"shopfake\"\nversion = \"0.1.0\"\nlabel = \"shop\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Sale>();
        m.payable(Payable {
            type_: "sale",
            paid,
            return_path: |id| format!("/sale/{id}"),
        });
        m.command_with(|db| Pay { db });
    }
}

/// Hands the module's handle out, for the reads an owner's command makes.
struct Probe(Arc<std::sync::OnceLock<Db>>);
struct ProbeCommand;

#[async_trait]
impl Command for ProbeCommand {
    const NAME: &'static str = "sale.probe";
    const DESCRIPTION: &'static str = "test";
    const PERMISSION: &'static str = "sale:pay";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, i: Value) -> Result<Value, CommandError> {
        Ok(i)
    }
}

impl Module for Probe {
    fn manifest(&self) -> &'static str {
        Shop.manifest()
    }
    fn register(&self, m: &mut ModuleBuilder) {
        Shop.register(m);
        let slot = self.0.clone();
        m.command_with(move |db| {
            let _ = slot.set(db);
            ProbeCommand
        });
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    gateway: Arc<FakePayments>,
    payments: Payments,
    commands: Commands,
    db: Db,
}

fn payments_on(pool: &sqlx::SqlitePool, gateway: Option<Arc<FakePayments>>) -> Payments {
    Payments::new(
        pool.clone(),
        gateway.map(|g| g as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    )
}

/// Boots the modules and the kernel's two payment commands on `pool`.
async fn boot(pool: &sqlx::SqlitePool, payments: &Payments) -> (Commands, Db) {
    let slot = Arc::new(std::sync::OnceLock::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let registry = ModuleRegistry::build(
        vec![Box::new(Probe(slot.clone()))],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(FixedClock(t0())),
        Arc::new(UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    registry.set_payments(payments);
    commands.register(HeldPayments::new(payments.clone()));
    commands.register(CloseAttempt::new(payments.clone()));
    (commands, slot.get().unwrap().clone())
}

async fn setup_with(gateway_on: bool) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let gateway = Arc::new(FakePayments::default());
    let payments = payments_on(&pool, gateway_on.then(|| gateway.clone()));
    let (commands, db) = boot(&pool, &payments).await;
    T {
        _dir: dir,
        pool,
        gateway,
        payments,
        commands,
        db,
    }
}

async fn setup() -> T {
    setup_with(true).await
}

fn t0() -> DateTime<Utc> {
    "2026-12-23T10:00:00Z".parse().unwrap()
}

fn ctx(actor: Actor, minutes: i64) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: Arc::new(FixedClock(t0() + Duration::minutes(minutes))),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

fn system(minutes: i64) -> Ctx {
    ctx(Actor::system(), minutes)
}

fn owner() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.commands
            .run(&ctx(owner(), 0), command, input)
            .await
            .unwrap()
    }

    async fn sale(&self, status: &str) -> String {
        let data = json!({"title": "سفارش", "status": status, "total_rial": 50_000});
        let out = self.run("sale.create", json!({ "data": data })).await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn set(&self, id: &str, field: &str, value: Value) {
        let row = self.db.get("sale", id).await.unwrap().unwrap();
        let mut data = row["data"].clone();
        data[field] = value;
        self.run(
            "sale.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await;
    }

    async fn status(&self, id: &str) -> String {
        let row = self.db.get("sale", id).await.unwrap().unwrap();
        row["data"]["status"].as_str().unwrap().to_owned()
    }

    async fn try_pay(&self, actor: Actor, minutes: i64, id: &str) -> Result<Value, CommandError> {
        self.commands
            .run(&ctx(actor, minutes), "sale.pay", json!({ "id": id }))
            .await
    }

    /// The buyer presses "pay online"; returns the gateway's track id.
    async fn pay(&self, minutes: i64, id: &str) -> String {
        let visitor = Actor::visitor(vec!["sale:pay".into()]);
        let url = self.try_pay(visitor, minutes, id).await.unwrap();
        let url: url::Url = url.as_str().unwrap().parse().unwrap();
        url.path().rsplit('/').next().unwrap().to_owned()
    }

    async fn settle(&self, minutes: i64, track: &str) -> Settlement {
        self.payments.settle(&system(minutes), track).await.unwrap()
    }

    async fn pass(&self, minutes: i64) -> karb_core::payment::Reconciled {
        let ctx = system(minutes);
        self.payments
            .reconcile(&ctx, Duration::minutes(15))
            .await
            .unwrap()
    }

    async fn attempts(&self, id: &str) -> Vec<RecordPayment> {
        self.db.payments_of("sale", id).await.unwrap()
    }

    /// `(state, note)` of the newest attempt.
    async fn last(&self, id: &str) -> (String, Option<String>) {
        let a = self.attempts(id).await.remove(0);
        (a.state, a.note)
    }

    async fn masks(&self) -> Vec<Option<String>> {
        sqlx::query_scalar("SELECT card_mask FROM payment_intent ORDER BY rowid")
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }

    async fn chain_holds(&self) {
        let report = karb_core::eventlog::verify(&self.pool).await.unwrap();
        assert!(report.first_bad_seq.is_none());
    }
}

fn held(reason: &str) -> (String, Option<String>) {
    ("verified".into(), Some(reason.into()))
}

#[tokio::test]
async fn a_payment_marks_the_record_once() {
    let t = setup().await;
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    // A second press gets the same attempt back.
    assert_eq!(t.pay(1, &id).await, track);
    assert_eq!(t.attempts(&id).await.len(), 1);
    let found = t.payments.lookup(&track).await.unwrap().unwrap();
    assert_eq!(found.return_to, Some(format!("/sale/{id}")));

    t.gateway.pay(&track);
    assert_eq!(t.settle(1, &track).await, Settlement::Credited);
    assert_eq!(t.status(&id).await, "paid");
    assert_eq!(t.last(&id).await, ("verified".into(), None));
    assert_eq!(t.settle(2, &track).await, Settlement::AlreadySettled);
    assert_eq!(t.pass(30).await, Default::default());
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 1);
    assert!(t.db.held_payments("sale").await.unwrap().is_empty());
    assert_eq!(t.masks().await, [Some("6037****1234".to_owned())]);
    t.chain_holds().await;
}

#[tokio::test]
async fn captured_money_the_record_does_not_take_is_listed() {
    let t = setup().await;
    // A different amount, another reference, a cancelled order, a changed
    // total and a hook that fails for good.
    let mut got = Vec::new();
    for _ in 0..5 {
        let id = t.sale("new").await;
        let track = t.pay(0, &id).await;
        got.push((id, track));
    }
    t.gateway.pay_amount(&got[0].1, 10_000);
    t.gateway.pay(&got[1].1);
    t.gateway.set_order(&got[1].1, "record:other");
    t.gateway.pay(&got[2].1);
    t.set(&got[2].0, "status", json!("cancelled")).await;
    t.gateway.pay(&got[3].1);
    t.set(&got[3].0, "total_rial", json!(60_000)).await;
    t.gateway.pay(&got[4].1);
    t.set(&got[4].0, "status", json!("broken")).await;

    for (_, track) in &got {
        assert_eq!(t.settle(1, track).await, Settlement::Held);
        assert_eq!(t.settle(2, track).await, Settlement::Held);
    }
    let reasons = [
        "amount_mismatch",
        "reference_mismatch",
        "cancelled",
        "total_changed",
        "internal",
    ];
    for ((id, _), reason) in got.iter().zip(reasons) {
        assert_eq!(t.last(id).await, held(reason));
        assert_ne!(t.status(id).await, "paid");
    }
    // What the hook wrote before failing is rolled back.
    assert_eq!(t.status(&got[4].0).await, "broken");
    assert_eq!(t.db.held_payments("sale").await.unwrap().len(), 5);
    assert_eq!(t.pass(30).await, Default::default());
    t.chain_holds().await;
}

#[tokio::test]
async fn module_off_and_record_gone_are_listed() {
    let t = setup().await;
    let (off, gone) = (t.sale("new").await, t.sale("new").await);
    let off_track = t.pay(0, &off).await;
    let gone_track = t.pay(0, &gone).await;
    t.gateway.pay(&off_track);
    t.gateway.pay(&gone_track);
    t.run("sale.delete", json!({"id": gone, "version": 1}))
        .await;
    assert_eq!(t.settle(1, &gone_track).await, Settlement::Held);
    assert_eq!(t.last(&gone).await, held("record_gone"));
    assert_eq!(t.masks().await, [None, None]);

    t.run(
        "modules.set_enabled",
        json!({"module": "shopfake", "enabled": false}),
    )
    .await;
    assert_eq!(t.pass(1).await.held, 1);
    assert_eq!(t.last(&off).await, held("module_off"));
    assert_eq!(t.status(&off).await, "new");
}

#[tokio::test]
async fn a_passing_failure_is_retried_and_holds_nothing_else_up() {
    let t = setup().await;
    let (stuck, good) = (t.sale("new").await, t.sale("new").await);
    let stuck_track = t.pay(0, &stuck).await;
    let good_track = t.pay(0, &good).await;
    t.gateway.pay(&stuck_track);
    t.gateway.pay(&good_track);
    t.set(&stuck, "status", json!("busy")).await;
    let r = t.pass(1).await;
    assert_eq!((r.credited, r.retry, r.held), (1, 1, 0));
    assert_eq!(t.status(&good).await, "paid");
    assert_eq!(t.status(&stuck).await, "busy");
    assert_eq!(t.last(&stuck).await, ("redirected".into(), None));
    // Still paid at the gateway, so never expired.
    let r = t.pass(40).await;
    assert_eq!((r.expired, r.retry), (0, 1));
    t.set(&stuck, "status", json!("new")).await;
    assert_eq!(t.pass(41).await.credited, 1);
    assert_eq!(t.status(&stuck).await, "paid");
}

#[tokio::test]
async fn unpaid_attempts_expire_and_stay_settleable_for_a_day() {
    let t = setup().await;
    let (by_callback, by_pass, never) = (
        t.sale("new").await,
        t.sale("new").await,
        t.sale("new").await,
    );
    let a = t.pay(0, &by_callback).await;
    let b = t.pay(0, &by_pass).await;
    let c = t.pay(0, &never).await;
    // The buyer comes back without paying: the attempt stays open.
    assert_eq!(t.settle(1, &a).await, Settlement::NotPaid);
    assert_eq!(t.pass(14).await, Default::default());
    assert_eq!(t.pass(16).await.expired, 3);

    t.gateway.pay(&a);
    assert_eq!(t.settle(60, &a).await, Settlement::Credited);
    t.gateway.pay(&b);
    assert_eq!(t.pass(60 * 23).await.credited, 1);
    assert_eq!(t.status(&by_callback).await, "paid");
    assert_eq!(t.status(&by_pass).await, "paid");
    t.gateway.pay(&c);
    assert_eq!(t.settle(60 * 25, &c).await, Settlement::AlreadySettled);
    assert_eq!(t.pass(60 * 25).await, Default::default());
    assert_eq!(t.status(&never).await, "new");
}

#[tokio::test]
async fn two_paid_attempts_for_one_record() {
    let t = setup().await;
    let id = t.sale("new").await;
    let first = t.pay(0, &id).await;
    t.pass(16).await;
    let second = t.pay(17, &id).await;
    assert_ne!(first, second);
    t.gateway.pay(&first);
    t.gateway.pay(&second);
    let r = t.pass(18).await;
    assert_eq!((r.credited, r.held), (1, 1));
    assert_eq!(t.status(&id).await, "paid");
    let listed = t.db.held_payments("sale").await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].note.as_deref(), Some("already_paid"));
}

#[tokio::test]
async fn cancelled_unreachable_and_refused_requests() {
    let t = setup().await;
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    t.gateway.down.store(true, Ordering::SeqCst);
    assert_eq!(t.settle(1, &track).await, Settlement::Pending);
    assert_eq!(t.pass(20).await.retry, 1);
    assert_eq!(t.last(&id).await.0, "redirected");
    t.gateway.down.store(false, Ordering::SeqCst);

    // Cancelled on the gateway page: closed, and a new attempt may be opened.
    t.gateway.cancel(&track);
    assert_eq!(t.settle(21, &track).await, Settlement::NotPaid);
    assert_eq!(t.last(&id).await.0, "failed");
    assert_ne!(t.pay(22, &id).await, track);

    let other = t.sale("new").await;
    t.gateway.down.store(true, Ordering::SeqCst);
    assert!(matches!(
        t.try_pay(owner(), 0, &other).await,
        Err(CommandError::PaymentUnavailable)
    ));
    assert_eq!(t.last(&other).await.0, "failed");
    t.gateway.down.store(false, Ordering::SeqCst);
    t.pay(1, &other).await;
}

#[tokio::test]
async fn money_sent_back_is_never_paid() {
    let t = setup().await;
    for status in [15, 16, 18] {
        let id = t.sale("new").await;
        let track = t.pay(0, &id).await;
        t.gateway.pay(&track);
        t.gateway.fail(&track, status);
        t.settle(1, &track).await;
        assert_eq!(t.status(&id).await, "new");
        assert_eq!(t.last(&id).await.1.as_deref(), Some("sent_back"));
    }
    // Sent back after it was recorded: the owner asks again.
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    t.gateway.pay(&track);
    t.settle(1, &track).await;
    let payment = t.attempts(&id).await.remove(0).id;
    let ask = |actor| {
        let ctx = ctx(actor, 2);
        let (db, payment) = (t.db.clone(), payment.clone());
        async move { db.ask_payment(&ctx, "sale", &payment).await }
    };
    assert_eq!(ask(owner()).await.unwrap(), GatewayAnswer::Paid);
    assert!(matches!(
        ask(Actor::agent_for(&owner())).await,
        Err(CommandError::Forbidden { .. })
    ));
    t.gateway.fail(&track, 18);
    assert_eq!(ask(owner()).await.unwrap(), GatewayAnswer::SentBack);
    assert_eq!(ask(owner()).await.unwrap(), GatewayAnswer::SentBack);
    assert_eq!(t.db.held_payments("sale").await.unwrap().len(), 4);
    let noted: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log
         WHERE event = 'payment_intent.sent_back' AND entity_id = ?",
    )
    .bind(&payment)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(noted, 1);
    t.chain_holds().await;
}

#[tokio::test]
async fn erasing_the_record_clears_the_payers_card_number() {
    let t = setup().await;
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    t.gateway.pay(&track);
    t.settle(1, &track).await;
    t.run("sale.delete", json!({"id": id, "version": 2})).await;
    assert_eq!(t.masks().await, [None]);
    let kept = t.attempts(&id).await.remove(0);
    assert_eq!(kept.amount_rial, 50_000);
    assert!(kept.verified_at.is_some() && kept.ref_number.is_some());
}

#[tokio::test]
async fn assistants_and_sites_without_a_gateway_open_nothing() {
    let t = setup().await;
    let id = t.sale("new").await;
    let agent = Actor::agent_for(&owner());
    assert!(matches!(
        t.try_pay(agent.clone(), 0, &id).await,
        Err(CommandError::Forbidden { .. })
    ));
    // The kernel refuses an agent whatever the module's command declares.
    let tx = t.db.write("sale.pay").await.unwrap();
    assert!(matches!(
        tx.commit_for_payment(&ctx(agent, 0), "sale", &id, 50_000)
            .await,
        Err(CommandError::Forbidden { .. })
    ));
    assert!(t.attempts(&id).await.is_empty());

    let t = setup_with(false).await;
    let id = t.sale("new").await;
    assert!(matches!(
        t.try_pay(owner(), 0, &id).await,
        Err(CommandError::CapabilityMissing(_))
    ));
}

/// A program from before the record columns reads such a row as a plan
/// purchase with no purchase behind it. Clearing the columns shows this
/// kernel's purchase path the same row that program sees.
#[tokio::test]
async fn an_older_program_leaves_a_record_row_open() {
    let t = setup().await;
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    t.gateway.pay(&track);
    sqlx::query("UPDATE payment_intent SET record_type = NULL, record_id = NULL")
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(t.settle(1, &track).await, Settlement::Pending);
    assert_eq!(t.pass(30).await.retry, 1);
    let state: String = sqlx::query_scalar("SELECT state FROM payment_intent")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(state, "redirected");
}

/// A second gateway, over a fake of its own.
struct Other(FakePayments);

#[async_trait]
impl PaymentProvider for Other {
    fn id(&self) -> &'static str {
        "other"
    }
    async fn request(
        &self,
        amount: i64,
        url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        self.0.request(amount, url, reference).await
    }
    async fn verify(&self, track: &str) -> Result<Verified, PaymentError> {
        self.0.verify(track).await
    }
    async fn inquire(&self, track: &str) -> Result<Inquiry, PaymentError> {
        self.0.inquire(track).await
    }
}

/// The same site, started again with another gateway or none.
async fn restart(t: &mut T, provider: Option<Arc<dyn PaymentProvider>>) {
    t.payments = Payments::new(
        t.pool.clone(),
        provider,
        "https://site.example/pay/callback".parse().unwrap(),
    );
    (t.commands, t.db) = boot(&t.pool, &t.payments).await;
}

#[tokio::test]
async fn an_attempt_of_a_gateway_no_longer_used_is_closed_by_a_person() {
    let mut t = setup().await;
    let id = t.sale("new").await;
    t.pay(0, &id).await;

    // With no gateway at all it is listed too.
    restart(&mut t, None).await;
    let listed = t.run("payment.held", json!({})).await;
    assert_eq!(listed[0]["note"], "gateway_changed");

    restart(&mut t, Some(Arc::new(Other(FakePayments::default())))).await;
    // Never asked of the new gateway, never expired, its page never given.
    assert_eq!(t.pass(60).await, Default::default());
    assert!(matches!(
        t.try_pay(owner(), 60, &id).await,
        Err(CommandError::PaymentUnavailable)
    ));
    let listed = t.run("payment.held", json!({})).await;
    assert_eq!(listed[0]["note"], "gateway_changed");
    assert!(listed[0]["advice"].as_str().unwrap().contains("پنل"));
    assert_eq!(listed[0]["state"], "redirected");
    let payment = listed[0]["id"].clone();
    let input = json!({"payment_id": payment, "reason": "پنل قبلی: پولی نیامده", "confirm": true});

    for actor in [
        Actor::agent_for(&owner()),
        Actor::visitor(vec!["*:*".into()]),
        Actor::job(&["payment:close"]),
    ] {
        let r = t
            .commands
            .run(&ctx(actor, 61), "payment.close_attempt", input.clone())
            .await;
        assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    }
    let mut unconfirmed = input.clone();
    unconfirmed["confirm"] = json!(false);
    let r = t
        .commands
        .run(&ctx(owner(), 61), "payment.close_attempt", unconfirmed)
        .await;
    assert!(matches!(r, Err(CommandError::Invalid(_))), "{r:?}");

    t.run("payment.close_attempt", input.clone()).await;
    assert_eq!(t.run("payment.held", json!({})).await, json!([]));
    let logged: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'payment_intent.closed_by_hand'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert!(logged.contains("پولی نیامده"), "{logged}");
    t.chain_holds().await;

    // A new attempt opens for the record; being of the site's own gateway,
    // it is not one to close by hand.
    t.pay(62, &id).await;
    let new = t.attempts(&id).await.remove(0);
    assert_eq!(new.state, "redirected");
    let r = t
        .commands
        .run(
            &ctx(owner(), 63),
            "payment.close_attempt",
            json!({"payment_id": new.id, "reason": "x", "confirm": true}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::Invalid(_))), "{r:?}");
}

#[tokio::test]
async fn a_payment_is_recorded_and_listed_while_its_module_is_off() {
    let t = setup().await;
    let id = t.sale("new").await;
    let track = t.pay(0, &id).await;
    t.gateway.pay(&track);
    t.run(
        "modules.set_enabled",
        json!({"module": "shopfake", "enabled": false}),
    )
    .await;
    // The callback asks and records all the same.
    assert_eq!(t.settle(1, &track).await, Settlement::Held);
    assert!(matches!(
        t.commands
            .run(&ctx(owner(), 2), "sale.pay", json!({ "id": id }))
            .await,
        Err(CommandError::ModuleDisabled)
    ));
    // The kernel's list shows it while the module's own commands do not run.
    let listed = t.run("payment.held", json!({})).await;
    assert_eq!(listed[0]["note"], "module_off");
    assert_eq!(listed[0]["record_id"], json!(id));
}
