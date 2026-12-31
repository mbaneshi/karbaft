//! The CRM's message drafts in the kernel inbox. The source only lists the
//! rows the CRM queue already shows and names the same two commands, so
//! there is one state and nothing is settled twice. A draft's body is
//! personal data: it goes into the item's summary and nowhere else.

use crate::OutreachDraft;
use crate::outreach::{APPROVE_PERMISSION, DRAFT_PERMISSION};
use crate::rows::Rows;
use karb_core::sdk::{
    Call, Ctx, Db, Entity, Find, InboxItem, InboxSource, Value, anyhow, async_trait, json,
};

const SOURCE: &str = "crm_outreach_draft";

/// The drafts that wait, oldest first. One with no state is a draft, which no
/// `eq` can say, so the state is read here and a limit comes after it.
async fn drafts(rows: &mut impl Rows) -> anyhow::Result<Vec<Value>> {
    let mut records = rows.records();
    let mut all = records.find(OutreachDraft::TYPE, &Find::all()).await?;
    // Data that is not JSON comes as null: an error, as it was.
    anyhow::ensure!(
        all.iter().all(|row| !row["data"].is_null()),
        "a stored crm row is not JSON"
    );
    all.retain(|row| {
        let state = &row["data"]["state"];
        state.is_null() || state == "draft"
    });
    Ok(all)
}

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
        let mut rows = drafts(&mut read).await?;
        rows.truncate(limit as usize);
        // Each call only for a reader who holds its command's permission: the
        // CRM keeps sending apart from writing and rejecting drafts.
        let may_approve = ctx.actor.can(APPROVE_PERMISSION);
        let may_reject = ctx.actor.can(DRAFT_PERMISSION);
        let mut items = Vec::with_capacity(rows.len());
        for mut row in rows {
            let id = row["id"].as_str().unwrap_or_default().to_owned();
            let version = row["version"].as_i64().unwrap_or_default();
            let created_at = row["created_at"].as_str().unwrap_or_default().to_owned();
            // One unreadable row must not hide the rest; the log names the id only.
            // The page can then be one short of `limit`, and `count` still includes the row.
            let data @ Value::Object(_) = row["data"].take() else {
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
        Ok(u64::try_from(drafts(&mut read).await?.len())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::tests::{put, site};
    use karb_core::sdk::{Actor, ActorKind};

    const TABLE: &str = "crm_crm_outreach_draft";

    #[tokio::test]
    async fn a_draft_without_a_state_waits_and_the_limit_counts_only_the_waiting() {
        let (s, db) = site().await;
        let source = DraftsWaiting { db };
        let reader = Actor {
            sub: "u".into(),
            username: "u".into(),
            perms: ["crm_outreach_draft:read".to_owned()].into(),
            kind: ActorKind::Human,
        };
        let ctx = Ctx::system(reader);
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
        assert_eq!(
            ids(3).await,
            ["c", "d"],
            "a row that is no record takes a place"
        );
        assert_eq!(source.count().await.unwrap(), 4);
        put(&s, TABLE, "h", "not json").await;
        assert!(source.waiting(&ctx, 10).await.is_err());
        assert!(source.count().await.is_err());
    }
}
