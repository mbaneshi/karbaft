//! Who is closed to contact, where the stored rows are not as they should be:
//! an odd value is still read, a broken row is never a yes, and a write sees
//! its own no. Asked only by what others use: `crm.contact.closed` for the
//! businesses, `direct::check_sms` for a number.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Module, ModuleBuilder, SqliteConnection, Value,
    anyhow, async_trait, json, sqlx,
};
use karb_module_crm::{Crm, direct};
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

/// A site whose texts carry the way to say no, so that a number is refused
/// for its own sake alone.
async fn site() -> (Site, Db) {
    let handed = Arc::new(OnceLock::new());
    let site = Site::new(vec![Box::new(Handed(handed.clone()))]).await;
    let settings = json!({"optout_line": "لغو ۱۱"});
    site.run("crm.outreach.settings_set", settings)
        .await
        .unwrap();
    let db = handed.get().unwrap().clone();
    (site, db)
}

/// The businesses that are closed, sorted.
async fn businesses(s: &Site) -> Result<Vec<String>, CommandError> {
    let out = s.run("crm.contact.closed", json!({})).await?;
    Ok(serde_json::from_value(out["businesses"].clone()).unwrap())
}

/// Whether a text to this mobile is refused because somebody said no.
async fn number(conn: &mut SqliteConnection, mobile: &str) -> Result<bool, CommandError> {
    // Half past twelve in Tehran.
    let now = "2026-12-20T09:00:00Z".parse().unwrap();
    match direct::check_sms(conn, now, mobile, "سلام").await? {
        Ok(_) => Ok(false),
        Err("do_not_contact") => Ok(true),
        // Not asked at all: whose number is closed can't be known.
        Err("unreadable_no") => Err(CommandError::Other(anyhow::anyhow!("unreadable_no"))),
        Err(other) => panic!("{mobile}: {other}"),
    }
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
    let (s, _db) = site().await;
    put(&s, false, "a", r#"{"phone":"0912-000 0001"}"#).await;
    assert!(businesses(&s).await.unwrap().is_empty());
    // The number as a number, the yes as 1, and a contact of no business.
    let odd = r#"{"phone":9120000001,"do_not_contact":1}"#;
    put(&s, false, "b", odd).await;
    put(&s, true, "c0", r#"{"do_not_contact":true}"#).await;
    assert_eq!(businesses(&s).await.unwrap(), ["a", "b"]);
    // A word is a no like any other value.
    let word = r#"{"phone":"09120000004","do_not_contact":"true"}"#;
    put(&s, false, "c", word).await;
    put(&s, false, "d", r#"{"phone":{"x":[1]}}"#).await;
    let two = r#"{"business":"d","do_not_contact":1.0,"phone":"۰۹۱۲۰۰۰۰۰۰۲; 09120000003"}"#;
    put(&s, true, "c2", two).await;
    assert_eq!(businesses(&s).await.unwrap(), ["a", "b", "c", "d"]);
    let mut conn = s.pool().acquire().await.unwrap();
    for (mobile, closed) in [
        ("09120000001", true),
        ("09120000002", true),
        ("09120000003", true),
        ("09120000004", true),
        ("09120000005", false),
    ] {
        assert_eq!(number(&mut conn, mobile).await.unwrap(), closed, "{mobile}");
    }
    drop(conn);
    // A list and a text are no record: what they said nobody knows.
    for (contact, data) in [(false, "[1]"), (true, r#""a text""#)] {
        put(&s, contact, "e", data).await;
        let no = businesses(&s).await.unwrap_err();
        assert!(format!("{no:?}").contains("unreadable_no"), "{no:?}");
        let table = if contact {
            "crm_crm_contact"
        } else {
            "crm_crm_business"
        };
        let gone = format!("DELETE FROM {table} WHERE id = 'e'");
        let gone = sqlx::query(sqlx::AssertSqlSafe(gone));
        gone.execute(s.pool()).await.unwrap();
        assert_eq!(businesses(&s).await.unwrap(), ["a", "b", "c", "d"]);
    }
}

#[tokio::test]
async fn a_broken_row_is_an_error_and_never_a_yes() {
    for contact in [false, true] {
        for no in [false, true] {
            let (s, _db) = site().await;
            let data = json!({"phone": "09120000001", "do_not_contact": no});
            put(&s, false, "a", &data.to_string()).await;
            let mut conn = s.pool().acquire().await.unwrap();
            assert_eq!(number(&mut conn, "09120000001").await.unwrap(), no);
            put(&s, contact, "z", "not json").await;
            assert!(businesses(&s).await.is_err(), "contact {contact}, no {no}");
            for mobile in ["09120000001", "09120000009"] {
                let out = number(&mut conn, mobile).await;
                assert!(out.is_err(), "contact {contact}, no {no}, {mobile}");
            }
        }
    }
}

/// With a broken contact no notice goes out, nor waits to.
#[tokio::test]
async fn while_a_contact_cannot_be_read_a_notice_is_refused() {
    let (s, _db) = site().await;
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

/// The write that sends asks in its own transaction: a no written there a
/// moment before counts, for the number and for the other record that has it.
#[tokio::test]
async fn a_no_of_the_same_write_counts_at_once() {
    let (s, db) = site().await;
    let data = json!({"name": "کلینیک", "phone": "09120000001"});
    let said = s.create("crm_business", data.clone()).await.unwrap();
    s.create("crm_business", data.clone()).await.unwrap();
    let ctx = Ctx::system(s.owner().clone());
    let mut tx = db.write("crm.test.nothing").await.unwrap();
    assert!(!number(tx.conn(), "09120000001").await.unwrap());
    let mut no = data;
    no["do_not_contact"] = json!(true);
    tx.update(&ctx, "crm_business", &said, no, 1).await.unwrap();
    assert!(number(tx.conn(), "09120000001").await.unwrap());
    // Not committed: nobody outside sees it, and nothing stays.
    assert!(businesses(&s).await.unwrap().is_empty());
    drop(tx);
    assert!(businesses(&s).await.unwrap().is_empty());
}
