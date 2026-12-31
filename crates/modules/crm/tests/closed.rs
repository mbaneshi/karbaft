//! Who is closed to contact, asked by SQL and by the module's records: the two
//! answer alike, a broken row is never a yes, and a write sees its own no.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Module, ModuleBuilder, Value, async_trait, json, sqlx,
};
use karb_module_crm::{Crm, closed_both};
use std::sync::{Arc, OnceLock};

/// The CRM, with its database handle handed to the test.
struct Handed(Arc<OnceLock<Db>>);

struct Nothing;

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct NoInput {}

#[async_trait]
impl Command for Nothing {
    const NAME: &'static str = "crm.test.nothing";
    const DESCRIPTION: &'static str = "Test only.";
    const PERMISSION: &'static str = "crm:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoInput;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: NoInput) -> Result<Value, CommandError> {
        Ok(Value::Null)
    }
}

impl Module for Handed {
    fn manifest(&self) -> &'static str {
        Crm.manifest()
    }
    fn register(&self, m: &mut ModuleBuilder) {
        Crm.register(m);
        let handed = self.0.clone();
        m.command_with(move |db| {
            let _ = handed.set(db);
            Nothing
        });
    }
}

async fn site() -> (Site, Db) {
    let handed = Arc::new(OnceLock::new());
    let site = Site::new(vec![Box::new(Handed(handed.clone()))]).await;
    let db = handed.get().unwrap().clone();
    (site, db)
}

/// Both answers, which are one; `None` is an error of both.
async fn both(db: &Db) -> Option<(Vec<String>, Vec<String>)> {
    let mut read = db.read().await.unwrap();
    let sql = closed_both::by_sql(read.conn()).await.ok();
    let records = closed_both::by_records(&mut read.records()).await.ok();
    assert_eq!(sql, records);
    records
}

/// Stores `data` as it is, past the schema and the hooks. What is not JSON the
/// contacts' index refuses: it goes first, to stand for a database where the
/// row got in without it.
async fn put(s: &Site, contact: bool, id: &str, data: &str) {
    if serde_json::from_str::<Value>(data).is_err() {
        sqlx::query("DROP INDEX IF EXISTS crm_crm_contact_business_ref")
            .execute(s.pool())
            .await
            .unwrap();
    }
    let at = "2026-12-01T00:00:00.000Z";
    let insert = if contact {
        sqlx::query(
            "INSERT INTO crm_crm_contact (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', ?3, ?3)",
        )
    } else {
        sqlx::query(
            "INSERT INTO crm_crm_business (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', ?3, ?3)",
        )
    };
    let insert = insert.bind(id).bind(data).bind(at);
    insert.execute(s.pool()).await.unwrap();
}

#[tokio::test]
async fn odd_values_are_read_and_nobody_is_left_out() {
    let (s, db) = site().await;
    put(&s, false, "a", r#"{"phone":"021-88880001"}"#).await;
    assert_eq!(both(&db).await.unwrap(), (vec![], vec![]));
    // The number as a number, the yes as 1, and a contact of no business.
    put(&s, false, "b", r#"{"phone":2188880001,"do_not_contact":1}"#).await;
    put(&s, true, "c0", r#"{"do_not_contact":true}"#).await;
    assert_eq!(both(&db).await.unwrap().0, ["a", "b"]);
    // A word is no yes; a list and a text are no record.
    put(&s, false, "c", r#"{"phone":null,"do_not_contact":"true"}"#).await;
    put(&s, false, "d", r#"{"phone":{"x":[1]}}"#).await;
    put(&s, false, "e", "[1]").await;
    put(&s, true, "c1", r#""a text""#).await;
    let two = r#"{"business":"d","do_not_contact":1.0,"phone":"۰۲۱۸۸۸۸۰۰۰۲; 02188880003"}"#;
    put(&s, true, "c2", two).await;
    let (businesses, numbers) = both(&db).await.unwrap();
    assert_eq!(businesses, ["a", "b", "d"]);
    assert_eq!(numbers, ["2188880001", "2188880002", "2188880003"]);
}

#[tokio::test]
async fn a_broken_row_is_an_error_and_never_a_yes() {
    for contact in [false, true] {
        for no in [false, true] {
            let (s, db) = site().await;
            let data = json!({"phone": "02188880001", "do_not_contact": no});
            put(&s, false, "a", &data.to_string()).await;
            assert!(both(&db).await.is_some());
            put(&s, contact, "z", "not json").await;
            assert!(both(&db).await.is_none(), "contact {contact}, no {no}");
        }
    }
}

/// With a broken contact no message goes out: the refusal of today.
#[tokio::test]
async fn while_a_contact_cannot_be_read_nothing_is_sent() {
    let (s, _db) = site().await;
    let settings = json!({"optout_line": "لغو ۱۱"});
    s.run("crm.outreach.settings_set", settings).await.unwrap();
    let business = json!({"name": "کلینیک", "phone": "09120000001"});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    s.create("crm_opportunity", deal).await.unwrap();
    put(&s, true, "z", "not json").await;
    let notice = json!({"key": "k", "body": "سلام", "businesses": [business], "confirmed": 1});
    assert!(s.run("crm.notice.send", notice).await.is_err());
    let waiting: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM crm_notice_to")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!((waiting, s.outbox().await.len()), (0, 0));
}

#[tokio::test]
async fn a_no_of_the_same_write_counts_at_once() {
    let (s, db) = site().await;
    let mut ids = Vec::new();
    for _ in 0..2 {
        let data = json!({"name": "کلینیک", "phone": "02188880001"});
        ids.push(s.create("crm_business", data).await.unwrap());
    }
    let ctx = Ctx::system(s.owner().clone());
    let mut tx = db.write("crm.test.nothing").await.unwrap();
    let data = json!({"name": "کلینیک", "phone": "02188880001", "do_not_contact": true});
    tx.update(&ctx, "crm_business", &ids[0], data, 1)
        .await
        .unwrap();
    let inside = closed_both::by_records(&mut tx.records()).await.unwrap();
    assert_eq!(inside, closed_both::by_sql(tx.conn()).await.unwrap());
    assert_eq!(inside.0.len(), 2, "the twin too");
    // Not committed: nobody outside sees it, and nothing stays.
    assert_eq!(both(&db).await.unwrap().0.len(), 0);
    drop(tx);
    assert_eq!(both(&db).await.unwrap().0.len(), 0);
}
