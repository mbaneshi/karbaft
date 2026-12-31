//! The CRM's message drafts in the kernel inbox. The source only lists the
//! rows the CRM queue already shows and names the same two commands, so
//! there is one state and nothing is settled twice. A draft's body is
//! personal data: it goes into the item's summary and nowhere else.

use crate::notice::{Held, held};
use crate::outreach::{APPROVE_PERMISSION, DRAFT_PERMISSION};
use crate::sql::drafts_waiting;
use karb_core::sdk::jalali::persian_digits;
use karb_core::sdk::{Call, Ctx, Db, InboxItem, InboxSource, Value, anyhow, async_trait, json};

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
        let rows = drafts_waiting::oldest(&mut read, limit).await?;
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
        Ok(u64::try_from(drafts_waiting::count(&mut read).await?)?)
    }
}

/// No message goes out because a stored business or contact can't be read, a
/// "no" among it perhaps: notices wait, and a single message, an answer or a
/// follow-up is refused. One item while it is so, whether a notice waits or
/// not; the screen it opens names the rows and is the way out.
pub struct NothingGoesOut {
    pub db: Db,
}

impl NothingGoesOut {
    async fn now(&self) -> anyhow::Result<Option<Held>> {
        Ok(held(self.db.read().await?.conn()).await?)
    }
}

#[async_trait]
impl InboxSource for NothingGoesOut {
    fn name(&self) -> &'static str {
        "crm_unreadable_no"
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        if limit == 0 || !ctx.actor.can(APPROVE_PERMISSION) {
            return Ok(Vec::new());
        }
        let Some(held) = self.now().await? else {
            return Ok(Vec::new());
        };
        let mut summary = "پرونده‌ای خوانده نمی‌شود و شاید در آن نوشته باشد «تماس نگیرید». \
                           تا درست نشود، به هیچ مشتری‌ای پیام نمی‌رود."
            .to_owned();
        if held.waiting > 0 {
            let waiting = persian_digits(&held.waiting.to_string());
            summary += &format!(" {waiting} پیام منتظر است.");
        }
        // Since when a message waits, else since the oldest of these rows.
        let since = held.since.as_ref().unwrap_or(&held.rows[0].created_at);
        Ok(vec![InboxItem {
            source: self.name(),
            id: "unreadable".to_owned(),
            summary,
            created_at: since.clone(),
            expires_at: None,
            href: "/crm/notice",
            approve: None,
            reject: None,
            detail: json!({ "held": held }),
        }])
    }

    async fn count(&self) -> anyhow::Result<u64> {
        Ok(u64::from(self.now().await?.is_some()))
    }
}
