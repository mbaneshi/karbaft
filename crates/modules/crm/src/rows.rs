//! The module's own records, read through the kernel's `Records` instead of
//! SQL. A function here takes `&mut Records`, which a [`Read`] (a preview, a
//! page) and a [`Tx`] (the decision that is then written) both open.
//!
//! The forms that take a bare connection (`outreach::fetch`,
//! `said_no::closed`, `crate::load_settings`) stay beside these until their
//! last caller has moved.

use crate::said_no::{Closed, Said, close};
use crate::{Business, Contact, OutreachSettings};
use karb_core::sdk::{
    CommandError, Entity, Find, Read, Records, SqliteConnection, Tx, Value, anyhow, zone_in,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// An open read or write of this module, for a function that needs records
/// and still something else. Goes with the old forms.
pub trait Rows: Send {
    fn records(&mut self) -> Records<'_>;
    /// For what is not a record: a side table, the site's own settings.
    fn conn(&mut self) -> &mut SqliteConnection;
}

macro_rules! rows {
    ($($side:ty),+) => {$(
        impl Rows for $side {
            fn records(&mut self) -> Records<'_> {
                <$side>::records(self)
            }
            fn conn(&mut self) -> &mut SqliteConnection {
                <$side>::conn(self)
            }
        }
    )+};
}
rows!(Read, Tx);

/// A stored row that is not JSON is an error, never an empty record. The
/// message says nothing of what is in it.
fn unreadable() -> CommandError {
    CommandError::Other(anyhow::anyhow!("a stored crm row is not JSON"))
}

/// The data of a row as `Records::find` gives it.
pub(crate) fn data(row: &mut Value) -> Result<Value, CommandError> {
    match row["data"].take() {
        Value::Null => Err(unreadable()),
        data => Ok(data),
    }
}

/// One row's `(data, version)` by id.
pub(crate) async fn fetch(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let Some(mut row) = records.get(type_, id).await? else {
        return Ok(None);
    };
    let version = row["version"].as_i64().unwrap_or_default();
    Ok(Some((data(&mut row)?, version)))
}

/// A row that an `x-ref` guarantees; its absence is an internal error.
pub(crate) async fn fetch_ref(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<(Value, i64), CommandError> {
    let found = fetch(records, type_, id).await?;
    found.ok_or_else(|| CommandError::Other(anyhow::anyhow!("a referenced crm row is missing")))
}

/// The data of each row as `T`, whose fields all have a default. A row that
/// is JSON but no record names nothing (`T::default()`), as `json_extract`
/// has it; one that is not JSON is an error.
pub(crate) async fn typed<T: DeserializeOwned + Default>(
    records: &mut Records<'_>,
    type_: &str,
    find: &Find,
) -> Result<Vec<T>, CommandError> {
    let read = |row: serde_json::Result<T>| match row {
        Ok(row) => Ok(row),
        Err(e) if e.is_data() => Ok(T::default()),
        Err(_) => Err(unreadable()),
    };
    let found = records.find_as(type_, find).await?;
    found.into_iter().map(read).collect()
}

/// A stored text, `default` where there is none (`COALESCE`). Any other kind
/// of value is an error: no schema of this module lets one in.
pub(crate) fn text_or<'v>(v: &'v Value, default: &'v str) -> Result<&'v str, CommandError> {
    match v {
        Value::Null => Ok(default),
        Value::String(s) => Ok(s),
        _ => Err(CommandError::Other(anyhow::anyhow!(
            "a stored crm row holds no text where one belongs"
        ))),
    }
}

/// The settings row as saved, or the defaults while none has been: an empty
/// time zone stays empty. Only for writing the row back.
#[allow(dead_code)] // the pulse (crm-3) and outreach (crm-5) move onto it
pub(crate) async fn stored_settings(
    records: &mut Records<'_>,
) -> Result<OutreachSettings, CommandError> {
    // One row at most: its `key` has one value and is unique.
    let one = Find::all().limit(1);
    let found = records.find_as(OutreachSettings::TYPE, &one).await?.pop();
    let settings = found.transpose().map_err(anyhow::Error::from)?;
    Ok(settings.unwrap_or_default())
}

/// The settings in force: [`stored_settings`] with the site's time zone where
/// the row has none. Read it in the same transaction as the decision it
/// governs.
#[allow(dead_code)]
pub(crate) async fn load_settings(rows: &mut impl Rows) -> Result<OutreachSettings, CommandError> {
    let mut settings = stored_settings(&mut rows.records()).await?;
    if settings.timezone.is_empty() {
        settings.timezone = zone_in(rows.conn()).await?.name().to_owned();
    }
    Ok(settings)
}

/// What the do-not-contact rule reads of a contact.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Line {
    business: Value,
    do_not_contact: Value,
    phone: Value,
}

/// A stored value as text, as `CAST(json_extract(..) AS TEXT)` gives it: an
/// odd value in a row is read, not refused.
fn as_text(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(i32::from(*b).to_string()),
        other => Some(other.to_string()),
    }
}

/// [`crate::said_no::closed`] without SQL. While nobody has said no, no
/// number is closed either and nothing more is read. By `id`, because the
/// order says nothing here and the table's own key saves the sort.
pub(crate) async fn closed(records: &mut Records<'_>) -> Result<Closed, CommandError> {
    let no = Find::all().eq("do_not_contact", true);
    if records.count(Business::TYPE, &no).await? + records.count(Contact::TYPE, &no).await? == 0 {
        return Ok(close(&[]));
    }
    let said_no = |v: &Value| Some(i64::from(*v == true || v.as_f64() == Some(1.0)));
    let mut said: Vec<Said> = Vec::new();
    for mut row in records
        .find(Business::TYPE, &Find::all().order_by("id"))
        .await?
    {
        let b = data(&mut row)?;
        let id = as_text(&row["id"]);
        said.push((id, said_no(&b["do_not_contact"]), as_text(&b["phone"])));
    }
    let every = Find::all().order_by("id");
    for c in typed::<Line>(records, Contact::TYPE, &every).await? {
        said.push((
            as_text(&c.business),
            said_no(&c.do_not_contact),
            as_text(&c.phone),
        ));
    }
    Ok(close(&said))
}

/// Whether the business with this id is closed to contact.
pub(crate) async fn business_said_no(
    records: &mut Records<'_>,
    business: &str,
) -> Result<bool, CommandError> {
    Ok(closed(records).await?.businesses.contains(business))
}

#[cfg(test)]
pub(crate) mod tests {
    //! Each form here answers as the form on a bare connection does, odd and
    //! broken rows included. Goes when the old forms go.
    use super::*;
    use crate::{Crm, Opportunity, outreach, said_no};
    use karb_core::sdk::testkit::TestSite;
    use karb_core::sdk::{
        Autonomy, Command, Ctx, Db, Module, ModuleBuilder, async_trait, json, sqlx,
    };
    use std::sync::{Arc, OnceLock};

    /// The CRM, with its database handle handed to the test.
    struct Handed(Arc<OnceLock<Db>>);

    struct Nothing;

    #[derive(Deserialize, schemars::JsonSchema)]
    pub struct NoInput {}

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

    pub(crate) async fn site() -> (TestSite, Db) {
        let handed = Arc::new(OnceLock::new());
        let site = TestSite::new(vec![Box::new(Handed(handed.clone()))]).await;
        let db = handed.get().unwrap().clone();
        (site, db)
    }

    /// Stores `data` as it is, past the schema and the hooks. What is not
    /// JSON the table's own indexes refuse: they go first, to stand for a
    /// database where the row got in without them.
    pub(crate) async fn put(s: &TestSite, table: &str, id: &str, data: &str) {
        if serde_json::from_str::<Value>(data).is_err() {
            let indexes: Vec<String> = sqlx::query_scalar(
                "SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = ?
                 AND sql LIKE '%json_extract%'",
            )
            .bind(table)
            .fetch_all(s.pool())
            .await
            .unwrap();
            for name in indexes {
                sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
                    .execute(s.pool())
                    .await
                    .unwrap();
            }
        }
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 3, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(s.pool())
        .await
        .unwrap();
    }

    fn sorted(c: Closed) -> (Vec<String>, Vec<bool>) {
        let numbers = ["02188880001", "02188880002", "02188880003", "02188880004"];
        let numbers = numbers.iter().map(|n| c.number(n)).collect();
        let mut businesses: Vec<String> = c.businesses.into_iter().collect();
        businesses.sort();
        (businesses, numbers)
    }

    #[tokio::test]
    async fn who_said_no_is_the_same_with_odd_values_in_the_rows() {
        let (s, db) = site().await;
        let both = async || {
            let mut read = db.read().await.unwrap();
            let old = sorted(said_no::closed(read.conn()).await.unwrap());
            let new = sorted(closed(&mut read.records()).await.unwrap());
            assert_eq!(old, new);
            new
        };
        let (business, contact) = ("crm_crm_business", "crm_crm_contact");
        put(&s, business, "a", r#"{"name":"a","phone":"021-88880001"}"#).await;
        assert_eq!(both().await, (vec![], vec![false; 4]), "nobody said no");
        // The number as a number, the yes as 1, and a contact of no business.
        put(
            &s,
            business,
            "b",
            r#"{"phone":2188880001,"do_not_contact":1}"#,
        )
        .await;
        put(&s, contact, "c0", r#"{"do_not_contact":true}"#).await;
        assert_eq!(both().await.0, ["a", "b"], "one number, two businesses");
        put(
            &s,
            business,
            "c",
            r#"{"phone":null,"do_not_contact":"true"}"#,
        )
        .await;
        put(
            &s,
            business,
            "d",
            r#"{"phone":{"x":[1]},"do_not_contact":false}"#,
        )
        .await;
        let two = r#"{"business":"d","do_not_contact":true,"phone":"۰۲۱۸۸۸۸۰۰۰۲; 02188880003"}"#;
        put(&s, contact, "c1", two).await;
        put(&s, contact, "c2", r#""only a text""#).await;
        put(&s, business, "e", r#"[1]"#).await;
        assert_eq!(
            both().await,
            (
                ["a", "b", "d"].map(str::to_owned).to_vec(),
                vec![true, true, true, false]
            )
        );
    }

    #[tokio::test]
    async fn a_broken_business_or_contact_is_an_error_not_a_yes() {
        for table in ["crm_crm_business", "crm_crm_contact"] {
            for no in [false, true] {
                let (s, db) = site().await;
                put(
                    &s,
                    "crm_crm_business",
                    "a",
                    &json!({"do_not_contact": no}).to_string(),
                )
                .await;
                put(&s, table, "x", "not json").await;
                let mut read = db.read().await.unwrap();
                assert!(said_no::closed(read.conn()).await.is_err(), "{table} {no}");
                assert!(closed(&mut read.records()).await.is_err(), "{table} {no}");
                assert!(business_said_no(&mut read.records(), "a").await.is_err());
            }
        }
    }

    #[tokio::test]
    async fn one_row_and_the_settings_are_the_same() {
        let (s, db) = site().await;
        let old = async |id: &str| {
            let mut read = db.read().await.unwrap();
            outreach::fetch(read.conn(), outreach::SQL_BUSINESS, id).await
        };
        let new = async |id: &str| {
            fetch(
                &mut db.write("t").await.unwrap().records(),
                "crm_business",
                id,
            )
            .await
        };
        put(&s, "crm_crm_business", "a", r#"{"name":"a","score":4}"#).await;
        put(&s, "crm_crm_business", "x", "not json").await;
        let row = new("a").await.unwrap();
        assert_eq!(row, Some((json!({"name": "a", "score": 4}), 3)));
        assert_eq!(row, old("a").await.unwrap());
        assert_eq!(new("gone").await.unwrap(), None);
        assert!(old("x").await.is_err() && new("x").await.is_err());
        let mut read = db.read().await.unwrap();
        assert!(
            fetch_ref(&mut read.records(), Opportunity::TYPE, "a")
                .await
                .is_err()
        );

        // The settings: none yet, then a row without a zone, then a broken one.
        let same = async || {
            let mut read = db.read().await.unwrap();
            let old = crate::load_settings(read.conn()).await.map_err(|_| ());
            let new = load_settings(&mut read).await.map_err(|_| ());
            assert_eq!(old, new);
            new
        };
        assert_eq!(same().await.unwrap().daily_cap, 20);
        let table = "crm_crm_outreach_settings";
        put(
            &s,
            table,
            "s",
            r#"{"key":"site","daily_cap":7,"timezone":""}"#,
        )
        .await;
        let got = same().await.unwrap();
        assert_eq!((got.daily_cap, got.timezone.as_str()), (7, "Asia/Tehran"));
        sqlx::query(
            "UPDATE crm_crm_outreach_settings SET data = '{\"key\":\"site\",\"daily_cap\":\"x\"}'",
        )
        .execute(s.pool())
        .await
        .unwrap();
        assert!(same().await.is_err(), "a row that does not fit is an error");
    }
}
