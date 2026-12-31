//! An offer the client's side opened and has not answered: when its page was
//! first opened, whether one reminder SMS is still right, and the command that
//! sends it once, on a person's word. Only the time of the first opening is
//! kept, nothing about who opened it.

use crate::offer::may_offer;
use crate::outreach::{activity, other};
use crate::rows;
use crate::said_no::{UNREADABLE, closed, unreadable};
use crate::{Activity, Business, Contact, Opportunity, OutreachDraft, direct};
use chrono::{DateTime, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Column, Command, CommandError, Ctx, Db, Entity, FieldErrors, Find,
    Read, Records, SideTable, SqliteConnection, Tx, Value, anyhow, async_trait, json,
    normalize_ir_mobile, sqlx, zone_in,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// The reminder's text. No link and no name: the client has both already.
pub const NUDGE_TEXT: &str =
    "سلام. پیشنهادی که برایتان فرستادیم هنوز باز است. اگر پرسشی دارید، با ما تماس بگیرید.";

pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_offer_seen (
        offer INTEGER PRIMARY KEY,
        opened_at TEXT NOT NULL,
        nudged_at TEXT
    );";

/// When an offer's page was first opened, and when it was reminded.
/// [`SETUP`] makes the table first.
pub(crate) fn seen_table() -> SideTable {
    SideTable::new("crm_offer_seen")
        .key("offer", Column::Number)
        .required("opened_at", Column::Moment)
        .optional("nudged_at", Column::Moment)
        .kept_for_ever(
            "until its offer goes: an offer is no record, so its deal's hook removes both",
        )
}

/// Whom a reminder would go to.
pub struct Nudge {
    pub phone: String,
    pub business: String,
    pub opportunity: String,
    /// The last day the offer is open (`YYYY-MM-DD`).
    pub valid_until: String,
}

/// The offers whose page was opened and that no reminder has gone out for
/// yet: id and the time of the first opening (as stored), oldest first. The
/// server asks this to decide which ones to look at; `nudge_target` decides
/// whether one is still right. Only reads.
pub async fn unreminded_offers(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(i64, String)>> {
    sqlx::query_as(
        "SELECT offer, opened_at FROM crm_offer_seen
             WHERE nudged_at IS NULL ORDER BY opened_at, offer",
    )
    .fetch_all(conn)
    .await
}

/// Three steps, because the offers and the do-not-contact rule are still asked
/// on the connection, and the deal, its drafts and its people are records.
macro_rules! nudge_target {
    ($($(#[$doc:meta])* $vis:vis $name:ident on $side:ty;)+) => {$(
        $(#[$doc])*
        $vis async fn $name(
            side: &mut $side,
            id: i64,
            now: DateTime<Utc>,
        ) -> Result<Result<Nudge, &'static str>, CommandError> {
            // Before "stale": the offer waits, it is not over.
            if !unreadable(side.conn()).await?.is_empty() {
                return Ok(Err(UNREADABLE));
            }
            let Some(offer) = open_offer(side.conn(), id, now).await? else {
                return Ok(Err("stale"));
            };
            let nudge = match unanswered(&mut side.records(), offer).await? {
                Ok(nudge) => nudge,
                Err(code) => return Ok(Err(code)),
            };
            if closed(side.conn()).await?.number(&nudge.phone) {
                return Ok(Err("do_not_contact"));
            }
            Ok(Ok(nudge))
        }
    )+};
}

nudge_target! {
    /// Whether offer `id` still waits for an answer and may be reminded at `now`:
    /// ready and in date, recorded as sent, its page opened after that, no press,
    /// no reply, the deal not moved on, no follow-up draft waiting on it, never
    /// reminded, and a mobile nobody said no on. `Err` holds the code of what is
    /// not so.
    pub nudge_target on Read;
    /// [`nudge_target`] in the write that then sends.
    target_in_write on Tx;
}

/// A sent offer that was opened and not answered.
struct Open {
    opportunity: String,
    business: String,
    valid_until: String,
    sent_at: String,
}

/// Offer `id` as the offers' own tables have it: ready, in date, sent, its
/// page opened, no press, never reminded.
async fn open_offer(
    conn: &mut SqliteConnection,
    id: i64,
    now: DateTime<Utc>,
) -> Result<Option<Open>, CommandError> {
    let today = now
        .with_timezone(&zone_in(conn).await?)
        .date_naive()
        .to_string();
    type Found = (String, String, String, String, Option<String>);
    let found: Option<Found> = sqlx::query_as(
        "SELECT o.opportunity_id, o.business_id, o.valid_until, o.sent_at, s.nudged_at
         FROM crm_offer o JOIN crm_offer_seen s ON s.offer = o.id
         WHERE o.id = ? AND o.state = 'ready' AND o.valid_until >= ?
           AND o.sent_at IS NOT NULL AND o.interested_at IS NULL",
    )
    .bind(id)
    .bind(&today)
    .fetch_optional(&mut *conn)
    .await
    .map_err(other)?;
    let Some((opportunity, business, valid_until, sent_at, None)) = found else {
        return Ok(None);
    };
    let may = may_offer(conn, &opportunity).await.map_err(other)?;
    Ok(may.then_some(Open {
        opportunity,
        business,
        valid_until,
        sent_at,
    }))
}

/// Whom to remind, unless the deal has moved on, somebody answered, a draft
/// waits on it or there is no mobile.
async fn unanswered(
    records: &mut Records<'_>,
    offer: Open,
) -> Result<Result<Nudge, &'static str>, CommandError> {
    let Open {
        opportunity,
        business,
        valid_until,
        sent_at,
    } = offer;
    let Some((deal, _)) = rows::record(records, Opportunity::TYPE, &opportunity).await? else {
        return Ok(Err("stale"));
    };
    // Sending the offer leaves the deal at `proposal`; a deal anywhere else
    // was moved by a person who knows more than this rule.
    if deal["stage"] != "proposal" {
        return Ok(Err("stale"));
    }
    let of_deal = Find::all().eq("opportunity", opportunity.as_str());
    let since = of_deal.clone().ge("occurred_at", sent_at);
    for kind in ["reply", "meeting"] {
        let answered = since.clone().eq("kind", kind);
        if records.count(Activity::TYPE, &answered).await? > 0 {
            return Ok(Err("stale"));
        }
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Draft {
        state: Value,
    }
    let drafts = rows::typed::<Draft>(records, OutreachDraft::TYPE, &of_deal).await?;
    // A draft without a state is a `draft`.
    let waits = |d: &Draft| d.state.is_null() || d.state == "draft" || d.state == "approved";
    if drafts.iter().any(waits) {
        return Ok(Err("draft_waiting"));
    }
    let Some((biz, _)) = rows::record(records, Business::TYPE, &business).await? else {
        return Ok(Err("stale"));
    };
    let Some(phone) = mobile_of(records, &business, &biz).await? else {
        return Ok(Err("needs_mobile"));
    };
    Ok(Ok(Nudge {
        phone,
        business: biz["name"].as_str().unwrap_or("").to_owned(),
        opportunity,
        valid_until,
    }))
}

/// The business's own mobile, else the mobile of its one contact who has
/// one. Two contacts with mobiles: nobody is guessed.
async fn mobile_of(
    records: &mut Records<'_>,
    id: &str,
    business: &Value,
) -> Result<Option<String>, CommandError> {
    if let Some(m) = business["phone"].as_str().and_then(normalize_ir_mobile) {
        return Ok(Some(m));
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Line {
        phone: Value,
    }
    let of_business = Find::all().eq("business", id);
    let mut mobiles = Vec::new();
    for contact in rows::typed::<Line>(records, Contact::TYPE, &of_business).await? {
        mobiles.extend(normalize_ir_mobile(rows::text_or(&contact.phone, "")?));
    }
    let mut mobiles = mobiles.into_iter();
    Ok(match (mobiles.next(), mobiles.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    })
}

fn refuse(code: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, "nothing was sent".to_owned()))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenedInput {
    pub token: String,
}

/// Records the first opening of a sent offer's page, once.
pub struct Opened {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Opened {
    const NAME: &'static str = "crm.offer.opened";
    const DESCRIPTION: &'static str = "System only: records when the page of a sent offer was first opened. Nothing about who opened it is kept.";
    const PERMISSION: &'static str = "crm:offer_open";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = OpenedInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: OpenedInput) -> Result<Value, CommandError> {
        let nothing = json!({"recorded": false});
        let mut tx = self.db.write(Self::NAME).await?;
        let offer: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM crm_offer
             WHERE token = ? AND state = 'ready' AND sent_at IS NOT NULL",
        )
        .bind(&input.token)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((id,)) = offer else {
            return Ok(nothing);
        };
        let added =
            sqlx::query("INSERT OR IGNORE INTO crm_offer_seen (offer, opened_at) VALUES (?, ?)")
                .bind(id)
                .bind(to_db(ctx.clock.now()))
                .execute(tx.conn())
                .await
                .map_err(other)?
                .rows_affected();
        if added == 0 {
            return Ok(nothing);
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "crm_offer",
                entity_id: &id.to_string(),
                event: "crm_offer.opened",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"recorded": true}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NudgeInput {
    /// The offer to remind about.
    pub id: i64,
    /// The message; only [`NUDGE_TEXT`] is sent.
    pub body: String,
}

pub struct SendNudge {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for SendNudge {
    const NAME: &'static str = "crm.offer.nudge";
    const DESCRIPTION: &'static str = "Send one reminder SMS about a sent offer whose page was opened and that nobody answered, once. Refused when it was answered, closed, already reminded, a follow-up draft waits on the deal, or the outreach rules hold it back.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = NudgeInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: NudgeInput) -> Result<Value, CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: format!("only a person may run {}", Self::NAME),
            });
        }
        if input.body != NUDGE_TEXT {
            return Err(refuse("body"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let now = ctx.clock.now();
        let target = target_in_write(&mut tx, input.id, now)
            .await?
            .map_err(refuse)?;
        if let Err(code) =
            direct::send_sms(tx.conn(), ctx, "crm", &target.phone, &input.body).await?
        {
            return Err(refuse(code));
        }
        let this = Find::all().eq("offer", input.id);
        let sent = [("nudged_at", json!(to_db(now)))];
        if tx.set_rows(&seen_table(), &this, &sent).await? != 1 {
            return Err(other(anyhow::anyhow!(
                "offer {}: no opening to mark",
                input.id
            )));
        }
        activity(
            &mut tx,
            ctx,
            &target.opportunity,
            "note",
            "پیامک یادآوری پیشنهاد فرستاده شد",
            "",
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"queued": true}))
    }

    async fn dry_run(&self, ctx: &Ctx, input: NudgeInput) -> Result<Option<Value>, CommandError> {
        if input.body != NUDGE_TEXT {
            return Err(refuse("body"));
        }
        let mut read = self.db.read().await?;
        let now = ctx.clock.now();
        let target = nudge_target(&mut read, input.id, now)
            .await?
            .map_err(refuse)?;
        let mut preview = json!({
            "before": { "reminded": false },
            "after": { "reminded": true },
            "sms": { "characters": input.body.chars().count() },
        });
        if ctx.actor.kind == ActorKind::Human {
            preview["sms"]["to"] = json!(target.business);
        }
        match direct::check_sms(read.conn(), now, &target.phone, &input.body).await? {
            Ok(text) => preview["sms"]["characters"] = json!(text.chars().count()),
            Err(code) => preview["held"] = json!(code),
        }
        Ok(Some(preview))
    }
}

/// The record goes when its offer's deal or business goes.
pub(crate) async fn forget_deal(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query(
        "DELETE FROM crm_offer_seen WHERE offer IN
         (SELECT id FROM crm_offer WHERE opportunity_id = ?)",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn forget_business(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query(
        "DELETE FROM crm_offer_seen WHERE offer IN
         (SELECT id FROM crm_offer WHERE business_id = ?)",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}
