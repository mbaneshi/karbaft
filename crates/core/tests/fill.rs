//! `Entity::fill`: what the program puts in a record before it is written.

use karb_core::auth::create_user;
use karb_core::command::Commands;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Module, ModuleBuilder, RecordHook, Value,
    json, sqlx,
};
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Card {
    text: String,
    /// The text's length, filled.
    #[serde(default)]
    #[schemars(range(max = 5))]
    length: u64,
}

impl Entity for Card {
    const TYPE: &'static str = "card";
    const LABEL: &'static str = "card";
    const LABEL_PLURAL: &'static str = "cards";
    const TITLE_FIELD: &'static str = "text";
    const PROGRAM_FIELDS: &'static [&'static str] = &["length"];

    async fn fill(hook: &mut RecordHook<'_>, _: &Ctx, data: &mut Value) -> anyhow::Result<()> {
        let text = data["text"].as_str().unwrap_or_default();
        anyhow::ensure!(text != "no", "refused");
        // An update counts what it replaces too.
        let was = hook
            .before()
            .and_then(|b| b["length"].as_u64())
            .unwrap_or(0);
        data["length"] = json!(text.chars().count() as u64 + was);
        Ok(())
    }
}

/// How often the rules of a [`Bare`] ran.
static CHECKED: AtomicUsize = AtomicUsize::new(0);

/// No `fill` and no hook that asks what it was.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Bare {
    text: String,
}

impl Entity for Bare {
    const TYPE: &'static str = "card_bare";
    const LABEL: &'static str = "bare";
    const LABEL_PLURAL: &'static str = "bares";
    const TITLE_FIELD: &'static str = "text";

    fn check(_: &Value) -> Vec<(String, String)> {
        CHECKED.fetch_add(1, SeqCst);
        vec![]
    }
}

/// The module's own way to the program's field.
struct SetLength {
    db: Db,
}

#[async_trait::async_trait]
impl Command for SetLength {
    const NAME: &'static str = "card.set_length";
    const DESCRIPTION: &'static str = "Set a card's length.";
    const PERMISSION: &'static str = "card:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let id = input["id"].as_str().unwrap_or_default();
        let mut tx = self.db.write(Self::NAME).await?;
        let data = json!({"text": "a", "length": input["length"]});
        tx.update(ctx, "card", id, data, 1).await?;
        tx.commit().await?;
        Ok(Value::Null)
    }
}

struct Cards;

impl Module for Cards {
    fn manifest(&self) -> &'static str {
        "id = \"card\"\nversion = \"0.1.0\"\nlabel = \"card\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Card>();
        m.entity::<Bare>();
        m.command_with(|db| SetLength { db });
    }
}

/// Every version and event of the records, oldest first.
async fn written(s: &TestSite) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT event || ' ' || coalesce(after, '') FROM event_log
         WHERE entity_type = 'card' ORDER BY seq",
    )
    .fetch_all(s.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn filled_fields_are_one_write_and_checked_like_any_other() {
    let s = TestSite::new(vec![Box::new(Cards)]).await;
    let id = s.create("card", json!({"text": "ab"})).await.unwrap();
    let row = s.get("card", &id).await.unwrap();
    assert_eq!(row["data"]["length"], 2);
    assert_eq!(row["version"], 1);

    let change = json!({"id": id, "data": {"text": "c"}, "version": 1});
    s.run("card.update", change).await.unwrap();
    let row = s.get("card", &id).await.unwrap();
    assert_eq!(
        (&row["data"]["length"], &row["version"]),
        (&json!(3), &json!(2))
    );
    assert_eq!(written(&s).await.len(), 2);

    // What is filled meets the schema, and a refusal writes nothing.
    for text in ["abcdefg", "no"] {
        let out = s.create("card", json!({ "text": text })).await;
        assert!(out.is_err(), "{text}");
    }
    let long = json!({"id": id, "data": {"text": "abc"}, "version": 2});
    let out = s.run("card.update", long).await;
    assert!(matches!(out, Err(CommandError::Invalid(_))), "{out:?}");
    assert_eq!(written(&s).await.len(), 2);
    assert_eq!(s.get("card", &id).await.unwrap()["version"], 2);
}

/// Shaping the old row runs the type's rules on it, so one run is the new
/// data's alone.
#[tokio::test]
async fn an_update_nobody_asks_about_does_not_shape_the_old_row() {
    let s = TestSite::new(vec![Box::new(Cards)]).await;
    let id = s.create("card_bare", json!({"text": "a"})).await.unwrap();
    CHECKED.store(0, SeqCst);
    let change = json!({"id": id, "data": {"text": "b"}, "version": 1});
    s.run("card_bare.update", change).await.unwrap();
    assert_eq!(CHECKED.load(SeqCst), 1);
}

/// What only the program writes: refused from the kernel's own commands,
/// kept when not sent, set by the module's command.
#[tokio::test]
async fn a_program_field_is_the_modules_to_change() {
    let s = TestSite::new(vec![Box::new(Cards)]).await;
    let refused = |out: Result<Value, CommandError>| match out {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(e.codes.get("/data/length").unwrap(), "field.locked");
        }
        other => panic!("not refused: {other:?}"),
    };
    let data = json!({"data": {"text": "a", "length": 3}});
    refused(s.run("card.create", data).await);
    // Its default is no other value.
    let id = s.create("card", json!({"text": "", "length": 0})).await;
    let id = id.unwrap();
    let set = json!({"id": id, "length": 4});
    s.run("card.set_length", set).await.unwrap();
    // `fill` adds the text's length to what was there.
    assert_eq!(s.get("card", &id).await.unwrap()["data"]["length"], 1);
    let update = |data: Value| json!({"id": id, "data": data, "version": 2});
    refused(
        s.run("card.update", update(json!({"text": "b", "length": 3})))
            .await,
    );
    let same = update(json!({"text": "b", "length": 1}));
    s.run("card.update", same).await.unwrap();
    let unsent = json!({"id": id, "data": {"text": "c"}, "version": 3});
    s.run("card.update", unsent).await.unwrap();
    // Kept, then filled: 2 + 1.
    assert_eq!(s.get("card", &id).await.unwrap()["data"]["length"], 3);
}

/// `fill` refuses "no" on the write; a dry run never asks it.
#[tokio::test]
async fn a_dry_run_does_not_fill() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let owner = create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Cards)],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .unwrap();
    let ctx = Ctx::system(owner);
    let input = json!({"data": {"text": "no"}});
    let dry = commands.dry_run(&ctx, "card.create", input.clone()).await;
    assert!(dry.is_ok(), "{dry:?}");
    assert!(commands.run(&ctx, "card.create", input).await.is_err());
}

/// A person writes a row nobody can read anew: what the program filled is lost
/// with it, so its field is judged as in a new record, in the dry run too.
#[tokio::test]
async fn a_program_field_of_a_row_nobody_can_read_is_judged_as_in_a_new_one() {
    let s = TestSite::new(vec![Box::new(Cards)]).await;
    let id = s.create("card", json!({"text": "ab"})).await.unwrap();
    for (stored, version) in [("{bad", 1), (r#"{"text":"a","length":4,"length":5}"#, 2)] {
        sqlx::query("UPDATE card_card SET data = ? WHERE id = ?")
            .bind(stored)
            .bind(&id)
            .execute(s.pool())
            .await
            .unwrap();
        let update = |data: Value| json!({"id": id, "data": data, "version": version});
        let sent = s.run("card.update", update(json!({"text": "b", "length": 4})));
        let Err(CommandError::Invalid(no)) = sent.await else {
            panic!("a filled field was taken from a person: {stored}")
        };
        assert_eq!(no.codes["/data/length"], "field.locked", "{stored}");
        let unsent = update(json!({"text": "abc"}));
        s.run("card.update", unsent).await.unwrap();
        let row = s.get("card", &id).await.unwrap();
        assert_eq!(row["data"]["length"], 3, "filled anew: {stored}");
    }
}
