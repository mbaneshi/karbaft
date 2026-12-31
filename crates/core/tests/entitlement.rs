//! The entitlement gate: lock, purchase, grant, expiry. Every amount here is
//! made up for the test.

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::Actor;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entitlement::{self, Gate};
use karb_core::ids::UuidV7;
use karb_core::jobs::Jobs;
use karb_core::module::{
    Capabilities, Entitled, Entitlements, Module, ModuleBuilder, ModuleRegistry, module_features,
};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::wallet::{self, PriceList, UnitPrice, WalletCtx};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

/// Made-up amounts, in rial.
const FAKE_PRICE: i64 = 700;
const FAKE_TOPUP: i64 = 10_000;
const FEATURE: &str = "module:notes";

struct TestClock(Mutex<DateTime<Utc>>);

impl Clock for TestClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

impl TestClock {
    fn set(&self, t: DateTime<Utc>) {
        *self.0.lock().unwrap() = t;
    }
}

struct Notes;

impl Module for Notes {
    fn manifest(&self) -> &'static str {
        "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"یادداشت\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, _m: &mut ModuleBuilder) {}
}

fn prices(unit: &str) -> PriceList {
    PriceList {
        units: vec![UnitPrice {
            capability: "feature:module:notes".into(),
            unit: unit.into(),
            rial_per_unit: FAKE_PRICE,
        }],
        ..PriceList::default()
    }
}

/// One server process over a data directory.
struct Site {
    pool: SqlitePool,
    commands: Arc<Commands>,
    registry: ModuleRegistry,
    gate: Arc<Gate>,
    clock: Arc<TestClock>,
    owner: Actor,
}

impl Site {
    async fn boot(dir: &std::path::Path, clock: Arc<TestClock>, sold: bool) -> Site {
        let pool = db::open(dir).await.unwrap();
        let list = sold.then(|| prices("30d"));
        let known = module_features(&[Box::new(Notes) as Box<dyn Module>]).unwrap();
        let gate = Arc::new(Gate::new(pool.clone(), clock.clone(), list, known));
        gate.close_ended(Arc::new(UuidV7)).await.unwrap();
        let mut commands = Commands::new(Arc::new(RolePolicy));
        let registry = ModuleRegistry::build_gated(
            vec![],
            vec![Box::new(Notes)],
            pool.clone(),
            &mut Registry::new(),
            &mut commands,
            &Capabilities::default(),
            clock.clone(),
            Arc::new(UuidV7),
            karb_core::events::Bus::new(),
            gate.clone(),
        )
        .await
        .unwrap();
        Gate::register_commands(&gate, &registry, &mut commands);
        // Permissions only: the password is never used.
        let owner = Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: karb_core::auth::ActorKind::Human,
        };
        Site {
            pool,
            commands: Arc::new(commands),
            registry,
            gate,
            clock,
            owner,
        }
    }

    async fn run(&self, actor: &Actor, name: &str, input: Value) -> Result<Value, CommandError> {
        let ctx = Ctx {
            clock: self.clock.clone(),
            ..Ctx::system(actor.clone())
        };
        self.commands.run(&ctx, name, input).await
    }

    async fn buy(&self) -> Result<Value, CommandError> {
        self.buy_shown("30d", FAKE_PRICE).await
    }

    /// Buys what the buyer was shown.
    async fn buy_shown(&self, unit: &str, amount: i64) -> Result<Value, CommandError> {
        self.run(&self.owner, "entitlement.purchase", purchase(unit, amount))
            .await
    }

    async fn expire(&self) -> Value {
        let job = Actor::job(&[entitlement::SYSTEM_PERMISSION]);
        self.run(&job, "entitlement.expire", json!({}))
            .await
            .unwrap()
    }

    /// Runs the jobs that are due, as the server's worker does.
    async fn run_due(&self) -> usize {
        let ids = Arc::new(UuidV7);
        let commands = self.commands.clone();
        let jobs = Jobs::new(self.pool.clone(), self.clock.clone(), ids, commands, vec![]);
        jobs.unwrap().run_due().await.unwrap()
    }

    async fn topup(&self) {
        let ctx = Ctx {
            clock: self.clock.clone(),
            ..Ctx::system(Actor::system())
        };
        wallet::topup(&WalletCtx::new(&self.pool, &ctx), FAKE_TOPUP, "test-topup")
            .await
            .unwrap();
    }

    async fn balance(&self) -> i64 {
        wallet::status(&self.pool).await.unwrap().balance_rial
    }

    async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }

    async fn rows(&self) -> i64 {
        self.count("SELECT COUNT(*) FROM site_entitlement").await
    }

    fn entry(&self) -> Value {
        self.registry.list()[0].clone()
    }
}

fn purchase(unit: &str, amount: i64) -> Value {
    json!({"feature": FEATURE, "unit": unit, "amount_rial": amount})
}

fn start() -> Arc<TestClock> {
    let at = "2026-12-22T08:00:00Z".parse().unwrap();
    Arc::new(TestClock(Mutex::new(at)))
}

fn code_of(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => format!("{f:?}"),
        other => other.code().to_owned(),
    }
}

#[tokio::test]
async fn a_module_that_is_not_sold_is_free() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), false).await;
    assert!(site.registry.is_enabled("notes"));
    assert!(site.entry().get("locked").is_none());
    assert_eq!(site.rows().await, 0);
}

#[tokio::test]
async fn a_new_site_is_locked_until_it_pays_and_the_switch_cannot_go_around() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    let e = site.entry();
    assert_eq!(e["enabled"], false);
    assert_eq!(e["reason"], "entitlement.missing:module:notes");
    assert_eq!(
        e["locked"],
        json!({"feature": FEATURE, "unit": "feature:module:notes", "trial_available": false})
    );
    let input = json!({"module": "notes", "enabled": true});
    let refused = site.run(&site.owner, "modules.set_enabled", input).await;
    assert_eq!(code_of(refused.unwrap_err()), "entitlement.missing");

    // No wallet at all is not free mode: nothing is unlocked.
    let poor = code_of(site.buy().await.unwrap_err());
    assert!(poor.contains("insufficient_funds"), "{poor}");
    assert_eq!(site.rows().await, 0);

    site.topup().await;
    let out = site.buy().await.unwrap();
    assert_eq!(out["enabled"], true);
    assert!(site.registry.is_enabled("notes"));
    assert!(site.entry().get("locked").is_none());
    assert_eq!(site.balance().await, FAKE_TOPUP - FAKE_PRICE);
    let captures = "SELECT COUNT(*) FROM ledger_entry WHERE kind = 'capture'";
    assert_eq!(site.count(captures).await, 1);
    assert_eq!(site.rows().await, 1);

    // A second click charges nothing.
    let again = code_of(site.buy().await.unwrap_err());
    assert!(again.contains("already_held"), "{again}");
    assert_eq!(site.balance().await, FAKE_TOPUP - FAKE_PRICE);
}

/// The way back: take the feature off the price list and start the site.
#[tokio::test]
async fn a_feature_taken_off_sale_is_on_again_at_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    assert!(!site.registry.is_enabled("notes"));
    site.pool.close().await;
    let site = Site::boot(dir.path(), start(), false).await;
    assert!(site.registry.is_enabled("notes"));
    assert!(site.entry().get("locked").is_none());
}

#[tokio::test]
async fn an_agent_may_not_buy_and_only_the_operator_grants() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    let agent = Actor::agent_for(&site.owner);
    let input = purchase("30d", FAKE_PRICE);
    let r = site.run(&agent, "entitlement.purchase", input).await;
    assert_eq!(code_of(r.unwrap_err()), "auth.forbidden");
    let input = json!({"feature": FEATURE});
    for actor in [&site.owner, &agent] {
        let r = site.run(actor, "entitlement.grant", input.clone()).await;
        assert_eq!(code_of(r.unwrap_err()), "auth.forbidden");
    }
    assert_eq!(site.rows().await, 0);

    let operator = Actor::job(&[entitlement::GRANT_PERMISSION]);
    let input = json!({"feature": FEATURE, "note": "a test note"});
    site.run(&operator, "entitlement.grant", input)
        .await
        .unwrap();
    assert!(site.registry.is_enabled("notes"));
    assert_eq!(site.balance().await, FAKE_TOPUP, "a grant charges nothing");
    let noted = "SELECT COUNT(*) FROM event_log WHERE after LIKE '%a test note%'";
    assert_eq!(site.count(noted).await, 0, "the note stays out of the log");
}

#[tokio::test]
async fn the_owner_is_told_then_the_module_goes_off_with_its_data_and_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('notify', '{"bale_chat_id":"1"}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(&site.pool)
    .await
    .unwrap();
    sqlx::query("CREATE TABLE notes_kept (body TEXT)")
        .execute(&site.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO notes_kept VALUES ('x')")
        .execute(&site.pool)
        .await
        .unwrap();
    site.topup().await;
    site.buy().await.unwrap();
    let bought = site.clock.now();

    assert_eq!(site.expire().await["alerted"], 0);
    site.clock.set(bought + Duration::days(28));
    assert_eq!(site.expire().await["alerted"], 1);
    assert_eq!(site.expire().await["alerted"], 0, "told once");
    assert_eq!(site.count("SELECT COUNT(*) FROM outbox").await, 1);
    assert!(site.registry.is_enabled("notes"));

    site.clock.set(bought + Duration::days(31));
    site.expire().await;
    let e = site.entry();
    assert_eq!(e["enabled"], false);
    assert_eq!(e["reason"], "entitlement.expired:module:notes");
    assert!(e["locked"].is_object());
    assert_eq!(site.count("SELECT COUNT(*) FROM notes_kept").await, 1);
    assert_eq!(site.rows().await, 1, "the row is closed, not deleted");

    site.buy().await.unwrap();
    assert!(site.registry.is_enabled("notes"));
}

/// The list says a period ended, and when, as soon as the clock passes it:
/// no daily job has run. A row the operator took back is not an ended one.
#[tokio::test]
async fn an_ended_period_is_dated_by_the_clock_and_a_taken_back_one_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    let bought = site.clock.now();
    site.buy().await.unwrap();
    let end = bought + Duration::days(30);
    assert!(site.entry().get("locked").is_none());

    site.clock.set(end + Duration::hours(1));
    assert_eq!(
        site.entry()["locked"],
        json!({"feature": FEATURE, "unit": "feature:module:notes", "trial_available": false,
            "ended_at": to_db(end), "readable": true})
    );

    sqlx::query("UPDATE site_entitlement SET revoked_at = ?")
        .bind(to_db(end + Duration::hours(1)))
        .execute(&site.pool)
        .await
        .unwrap();
    Entitlements::refresh(&*site.gate).await.unwrap();
    let locked = site.entry()["locked"].clone();
    assert!(locked.get("ended_at").is_none(), "{locked}");
}

#[tokio::test]
async fn a_renewal_inside_the_window_adds_one_period() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    let bought = site.clock.now();
    site.buy().await.unwrap();
    site.clock.set(bought + Duration::days(29));
    let out = site.buy().await.unwrap();
    assert_eq!(out["expires_at"], to_db(bought + Duration::days(60)));
}

/// The charge, the row and the switch are one transaction: a stop between
/// them leaves nothing, and a stop after it leaves exactly one of each.
#[tokio::test]
async fn a_purchase_interrupted_anywhere_ends_in_one_grant_per_charge() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.topup().await;
    // The stop: the wallet is already debited when the row is written.
    sqlx::query(
        "CREATE TRIGGER stop_here BEFORE INSERT ON site_entitlement
         BEGIN SELECT RAISE(ABORT, 'stopped'); END",
    )
    .execute(&site.pool)
    .await
    .unwrap();
    assert!(site.buy().await.is_err());
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock.clone(), true).await;
    assert_eq!(site.rows().await, 0);
    assert_eq!(site.balance().await, FAKE_TOPUP, "nothing was charged");
    sqlx::query("DROP TRIGGER stop_here")
        .execute(&site.pool)
        .await
        .unwrap();
    site.buy().await.unwrap();
    // Stopped right after the commit, before anything else.
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock, true).await;
    assert!(site.registry.is_enabled("notes"));
    assert!(site.buy().await.is_err());
    assert_eq!(site.rows().await, 1);
    assert_eq!(site.balance().await, FAKE_TOPUP - FAKE_PRICE);
}

#[tokio::test]
async fn a_clock_that_jumps_back_does_not_end_access() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.topup().await;
    let bought = clock.now();
    site.buy().await.unwrap();
    // Back to before the purchase was made.
    clock.set(bought - Duration::days(40));
    site.expire().await;
    assert!(site.registry.is_enabled("notes"));
    assert!(site.entry().get("locked").is_none());
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock.clone(), true).await;
    assert!(site.registry.is_enabled("notes"));
    let end = "SELECT COUNT(*) FROM site_entitlement WHERE expires_at = \
               '2027-01-21T08:00:00.000Z' AND ended_at IS NULL";
    assert_eq!(site.count(end).await, 1, "the end did not move");
}

/// The start of a period is a time the site has seen: a restart knows it,
/// whatever the clock says.
#[tokio::test]
async fn a_restart_knows_the_start_of_the_last_period() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.topup().await;
    site.pool.close().await;
    clock.set(clock.now() - Duration::days(25));
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    // The gate goes by the time that passes, not by the clock alone, and some
    // passes while the purchase is looked at.
    site.gate.refuse_sale_when(Box::new(|_| {
        Box::pin(async {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            Ok(None)
        })
    }));
    site.buy().await.unwrap();
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock, true).await;
    assert!(site.entry().get("locked").is_none());
    assert!(site.registry.is_enabled("notes"));
}

/// A renewal starts where the period before it ends, which is still to come:
/// no time the site has seen.
#[tokio::test]
async fn a_renewal_ahead_does_not_end_the_period_before_it() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.topup().await;
    let bought = clock.now();
    site.buy().await.unwrap();
    clock.set(bought + Duration::days(29));
    site.buy().await.unwrap();
    let ended = "SELECT COUNT(*) FROM site_entitlement WHERE ended_at IS NOT NULL";
    site.expire().await;
    assert_eq!(site.count(ended).await, 0);
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.expire().await;
    assert_eq!(site.count(ended).await, 0);
    assert!(site.registry.is_enabled("notes"));
    // Its own time comes, and then it is a time seen.
    clock.set(bought + Duration::days(31));
    site.expire().await;
    assert_eq!(site.count(ended).await, 1);
    assert!(site.registry.is_enabled("notes"));
}

#[tokio::test]
async fn a_clock_that_jumps_back_does_not_extend_a_grant() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    site.topup().await;
    let bought = clock.now();
    site.buy().await.unwrap();
    clock.set(bought + Duration::days(31));
    site.expire().await;
    clock.set(bought + Duration::days(1));
    site.expire().await;
    assert!(!site.registry.is_enabled("notes"));
    let input = json!({"module": "notes", "enabled": true});
    let r = site.run(&site.owner, "modules.set_enabled", input).await;
    assert_eq!(code_of(r.unwrap_err()), "entitlement.missing");
    site.pool.close().await;

    let site = Site::boot(dir.path(), clock.clone(), true).await;
    assert!(!site.registry.is_enabled("notes"));

    // A start after the end closes the row too, without the daily job.
    clock.set(bought);
    let other = tempfile::tempdir().unwrap();
    let site = Site::boot(other.path(), clock.clone(), true).await;
    site.topup().await;
    site.buy().await.unwrap();
    clock.set(bought + Duration::days(31));
    site.gate.close_ended(Arc::new(UuidV7)).await.unwrap();
    clock.set(bought + Duration::days(1));
    site.pool.close().await;
    let site = Site::boot(other.path(), clock, true).await;
    assert!(!site.registry.is_enabled("notes"));
}

/// Every period, sold, given or older than this rule, has a job at its end,
/// and an end that has come is known to the next start.
#[tokio::test]
async fn a_period_is_closed_when_it_ends() {
    let pending = "SELECT COUNT(*) FROM job_once WHERE status = 'pending'";
    for how in ["sold", "given", "older"] {
        let dir = tempfile::tempdir().unwrap();
        let clock = start();
        let mut site = Site::boot(dir.path(), clock.clone(), true).await;
        site.topup().await;
        let begun = clock.now();
        if how == "given" {
            let input = json!({"feature": FEATURE, "until": to_db(begun + Duration::days(30))});
            let system = Actor {
                perms: vec![entitlement::GRANT_PERMISSION.into()],
                ..Actor::system()
            };
            site.run(&system, "entitlement.grant", input).await.unwrap();
        } else {
            site.buy().await.unwrap();
        }
        if how == "older" {
            let none = "DELETE FROM job_once";
            sqlx::query(none).execute(&site.pool).await.unwrap();
            site.pool.close().await;
            site = Site::boot(dir.path(), clock.clone(), true).await;
        }
        assert_eq!(site.count(pending).await, 1, "{how}");
        clock.set(begun + Duration::days(30) - Duration::seconds(1));
        assert_eq!(site.run_due().await, 0, "{how}");
        assert!(site.registry.is_enabled("notes"), "{how}");
        clock.set(begun + Duration::days(30));
        assert_eq!(site.run_due().await, 1, "{how}");
        assert!(!site.registry.is_enabled("notes"), "{how}");
        site.pool.close().await;

        clock.set(begun + Duration::days(1));
        let site = Site::boot(dir.path(), clock, true).await;
        assert!(!site.registry.is_enabled("notes"), "{how}");
        assert_eq!(site.count(pending).await, 0, "{how}");
    }
}

/// With the clock behind, each look at the log puts the gate's time back at
/// its latest event: it does not run on from there.
#[tokio::test]
async fn each_look_at_the_log_gives_its_latest_time_again() {
    let dir = tempfile::tempdir().unwrap();
    let clock = start();
    let site = Site::boot(dir.path(), clock.clone(), true).await;
    let seen = clock.now();
    site.topup().await;
    clock.set(seen - Duration::days(40));
    let input = json!({"feature": FEATURE});
    let system = Actor {
        perms: vec![entitlement::GRANT_PERMISSION.into()],
        ..Actor::system()
    };
    for _ in 0..2 {
        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        let given = site.run(&system, "entitlement.grant", input.clone());
        given.await.unwrap();
    }
    let last = "SELECT MAX(starts_at) FROM site_entitlement";
    let last: String = sqlx::query_scalar(last)
        .fetch_one(&site.pool)
        .await
        .unwrap();
    assert!(last >= to_db(seen));
    assert!(last < to_db(seen + Duration::seconds(1)), "{last}");
}

/// A finer feature has no switch: a command's policy asks the port.
#[tokio::test]
async fn a_finer_feature_is_sold_and_asked_by_its_key() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut list = prices("30d");
    list.units[0].capability = "feature:ai.writer".into();
    let asked = ["ai.writer".to_owned()].into();
    let gate = Gate::new(pool.clone(), start(), Some(list), asked);
    let ask = |key: &str| karb_core::module::Entitlements::entitled(&gate, key);
    karb_core::module::Entitlements::refresh(&gate)
        .await
        .unwrap();
    assert!(matches!(
        ask("ai.writer"),
        Entitled::No { expired: false, .. }
    ));
    assert_eq!(ask("ai.assistant"), Entitled::Free);
    sqlx::query(
        "INSERT INTO site_entitlement (feature, source, ref, starts_at)
         VALUES ('ai.writer', 'grant', 't', '2026-01-01T00:00:00.000Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    karb_core::module::Entitlements::refresh(&gate)
        .await
        .unwrap();
    assert_eq!(
        karb_core::module::Entitlements::entitled(&gate, "ai.writer"),
        Entitled::Yes
    );
    for bad in ["writer", "Module:x", "module:", "a b.c", ""] {
        assert!(!entitlement::is_feature_key(bad), "{bad}");
    }
}

#[tokio::test]
async fn a_period_outside_the_list_is_refused() {
    let error = prices("7d").validate().unwrap_err().to_string();
    assert!(error.contains("30d or 365d"), "{error}");
    assert!(prices("365d").validate().is_ok());

    // A list stored some other way is refused when the gate reads it.
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    sqlx::query(
        "INSERT INTO wallet_price_list (id, value, version, updated_by, updated_at)
         VALUES (1, ?, 1, 'x', 'x')",
    )
    .bind(serde_json::to_string(&prices("7d")).unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let gate = Gate::new(pool, start(), None, ["module:notes".to_owned()].into());
    let r = karb_core::module::Entitlements::refresh(&gate).await;
    assert!(r.unwrap_err().to_string().contains("30d or 365d"));
}

#[tokio::test]
async fn a_feature_has_one_period_on_the_price_list() {
    let mut list = prices("30d");
    for unit in ["365d", "30d"] {
        let mut two = list.clone();
        two.units.push(prices(unit).units.remove(0));
        let error = two.validate().unwrap_err().to_string();
        assert!(error.contains("one period per feature"), "{error}");
    }
    // Metered capabilities are priced by unit, as many as there are.
    list.units[0].capability = "storage".into();
    let mut second = list.units[0].clone();
    second.unit = "gb_day".into();
    list.units.push(second);
    assert!(list.validate().is_ok());
}

/// The purchase names what the buyer saw, and takes nothing for anything else.
#[tokio::test]
async fn a_price_that_is_not_the_one_shown_is_not_charged() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    for (unit, amount) in [
        ("30d", FAKE_PRICE - 1),
        ("30d", FAKE_PRICE + 1),
        ("365d", FAKE_PRICE),
    ] {
        let refused = code_of(site.buy_shown(unit, amount).await.unwrap_err());
        assert!(refused.contains("price_changed"), "{refused}");
        assert!(refused.contains("قیمت تغییر کرده است"), "{refused}");
    }
    let bare = json!({"feature": FEATURE});
    let r = site.run(&site.owner, "entitlement.purchase", bare).await;
    assert!(r.is_err(), "a purchase carries its price");
    assert_eq!(site.rows().await, 0);
    assert_eq!(site.balance().await, FAKE_TOPUP);
}

#[tokio::test]
async fn a_name_no_gate_knows_is_neither_sold_nor_granted() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let known = module_features(&[Box::new(Notes) as Box<dyn Module>]).unwrap();
    for name in [
        "feature:shop.checkout",
        "feature:module:nots",
        "feature:module:site",
        "feature:Notes",
    ] {
        let mut list = prices("30d");
        let mut stray = list.units[0].clone();
        stray.capability = name.into();
        list.units.push(stray);
        let error = entitlement::check_sold(&list, &known).unwrap_err();
        assert!(error.to_string().contains(name), "{error}");
        assert_eq!(entitlement::unsold(&list, &known), [name]);
        // The line is left out; the rest of the list still sells.
        let sold = list.units[0].capability["feature:".len()..].to_owned();
        let gate = Gate::new(pool.clone(), start(), Some(list), known.clone());
        Entitlements::refresh(&gate).await.unwrap();
        assert_eq!(gate.entitled(&name["feature:".len()..]), Entitled::Free);
        assert_ne!(gate.entitled(&sold), Entitled::Free, "{sold}");
    }
    assert!(entitlement::check_sold(&prices("30d"), &known).is_ok());
    pool.close().await;

    let other = tempfile::tempdir().unwrap();
    let site = Site::boot(other.path(), start(), true).await;
    site.topup().await;
    let operator = Actor::job(&[entitlement::GRANT_PERMISSION]);
    let buy = json!({"feature": "shop.checkout", "unit": "30d", "amount_rial": FAKE_PRICE});
    let grant = json!({"feature": "shop.checkout"});
    for (actor, name, input) in [
        (&site.owner, "entitlement.purchase", buy),
        (&operator, "entitlement.grant", grant),
    ] {
        let refused = code_of(site.run(actor, name, input).await.unwrap_err());
        assert!(refused.contains("unknown"), "{name}: {refused}");
    }
    assert_eq!(site.rows().await, 0);
    assert_eq!(site.balance().await, FAKE_TOPUP);
}

#[tokio::test]
async fn a_held_feature_is_renewable_in_its_last_days_from_its_old_end() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    let bought = site.clock.now();
    site.buy().await.unwrap();
    let end = bought + Duration::days(30);
    assert!(site.entry().get("renewable").is_none());
    site.clock
        .set(end - Duration::days(3) - Duration::seconds(1));
    assert!(site.entry().get("renewable").is_none());
    site.clock.set(end - Duration::days(3));
    assert_eq!(
        site.entry()["renewable"],
        json!({"feature": FEATURE, "unit": "feature:module:notes", "expires_at": to_db(end)})
    );
    let out = site.buy().await.unwrap();
    assert_eq!(out["expires_at"], to_db(end + Duration::days(30)));
    assert!(site.entry().get("renewable").is_none(), "renewed");
    assert_eq!(site.balance().await, FAKE_TOPUP - 2 * FAKE_PRICE);
}

/// A purchase is paid from the rial wallet: closed on a site whose currency
/// is not rial (ADR 0609, M3b).
#[tokio::test]
async fn a_purchase_is_closed_on_a_site_that_is_not_rial() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site::boot(dir.path(), start(), true).await;
    site.topup().await;
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#)
        .execute(&site.pool)
        .await
        .unwrap();
    let err = format!("{:?}", site.buy().await.unwrap_err());
    assert!(err.contains("currency_closed"), "{err}");
    assert_eq!(site.rows().await, 0);
}
