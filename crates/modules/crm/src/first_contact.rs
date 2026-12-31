//! The first contact a person makes. The program prepares a text from what is
//! on the record and, when the person says they sent it, writes that down.
//! It sends nothing: no provider, no queue, no draft, no second message.
//!
//! The texts are data: a `message` asset tagged `first-<trade>` (the
//! business's category with `-` for spaces) or `first-general`, and, if the
//! owner lists one, a `landing` asset tagged `sample-<trade>` whose text is
//! the sample's address. A line naming `{finding}` or `{sample}` is left out
//! when there is nothing to put in it.

use crate::assess::choose;
use crate::outreach::activity;
use crate::payments::person;
use crate::prospect::current_sentence;
use crate::rows;
use crate::said_no::business_said_no;
use crate::{Activity, Business, GrowthAsset, NextStep, Opportunity, Verification};
use chrono::{DateTime, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Find, Records, SqliteConnection, Value,
    anyhow, async_trait, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// Room for the header line inside an activity's summary.
const MAX_TEXT: usize = 1800;

/// Where a text names the sender and the person has not yet written it in.
pub const SENDER_BLANK: &str = "[نام شما]";

/// The kinds of activity that are a contact.
const CONTACT: [&str; 5] = ["outreach_sent", "message", "call", "meeting", "reply"];

/// Whether any deal of the business has a contact logged.
async fn contacted(records: &mut Records<'_>, business: &str) -> Result<bool, CommandError> {
    let theirs = Find::all().eq("business", business);
    for deal in records.find(Opportunity::TYPE, &theirs).await? {
        let logged = Find::all().eq("opportunity", deal["id"].as_str().unwrap_or(""));
        for activity in records.find(Activity::TYPE, &logged).await? {
            let kind = activity["data"]["kind"].as_str();
            if kind.is_some_and(|k| CONTACT.contains(&k)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Why this deal gets no box, before its contacts are looked at. A "no" comes
/// first.
async fn closed_to_contact(
    conn: &mut SqliteConnection,
    deal: &Value,
    business: &str,
    biz: &Value,
) -> Result<Option<&'static str>, CommandError> {
    if let Some(no) = business_said_no(conn, business).await? {
        return Ok(Some(no));
    }
    if biz["verification"] == json!(Verification::Rejected) || deal["stage"] == "lost" {
        return Ok(Some("business_rejected"));
    }
    Ok(None)
}

/// Asked only where [`closed_to_contact`] says nothing.
async fn contacted_or_no_step(
    records: &mut Records<'_>,
    deal: &Value,
    business: &str,
) -> Result<Option<&'static str>, CommandError> {
    if contacted(records, business).await? {
        return Ok(Some("already_contacted"));
    }
    let step = deal["next_step"].as_str().unwrap_or("none");
    if step == "none" || deal["next_step"] == json!(NextStep::NotSuitable) {
        return Ok(Some("step_not_chosen"));
    }
    Ok(None)
}

/// The text of the newest asset of `kind` with this tag that is not retired.
async fn asset(
    records: &mut Records<'_>,
    kind: &'static str,
    tag: &str,
) -> Result<Option<String>, CommandError> {
    let newest = Find::all()
        .eq("tag", tag)
        .eq("kind", kind)
        .ne("status", "retired")
        .descending()
        .limit(1);
    let Some(mut row) = records.find(GrowthAsset::TYPE, &newest).await?.pop() else {
        return Ok(None);
    };
    let data = rows::data(&mut row)?;
    let body = match &data["body"] {
        listed @ (Value::Object(_) | Value::Array(_)) => listed.to_string(),
        body => rows::text_or(body, "")?.to_owned(),
    };
    Ok(Some(body).filter(|b| !b.trim().is_empty()))
}

/// "dental clinic" → "dental-clinic"; `None` for a category no tag can hold.
fn trade_slug(category: &str) -> Option<String> {
    let slug = category
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase();
    let fits = !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    fits.then_some(slug)
}

/// The template with its names filled in; a line whose finding or sample is
/// missing is dropped. Names go in last, so they can never fill anything.
fn fill(template: &str, business: &str, finding: Option<&str>, sample: Option<&str>) -> String {
    template
        .lines()
        .filter(|line| !(finding.is_none() && line.contains("{finding}")))
        .filter(|line| !(sample.is_none() && line.contains("{sample}")))
        .map(|line| {
            line.replace("{sender}", SENDER_BLANK)
                .replace("{finding}", finding.unwrap_or(""))
                .replace("{sample}", sample.unwrap_or(""))
                .replace("{business}", business)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The deal, its business id and the business.
async fn read(
    records: &mut Records<'_>,
    opportunity: &str,
) -> Result<(Value, i64, String, Value), CommandError> {
    let (deal, version) = rows::record(records, Opportunity::TYPE, opportunity)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let business = deal["business"].as_str().unwrap_or("").to_owned();
    let (biz, _) = rows::record(records, Business::TYPE, &business)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    Ok((deal, version, business, biz))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PrepareInput {
    pub opportunity: String,
}

pub struct Prepare {
    pub db: Db,
}

#[async_trait]
impl Command for Prepare {
    const NAME: &'static str = "crm.first_contact.prepare";
    const DESCRIPTION: &'static str = "Read only: the first message a person could send this sales opportunity's business, filled from its record, or the reason there is none. Sends and writes nothing.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PrepareInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PrepareInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut snapshot = self.db.read().await?;
        let (deal, _, business, biz) = read(&mut snapshot.records(), &input.opportunity).await?;
        let mut closed = closed_to_contact(snapshot.conn(), &deal, &business, &biz).await?;
        if closed.is_none() {
            closed = contacted_or_no_step(&mut snapshot.records(), &deal, &business).await?;
        }
        if let Some(code) = closed {
            return Ok(json!({"refused": code}));
        }
        let trade = trade_slug(biz["category"].as_str().unwrap_or(""));
        let mut template = None;
        if let Some(t) = &trade {
            template = asset(&mut snapshot.records(), "message", &format!("first-{t}")).await?;
        }
        if template.is_none() {
            template = asset(&mut snapshot.records(), "message", "first-general").await?;
        }
        let Some(template) = template else {
            return Ok(json!({"refused": "no_text"}));
        };
        let sample = match &trade {
            Some(t) => asset(&mut snapshot.records(), "landing", &format!("sample-{t}")).await?,
            None => None,
        };
        let website = biz["website"].as_str().unwrap_or("");
        let finding =
            current_sentence(&mut snapshot.records(), &business, website, ctx.clock.now()).await?;
        let text = fill(
            &template,
            biz["name"].as_str().unwrap_or(""),
            finding,
            sample.as_deref().map(str::trim),
        );
        Ok(json!({"text": text}))
    }
}

/// How the person sent it.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContactWay {
    Phone,
    Bale,
    Sms,
    InPerson,
}

impl ContactWay {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Phone => "تلفنی",
            Self::Bale => "با بله",
            Self::Sms => "با پیامک",
            Self::InPerson => "حضوری",
        }
    }

    /// The activity it is logged as.
    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Phone => "call",
            Self::InPerson => "meeting",
            Self::Bale | Self::Sms => "message",
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SentInput {
    pub opportunity: String,
    pub way: ContactWay,
    /// The exact words sent or said.
    pub text: String,
    /// When to follow up: an RFC 3339 time in the future.
    pub follow_up: String,
}

pub struct Sent {
    pub db: Db,
}

#[async_trait]
impl Command for Sent {
    const NAME: &'static str = "crm.first_contact.sent";
    const DESCRIPTION: &'static str = "A person records that they made the first contact themselves: who, when, which way and the exact text, with the day to follow up. It sends nothing.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SentInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SentInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let text = input.text.trim();
        if text.is_empty() || text.chars().count() > MAX_TEXT {
            return Ok(json!({"refused": "text_missing_or_long"}));
        }
        if text.contains(SENDER_BLANK) {
            return Ok(json!({"refused": "sender_missing"}));
        }
        let Ok(at) = DateTime::parse_from_rfc3339(input.follow_up.trim()) else {
            return Ok(json!({"refused": "date_invalid"}));
        };
        if at.with_timezone(&Utc) <= ctx.clock.now() {
            return Ok(json!({"refused": "date_in_past"}));
        }
        let next = to_db(at.with_timezone(&Utc));
        let mut tx = self.db.write(Self::NAME).await?;
        let (deal, _, business, biz) = read(&mut tx.records(), &input.opportunity).await?;
        let mut closed = closed_to_contact(tx.conn(), &deal, &business, &biz).await?;
        if closed.is_none() {
            closed = contacted_or_no_step(&mut tx.records(), &deal, &business).await?;
        }
        if let Some(code) = closed {
            return Ok(json!({"refused": code}));
        }
        let summary = format!("{}، توسط {}\n{text}", input.way.label(), ctx.actor.username);
        activity(
            &mut tx,
            ctx,
            &input.opportunity,
            input.way.kind(),
            &summary,
            "",
            Some(&next),
        )
        .await?;
        // Contact was made: the deal moves forward, never back.
        let mut also = vec![("next_follow_up", json!(next))];
        if matches!(
            deal["stage"].as_str(),
            Some("discovered" | "qualified" | "demo_prepared" | "ready_for_contact")
        ) {
            also.push(("stage", json!("contacted")));
        }
        choose(
            &mut tx,
            ctx,
            &input.opportunity,
            NextStep::FollowUp,
            "",
            &also,
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"next_follow_up": next}))
    }
}

/// The same texts `sites/first-contact/pack.json` applies (a test holds them equal).
const STARTERS: &str = include_str!("first_contact_texts.json");

static BRAND: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The site's brand name, for the `{brand}` in the starting texts.
pub fn install_brand_name(name: &str) {
    let _ = BRAND.set(name.to_owned());
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StartersInput {}

pub struct Starters {
    pub db: Db,
}

#[async_trait]
impl Command for Starters {
    const NAME: &'static str = "crm.first_contact.starters";
    const DESCRIPTION: &'static str = "A person adds starting texts for the first contact, one per trade and a general one, as drafts to edit. A tag that already has a message is left alone. Sends nothing.";
    const PERMISSION: &'static str = "crm_growth_asset:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StartersInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: StartersInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let texts: Vec<Value> = serde_json::from_str(
            &STARTERS.replace("{brand}", BRAND.get().map_or("", String::as_str)),
        )
        .map_err(anyhow::Error::from)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let mut added = 0;
        for data in texts {
            let tag = data["tag"].as_str().unwrap_or("");
            if asset(&mut tx.records(), "message", tag).await?.is_none() {
                tx.create(ctx, GrowthAsset::TYPE, data).await?;
                added += 1;
            }
        }
        tx.commit().await?;
        Ok(json!({"added": added}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_with_nothing_to_say_is_left_out_and_a_name_fills_nothing() {
        let t = "سلام {business}\nدیدیم که {finding}.\nنمونه: {sample}\nخداحافظ";
        assert_eq!(fill(t, "الف", None, None), "سلام الف\nخداحافظ");
        assert_eq!(
            fill(t, "{sample}", Some("ب"), Some("https://a.test")),
            "سلام {sample}\nدیدیم که ب.\nنمونه: https://a.test\nخداحافظ"
        );
    }

    #[test]
    fn a_trade_is_the_category_with_dashes() {
        assert_eq!(
            trade_slug(" dental  clinic ").as_deref(),
            Some("dental-clinic")
        );
        assert_eq!(trade_slug("دندان‌پزشکی"), None);
        assert_eq!(trade_slug(""), None);
    }
}
