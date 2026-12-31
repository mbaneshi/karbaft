//! The CRM's message drafts in the kernel inbox. The source only lists the
//! rows the CRM queue already shows and names the same two commands, so
//! there is one state and nothing is settled twice. A draft's body is
//! personal data: it goes into the item's summary and nowhere else.

use crate::outreach::{APPROVE_PERMISSION, DRAFT_PERMISSION};
use karb_core::sdk::{
    Call, Ctx, Db, InboxItem, InboxSource, Value, anyhow, async_trait, json, sqlx,
};

const SOURCE: &str = "crm_outreach_draft";

pub struct DraftsWaiting {
    pub db: Db,
}

#[async_trait]
impl InboxSource for DraftsWaiting {
    fn name(&self) -> &'static str {
        SOURCE
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        if !ctx.actor.can("crm_outreach_draft:read") {
            return Ok(Vec::new());
        }
        let mut read = self.db.read().await?;
        let rows: Vec<(String, String, i64, String)> = sqlx::query_as(
            "SELECT id, data, version, created_at FROM crm_crm_outreach_draft
             WHERE COALESCE(json_extract(data, '$.state'), 'draft') = 'draft'
             ORDER BY created_at, id LIMIT ?",
        )
        .bind(i64::from(limit))
        .fetch_all(read.conn())
        .await?;
        // Each call only for a reader who holds its command's permission: the
        // CRM keeps sending apart from writing and rejecting drafts.
        let may_approve = ctx.actor.can(APPROVE_PERMISSION);
        let may_reject = ctx.actor.can(DRAFT_PERMISSION);
        let mut items = Vec::with_capacity(rows.len());
        for (id, data, version, created_at) in rows {
            // One unreadable row must not hide the rest; the log names the id only.
            // The page can then be one short of `limit`, and `count` still includes the row.
            let Ok(data @ Value::Object(_)) = serde_json::from_str::<Value>(&data) else {
                tracing::warn!(draft = %id, "crm draft could not be read for the inbox");
                continue;
            };
            items.push(InboxItem {
                source: SOURCE,
                summary: data["body"].as_str().unwrap_or_default().to_owned(),
                created_at,
                expires_at: None,
                href: "/crm/queue",
                approve: may_approve.then(|| Call {
                    command: "crm.outreach.approve".to_owned(),
                    input: json!({"id": id, "version": version}),
                }),
                reject: may_reject.then(|| Call {
                    command: "crm.outreach.reject".to_owned(),
                    input: json!({"id": id, "reason": ""}),
                }),
                detail: json!({
                    "channel": data["channel"],
                    "asset_tag": data["asset_tag"],
                    "reason": data["reason"],
                }),
                id,
            });
        }
        Ok(items)
    }

    async fn count(&self) -> anyhow::Result<u64> {
        let mut read = self.db.read().await?;
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM crm_crm_outreach_draft
             WHERE COALESCE(json_extract(data, '$.state'), 'draft') = 'draft'",
        )
        .fetch_one(read.conn())
        .await?;
        Ok(u64::try_from(n)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::tests::{put, site};
    use karb_core::sdk::Actor;

    const TABLE: &str = "crm_crm_outreach_draft";

    #[tokio::test]
    async fn a_draft_without_a_state_waits_and_the_limit_counts_only_the_waiting() {
        let (s, db) = site().await;
        let source = DraftsWaiting { db };
        let ctx = Ctx::system(Actor::system());
        let ids = async |limit: u32| {
            let items = source.waiting(&ctx, limit).await.unwrap();
            items.into_iter().map(|i| i.id).collect::<Vec<_>>()
        };
        put(&s, TABLE, "a", r#"{"state":"sent","body":"x"}"#).await;
        put(&s, TABLE, "b", r#"{"state":"rejected"}"#).await;
        put(&s, TABLE, "c", r#"{"body":"x"}"#).await;
        put(&s, TABLE, "d", r#"{"state":null}"#).await;
        put(&s, TABLE, "e", r#""only a text""#).await;
        put(&s, TABLE, "f", r#"{"state":"draft"}"#).await;
        put(&s, TABLE, "g", r#"{"state":7}"#).await;
        assert_eq!(ids(10).await, ["c", "d", "f"]);
        assert_eq!(ids(2).await, ["c", "d"]);
        assert_eq!(ids(3).await, ["c", "d"], "a row that is no record takes a place");
        assert_eq!(source.count().await.unwrap(), 4);
        put(&s, TABLE, "h", "not json").await;
        assert!(source.waiting(&ctx, 10).await.is_err());
        assert!(source.count().await.is_err());
    }
}
