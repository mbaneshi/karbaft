//! `x-money` (ADR 00NN, M3c part 2): a generated read puts the currency of
//! an amount beside it: the record's own `currency` when the type has one,
//! otherwise the site's. A record that states its own is never read in the
//! site's currency.

use karb_core::auth::{Actor, create_user};
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

/// A price: its amount is in the site's currency.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Price {
    name: String,
    #[schemars(extend("x-agent" = true, "x-money" = true))]
    amount: i64,
}

impl Entity for Price {
    const TYPE: &'static str = "price";
    const LABEL: &'static str = "قیمت";
    const LABEL_PLURAL: &'static str = "قیمت‌ها";
    const TITLE_FIELD: &'static str = "name";
}

/// A bill: it says its own currency, absent meaning rial.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Bill {
    name: String,
    #[schemars(extend("x-agent" = true, "x-money" = true))]
    total: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    currency: String,
}

impl Entity for Bill {
    const TYPE: &'static str = "bill";
    const LABEL: &'static str = "صورت‌حساب";
    const LABEL_PLURAL: &'static str = "صورت‌حساب‌ها";
    const TITLE_FIELD: &'static str = "name";
}

/// No amount: no currency in its answers.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    name: String,
    #[schemars(extend("x-agent" = true))]
    text: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "name";
}

fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("pw-{}-{nanos}", std::process::id())
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    agent: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &password(), "admin")
        .await
        .unwrap();
    let store = EntityStore::new(pool.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for def in [
        Arc::new(EntityDef::of::<Price>("test")),
        Arc::new(EntityDef::of::<Bill>("test")),
        Arc::new(EntityDef::of::<Note>("test")),
    ] {
        store.ensure_table(&def).await.unwrap();
        for c in crud_commands(def.clone(), store.clone()) {
            commands.register_erased(c);
        }
    }
    let admin = Ctx::system(admin);
    let mut actor = Actor::agent_for(&admin.actor);
    actor.perms = ["price:read", "bill:read", "note:read"]
        .map(str::to_owned)
        .to_vec();
    T {
        _dir: dir,
        pool,
        commands,
        agent: Ctx::system(actor),
    }
}

async fn create(t: &T, ty: &str, data: Value) -> String {
    let admin = {
        let mut a = Actor::agent_for(&t.agent.actor);
        a.perms = vec!["*:*".to_owned()];
        Ctx::system(a)
    };
    t.commands
        .run(&admin, &format!("{ty}.create"), json!({"data": data}))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn read(t: &T, ty: &str, id: &str) -> Value {
    t.commands
        .run(&t.agent, &format!("{ty}.read"), json!({"id": id}))
        .await
        .unwrap()["data"]
        .clone()
}

async fn site_in(t: &T, code: &str) {
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', ?, 1)"#)
        .bind(format!("{{\"code\":\"{code}\"}}"))
        .execute(&t.pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn an_amount_without_a_currency_of_its_own_is_read_in_the_sites() {
    let t = setup().await;
    let id = create(&t, "price", json!({"name": "a", "amount": 1999})).await;
    assert_eq!(
        read(&t, "price", &id).await,
        json!({"amount": 1999, "currency": "IRR"})
    );
    site_in(&t, "EUR").await;
    assert_eq!(
        read(&t, "price", &id).await,
        json!({"amount": 1999, "currency": "EUR"})
    );
    let found = t
        .commands
        .run(&t.agent, "price.find", json!({}))
        .await
        .unwrap();
    assert_eq!(found["items"][0]["data"]["currency"], "EUR");
}

#[tokio::test]
async fn a_record_that_states_its_own_currency_is_never_read_in_the_sites() {
    let t = setup().await;
    site_in(&t, "EUR").await;
    // No field on the record means rial, though the site is euro.
    let old = create(&t, "bill", json!({"name": "old", "total": 5000})).await;
    assert_eq!(read(&t, "bill", &old).await["currency"], "IRR");
    let dollars = create(
        &t,
        "bill",
        json!({"name": "us", "total": 5000, "currency": "USD"}),
    )
    .await;
    assert_eq!(read(&t, "bill", &dollars).await["currency"], "USD");
}

#[tokio::test]
async fn an_answer_without_an_amount_carries_no_currency() {
    let t = setup().await;
    site_in(&t, "EUR").await;
    let id = create(&t, "note", json!({"name": "n", "text": "hello"})).await;
    assert_eq!(read(&t, "note", &id).await, json!({"text": "hello"}));
}
