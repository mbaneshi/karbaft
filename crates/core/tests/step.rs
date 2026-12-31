//! A step is a piece of one module's work that another runs inside its own
//! write: both are kept, or neither.

use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::module_db::Db;
use karb_core::testkit::TestSite;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::future::Future;
use std::pin::Pin;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Entry {
    text: String,
}

impl karb_core::sdk::Entity for Entry {
    const TYPE: &'static str = "book_entry";
    const LABEL: &'static str = "ثبت";
    const LABEL_PLURAL: &'static str = "ثبت‌ها";
    const TITLE_FIELD: &'static str = "text";
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Sale {
    text: String,
}

impl karb_core::sdk::Entity for Sale {
    const TYPE: &'static str = "till_sale";
    const LABEL: &'static str = "فروش";
    const LABEL_PLURAL: &'static str = "فروش‌ها";
    const TITLE_FIELD: &'static str = "text";
}

type Ran<'a> = Pin<Box<dyn Future<Output = Result<Value, CommandError>> + Send + 'a>>;

/// Writes an entry. `bad` writes it and then fails; `no` refuses, having
/// written nothing; `again` tries a step of its own.
fn write<'a>(tx: &'a mut karb_core::sdk::Tx, ctx: &'a Ctx, input: Value) -> Ran<'a> {
    Box::pin(async move {
        let text = input["text"].as_str().unwrap_or_default();
        if text == "no" {
            return Ok(json!({"refused": "no"}));
        }
        if text == "hang" {
            std::future::pending::<()>().await;
        }
        if text == "silent" {
            // The owner's own table, and nobody says so in the log.
            sqlx::query("INSERT INTO book_line (text) VALUES ('x')")
                .execute(tx.conn())
                .await
                .map_err(|e| CommandError::Other(e.into()))?;
            return Ok(Value::Null);
        }
        if text == "again" {
            tx.run(ctx, "book.write", json!({"text": "b"})).await?;
        }
        let (id, _) = tx.create(ctx, "book_entry", json!({"text": text})).await?;
        if text == "bad" {
            return Err(stop());
        }
        Ok(json!({"id": id}))
    })
}

struct Book;

impl Module for Book {
    fn manifest(&self) -> &'static str {
        "id = \"book\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Entry>();
        m.setup("CREATE TABLE IF NOT EXISTS book_line (text TEXT)");
        m.step("book.write", write);
    }
}

/// Makes a sale and has the book write it. `keep` goes on after the step
/// failed; `late` fails after the step.
struct Sell {
    db: Db,
}

#[async_trait::async_trait]
impl Command for Sell {
    const NAME: &'static str = "till.sell";
    const DESCRIPTION: &'static str = "Sell.";
    const PERMISSION: &'static str = "till:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let text = input["text"].as_str().unwrap_or_default();
        let name = input["step"].as_str().unwrap_or("book.write");
        let mut tx = self.db.write(Self::NAME).await?;
        // `alone` leaves the log to the step.
        if input["alone"] != true {
            tx.create(ctx, "till_sale", json!({"text": text})).await?;
        }
        if text == "hang" {
            let run = tx.run(ctx, name, json!({"text": text}));
            let wait = std::time::Duration::from_millis(20);
            assert!(tokio::time::timeout(wait, run).await.is_err());
            tx.commit().await?;
            return Ok(Value::Null);
        }
        let out = tx.run(ctx, name, json!({"text": text})).await;
        if input["keep"] != true {
            out.as_ref().map_err(|_| stop())?;
        }
        // The write is this module's again.
        if input["alone"] != true {
            tx.create(ctx, "till_sale", json!({"text": "after"}))
                .await?;
        }
        if input["late"] == true {
            return Err(stop());
        }
        tx.commit().await?;
        Ok(json!({"ran": out.ok().flatten()}))
    }
}

struct Till(&'static str);

impl Module for Till {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Sale>();
        m.command_with(|db| Sell { db });
    }
}

const TILL: &str =
    "id = \"till\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\"\nruns = [\"book.write\"]";

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Book), Box::new(Till(TILL))]).await
}

async fn counts(s: &TestSite) -> (usize, usize) {
    let sales = s.list("till_sale").await.len();
    (sales, s.list("book_entry").await.len())
}

#[tokio::test]
async fn both_are_written_in_one_commit_under_the_callers_name() {
    let s = site().await;
    let out = s.run("till.sell", json!({"text": "a"})).await.unwrap();
    assert!(out["ran"]["id"].is_string(), "{out}");
    assert_eq!(counts(&s).await, (2, 1));
    let by: String = sqlx::query_scalar("SELECT command FROM event_log WHERE entity_type = ?")
        .bind("book_entry")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(by, "till.sell");
}

#[tokio::test]
async fn a_refusal_is_a_value_and_the_caller_goes_on() {
    let s = site().await;
    let out = s.run("till.sell", json!({"text": "no"})).await.unwrap();
    assert_eq!(out["ran"]["refused"], "no");
    assert_eq!(counts(&s).await, (2, 0));
}

#[tokio::test]
async fn neither_is_kept_when_either_fails() {
    let s = site().await;
    for input in [
        json!({"text": "a", "late": true}),
        json!({"text": "bad"}),
        // The caller swallows the step's error: the write is lost all the same.
        json!({"text": "bad", "keep": true}),
        // A step runs no step.
        json!({"text": "again", "keep": true}),
        // Dropped half way, it is as one that failed.
        json!({"text": "hang"}),
        // What the owner writes is logged like any other write (K1).
        json!({"text": "silent", "alone": true}),
    ] {
        assert!(s.run("till.sell", input.clone()).await.is_err(), "{input}");
        assert_eq!(counts(&s).await, (0, 0), "{input}");
    }
}

#[tokio::test]
async fn a_named_step_runs_with_its_owner_off_and_not_without_it() {
    let s = site().await;
    let other = json!({"text": "a", "step": "book.erase"});
    assert!(s.run("till.sell", other).await.is_err());
    s.set_enabled("book", false).await;
    let out = s.run("till.sell", json!({"text": "a"})).await.unwrap();
    assert!(out["ran"]["id"].is_string(), "{out}");

    // Only an owner that is not in the build answers nothing.
    let s = TestSite::new(vec![Box::new(Till(TILL))]).await;
    let out = s.run("till.sell", json!({"text": "a"})).await.unwrap();
    assert_eq!(out["ran"], Value::Null);
}

#[tokio::test]
async fn a_step_that_is_not_there_stops_the_start() {
    const WRONG: &str = "id = \"till\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\"\nruns = [\"book.erase\"]";
    let start = TestSite::try_new(vec![Box::new(Book), Box::new(Till(WRONG))]).await;
    let said = start.err().expect("no start").to_string();
    assert!(said.contains("no such step"), "{said}");
}

fn stop() -> CommandError {
    let reason = "stop".to_owned();
    CommandError::Forbidden { reason }
}
