//! `crm.referral.ask` (S6, on a subscription since ADR 0049): a won deal
//! (stage `won` or `onboarding`) gets one referral ask `referral_after_days`
//! after it closed (`won_at`, else the row's `updated_at`), from the
//! referral asset, on the channel and contact of its latest decided
//! outreach. It never sends: the ask is a draft that waits for the founder.
//!
//! The kernel runs the command once for every committed create or update of
//! an opportunity. A deal that is not won, or already asked, ends there. A
//! won deal whose wait has not passed gets a run-once job at the due time.
//! One that is due but cannot be asked yet (the pulse or the referral asset
//! is off, a draft is still open, the asset is missing) is tried again a day
//! later, for [`RETRY_DAYS`] days past the due time. `referral_asked_at` is
//! set with the draft as a fast filter; the referral draft itself (any
//! state) is the record that keeps each opportunity to one ask.

use crate::outreach::{SQL_OPPORTUNITY, TS, no_visitors, other};
use crate::pulse::{
    Kind, RowErr, UNREADABLE, draft_one, refused_write, row, row_opt, savepoint, settle,
};
use crate::{Opportunity, OutreachSettings, load_settings};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, Lane, Once, SubscriptionDecl, Tx,
    Value, async_trait, at, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// How long past the due time a deal that cannot be asked is tried again.
const RETRY_DAYS: i64 = 30;
const PERMS: &[&str] = &["crm:system"];

/// The two events of an opportunity that can make a deal won: a stage set by
/// `crm.opportunity.mark_won` or by hand, and a record created already won.
pub(crate) const SUBSCRIPTIONS: [SubscriptionDecl; 2] = [
    SubscriptionDecl {
        name: "crm.referral.updated",
        event: "crm_opportunity.updated",
        command: ReferralAsk::NAME,
        delay: std::time::Duration::ZERO,
        perms: PERMS,
    },
    SubscriptionDecl {
        name: "crm.referral.created",
        event: "crm_opportunity.created",
        command: ReferralAsk::NAME,
        delay: std::time::Duration::ZERO,
        perms: PERMS,
    },
];

/// What a subscription hands its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReferralAskInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

pub struct ReferralAsk {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ReferralAsk {
    const NAME: &'static str = "crm.referral.ask";
    const DESCRIPTION: &'static str = "System only: drafts the one referral ask of a won sales opportunity once the wait after closing has passed (never sends; the draft waits for the founder's approval), or schedules itself for when it is due. While the pulse or the referral message is off in the outreach settings it drafts nothing and looks again a day later.";
    const PERMISSION: &'static str = "crm:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ReferralAskInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ReferralAskInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let done = |code: &str| Ok(json!({ "asked": false, "skipped": code }));
        let id = input.entity_id.as_str();
        if input.entity_type != Opportunity::TYPE {
            return done("not_an_opportunity");
        }
        let now = ctx.clock.now();
        let mut tx = self.db.write(Self::NAME).await?;
        let settings = load_settings(tx.conn()).await?;
        let opp = match row_opt(tx.conn(), SQL_OPPORTUNITY, id).await {
            Ok(Some((opp, _))) => opp,
            Ok(None) | Err(RowErr::Skip(_)) => return done(UNREADABLE),
            Err(RowErr::Fail(e)) => return Err(e),
        };
        if !crate::CUSTOMER_STAGES.contains(&opp["stage"].as_str().unwrap_or("")) {
            return done("not_won");
        }
        if !opp["referral_asked_at"].as_str().unwrap_or("").is_empty() {
            return done("asked");
        }
        // The close time, else the row's last change (a stage set by hand).
        let clock = match opp["won_at"].as_str().map(str::trim) {
            Some(w) if !w.is_empty() => w.to_owned(),
            _ => {
                let (updated_at,): (String,) =
                    sqlx::query_as("SELECT updated_at FROM crm_crm_opportunity WHERE id = ?")
                        .bind(id)
                        .fetch_one(tx.conn())
                        .await
                        .map_err(other)?;
                updated_at
            }
        };
        let Ok(closed) = clock.parse::<DateTime<Utc>>() else {
            return done("unreadable_date");
        };
        let due = closed + Duration::days(i64::from(settings.referral_after_days.max(1)));
        // A job runs within a millisecond of its time: that is due.
        if due > now + Duration::seconds(1) {
            again(&mut tx, ctx, &input, due).await?;
            tx.commit().await?;
            return Ok(json!({ "asked": false, "scheduled": due.format(TS).to_string() }));
        }
        let code = if !settings.pulse_enabled || settings.referral_asset_tag.trim().is_empty() {
            "off".to_owned()
        } else {
            savepoint(&mut tx).await?;
            let asked = ask(&mut tx, ctx, &settings, now, id).await;
            match settle(&mut tx, asked).await? {
                Ok(()) => {
                    tx.commit().await?;
                    return Ok(json!({ "asked": true }));
                }
                Err(code) => code,
            }
        };
        // The draft is the record: this deal is never asked again.
        if code == "already_asked" || now >= due + Duration::days(RETRY_DAYS) {
            return done(&code);
        }
        again(&mut tx, ctx, &input, now + Duration::days(1)).await?;
        tx.commit().await?;
        Ok(json!({ "asked": false, "skipped": code, "retry": true }))
    }
}

/// The draft, then `referral_asked_at` stamped.
async fn ask(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    id: &str,
) -> Result<(), RowErr> {
    draft_one(tx, ctx, settings, id, Kind::Referral).await?;
    let (mut opp, version) = row(tx.conn(), SQL_OPPORTUNITY, id).await?;
    opp["referral_asked_at"] = json!(now.format(TS).to_string());
    tx.update(ctx, Opportunity::TYPE, id, opp, version)
        .await
        .map_err(refused_write)?;
    Ok(())
}

/// Runs this command again for the same opportunity at `when`. The key holds
/// the opportunity's id and the day of `when`, so however many events a deal
/// gets, it has at most one waiting job per day, and a run that needs a
/// later day can ask for one while it is itself the running job.
async fn again(
    tx: &mut Tx,
    ctx: &Ctx,
    input: &ReferralAskInput,
    when: DateTime<Utc>,
) -> Result<(), CommandError> {
    let key = format!(
        "referral:{}:d{}",
        input.entity_id,
        when.timestamp().div_euclid(86_400)
    );
    let job = json!({ "entity_type": input.entity_type, "entity_id": input.entity_id,
                      "event": input.event, "at": input.at });
    at(
        tx.conn(),
        ctx,
        "crm",
        Once {
            key: &key,
            command: ReferralAsk::NAME,
            input: &job,
            perms: PERMS,
            at: when,
            lane: Lane::Default,
            attempts: 5,
        },
    )
    .await
    .map_err(other)?;
    // The module's own event for the write (K1): names only.
    tx.audit(
        ctx,
        Audit {
            entity_type: Opportunity::TYPE,
            entity_id: &input.entity_id,
            event: "crm_opportunity.referral_waits",
            changed: &[],
        },
    )
    .await?;
    Ok(())
}
