//! The CRM's message drafts in the kernel inbox. The source only lists the
//! rows the CRM queue already shows and names the same two commands, so
//! there is one state and nothing is settled twice. A draft's body is
//! personal data: it goes into the item's summary and nowhere else.

use crate::OutreachDraft;
use crate::outreach::{APPROVE_PERMISSION, DRAFT_PERMISSION};
use karb_core::sdk::{
    Call, Ctx, Db, Entity, Find, InboxItem, InboxSource, Records, Value, anyhow, async_trait, json,
};

const SOURCE: &str = "crm_outreach_draft";

/// The drafts that wait, oldest first. One with no state is a draft, which no
/// `eq` can say, so the state is read here and a limit comes after it.
async fn drafts(records: &mut Records<'_>) -> anyhow::Result<Vec<Value>> {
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
        let mut rows = drafts(&mut read.records()).await?;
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
        Ok(u64::try_from(drafts(&mut read.records()).await?.len())?)
    }
}
