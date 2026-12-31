//! The module's own records, read through the kernel's `Records` instead of
//! SQL. A function here takes `&mut Records`, which a `Read` (a preview, a
//! page) and a `Tx` (the decision that is then written) both open.
//!
//! `outreach::fetch` and `fetch_ref`, the same reads on a bare connection,
//! stay until their last caller has moved; crm's last set removes them.

use karb_core::sdk::{CommandError, Find, Records, Value, anyhow};

/// One row's `(data, version)` by id. A row that is not JSON is an error.
pub(crate) async fn record(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let Some(mut row) = records.get(type_, id).await? else {
        return Ok(None);
    };
    let version = row["version"].as_i64().unwrap_or_default();
    let mut data = row["data"].take();
    if data.is_null() {
        // `get` says null for a row it cannot read: ask why.
        let this = Find::all().eq("id", id);
        let why = records.find_as::<Value>(type_, &this).await?.pop();
        data = why
            .transpose()
            .map_err(anyhow::Error::from)?
            .unwrap_or_default();
    }
    Ok(Some((data, version)))
}

/// A row that an `x-ref` guarantees; its absence is an internal error.
pub(crate) async fn record_ref(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<(Value, i64), CommandError> {
    let found = record(records, type_, id).await?;
    let gone = || anyhow::anyhow!("a referenced crm row is missing");
    found.ok_or_else(|| CommandError::Other(gone()))
}

#[cfg(test)]
mod tests {
    //! The new form answers as the old one does. Goes with the old one.
    use super::*;
    use crate::{Crm, outreach};
    use karb_core::sdk::testkit::TestSite;
    use karb_core::sdk::{
        Autonomy, Command, Ctx, Db, Module, ModuleBuilder, async_trait, json, sqlx,
    };
    use std::sync::{Arc, OnceLock};

    /// The CRM, with its database handle handed to the test.
    struct Handed(Arc<OnceLock<Db>>);

    struct Nothing;

    #[derive(serde::Deserialize, schemars::JsonSchema)]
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

    #[tokio::test]
    async fn a_record_reads_as_the_old_fetch_does_broken_and_null_ones_too() {
        let handed = Arc::new(OnceLock::new());
        let s = TestSite::new(vec![Box::new(Handed(handed.clone()))]).await;
        let db = handed.get().unwrap();
        let id = s.create("crm_business", json!({"name": "a"})).await;
        let id = id.unwrap();
        let both = async |id: &str| {
            let text = |r: Result<Option<(Value, i64)>, CommandError>| r.map_err(|e| e.to_string());
            let mut read = db.read().await.unwrap();
            let old = outreach::fetch(read.conn(), outreach::SQL_BUSINESS, id).await;
            let new = record(&mut read.records(), "crm_business", id).await;
            let in_write = {
                let mut tx = db.write("t").await.unwrap();
                record(&mut tx.records(), "crm_business", id).await
            };
            let (old, new) = (text(old), text(new));
            assert_eq!(old, new);
            assert_eq!(new, text(in_write));
            new
        };
        let (data, version) = both(&id).await.unwrap().unwrap();
        assert_eq!((data["name"].as_str(), version), (Some("a"), 1));
        assert_eq!(both("gone").await, Ok(None));
        for (stored, reads) in [("not json", false), ("null", true), ("[1]", true)] {
            sqlx::query("UPDATE crm_crm_business SET data = ? WHERE id = ?")
                .bind(stored)
                .bind(&id)
                .execute(s.pool())
                .await
                .unwrap();
            assert_eq!(both(&id).await.is_ok(), reads, "{stored}");
        }
        let mut read = db.read().await.unwrap();
        let gone = record_ref(&mut read.records(), "crm_business", "gone").await;
        assert!(gone.is_err());
    }
}
