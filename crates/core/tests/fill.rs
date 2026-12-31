//! `Entity::fill`: what the program puts in a record before it is written.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{
    CommandError, Ctx, Entity, Module, ModuleBuilder, RecordHook, Value, json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

    async fn fill(
        _: &mut RecordHook<'_>,
        _: &Ctx,
        before: Option<&Value>,
        data: &mut Value,
    ) -> anyhow::Result<()> {
        let text = data["text"].as_str().unwrap_or_default();
        anyhow::ensure!(text != "no", "refused");
        // An update counts what it replaces too.
        let was = before.and_then(|b| b["length"].as_u64()).unwrap_or(0);
        data["length"] = json!(text.chars().count() as u64 + was);
        Ok(())
    }
}

struct Cards;

impl Module for Cards {
    fn manifest(&self) -> &'static str {
        "id = \"card\"\nversion = \"0.1.0\"\nlabel = \"card\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Card>();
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
