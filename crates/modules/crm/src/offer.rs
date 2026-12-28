//! The offer of a deal: a prepared page a person reads, then makes ready, so
//! that its long random address answers. Nothing here sends anything: the
//! person copies the link and, having sent it, says so.
//!
//! An offer is a draft until a person presses ready, which freezes the text
//! the client will read. It answers until its date or until it is withdrawn.
//! The price is typed by a person each time; there is no default anywhere.
//! The page's one button records an interest, once, and puts the call on the
//! deal's follow-up, so it is on the day's list.
//!
//! The rows are written only by the commands below, which only a person may
//! run. They go when their deal or business goes.

use crate::assess::choose;
use crate::first_contact::ContactWay;
use crate::outreach::{SQL_BUSINESS, SQL_OPPORTUNITY, TS, activity, fetch, other};
use crate::payments::person;
use crate::prospect::current_sentence;
use crate::{Activity, NextStep, Opportunity, Verification};
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use karb_core::sdk::{
    ActorKind, Address, AddressRequest, Answer, Audit, Autonomy, Command, CommandError, Ctx,
    Currency, Db, Entity, FieldErrors, ModuleBuilder, PageError, PageFuture, PageInput, PublicPage,
    Read, SqliteConnection, SubscriptionDecl, Value, anyhow, async_trait, currency_in, jalali,
    json, sqlx, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The longest an offer may stay open.
pub const MAX_VALID_DAYS: i64 = 60;
const FOLLOW_UP: &str = "پاسخ پیشنهاد: تماس بگیرید";

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_offer (
        id INTEGER PRIMARY KEY,
        opportunity_id TEXT NOT NULL,
        business_id TEXT NOT NULL,
        state TEXT NOT NULL,
        token TEXT UNIQUE,
        what_we_do TEXT NOT NULL,
        included TEXT NOT NULL,
        not_included TEXT NOT NULL,
        price_rial INTEGER NOT NULL,
        payment_terms TEXT NOT NULL,
        valid_days INTEGER NOT NULL,
        picture TEXT NOT NULL DEFAULT '',
        page TEXT,
        valid_until TEXT,
        ready_by TEXT,
        ready_at TEXT,
        interested_at TEXT,
        tasked_at TEXT,
        sent_at TEXT,
        sent_by TEXT
    );
";

/// What the client reads, as it was when the offer was made ready. It holds
/// the business's name and no phone, person or address of theirs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub business: String,
    pub finding: Option<String>,
    pub what_we_do: Vec<String>,
    pub included: Vec<String>,
    pub not_included: Vec<String>,
    pub price_rial: i64,
    pub payment_terms: String,
    pub valid_until: String,
    pub preview_url: Option<String>,
    /// The sample site's first screen, a picture the person chose from this
    /// site's own images (`/media/<id>`).
    #[serde(default)]
    pub picture: Option<String>,
}

/// The presses of an offer's button, one row per offer. A visitor's press
/// arrives with the address it was pressed on; the row keeps the offer's
/// number instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-menu" = false, "x-icon" = "chat-text", "x-section" = "audience"))]
pub struct OfferReply {
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "نشانی", "x-hidden" = true))]
    pub page: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پیشنهاد", "x-hidden" = true))]
    pub offer: i64,
    #[serde(default)]
    #[schemars(extend("x-label" = "دفعات", "x-hidden" = true))]
    pub presses: i64,
}

/// The day `now` falls on in the site's time zone.
async fn today(conn: &mut SqliteConnection, now: DateTime<Utc>) -> anyhow::Result<NaiveDate> {
    Ok(now.with_timezone(&zone_in(conn).await?).date_naive())
}

fn jalali_date(day: NaiveDate) -> String {
    let (y, m, d) = jalali::to_jalali(day.year(), day.month(), day.day());
    jalali::persian_digits(&format!("{y}/{m}/{d}"))
}

/// The token is the last part of the page's address, whatever its language.
fn token_of(page: &str) -> &str {
    page.rsplit('/').next().unwrap_or("")
}

impl Entity for OfferReply {
    const TYPE: &'static str = "crm_offer_reply";
    const LABEL: &'static str = "پاسخ پیشنهاد";
    const LABEL_PLURAL: &'static str = "پاسخ‌های پیشنهاد";
    const TITLE_FIELD: &'static str = "page";
    const INTAKE_FIELDS: &'static [&'static str] = &["page"];
    const RETENTION_DAYS: Option<u32> = Some(365);
    /// The address is the key to the offer: never in the log.
    const AUDIT_VALUES: &'static [&'static str] = &[];

    /// A press on an open offer records the first interest and keeps one row
    /// with the offer's number; a later press only counts; a press on any
    /// other address leaves no row. All in the press's own transaction.
    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let page = data["page"].as_str().unwrap_or("");
        if !page.contains("proposal/") {
            return Ok(());
        }
        let now = ctx.clock.now();
        let day = today(tx, now).await?;
        let Some(offer) = open_offer(tx, token_of(page), day).await? else {
            return drop_reply(tx, id).await;
        };
        let counted = sqlx::query(
            "UPDATE crm_crm_offer_reply
             SET data = json_set(data, '$.presses', json_extract(data, '$.presses') + 1)
             WHERE json_extract(data, '$.offer') = ? AND id <> ?",
        )
        .bind(offer.id)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if counted > 0 {
            return drop_reply(tx, id).await;
        }
        let kept =
            json!({"page": format!("پیشنهاد {}", offer.id), "offer": offer.id, "presses": 1});
        sqlx::query("UPDATE crm_crm_offer_reply SET data = ? WHERE id = ?")
            .bind(kept.to_string())
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "UPDATE crm_offer SET interested_at = ? WHERE id = ? AND interested_at IS NULL",
        )
        .bind(now.format(TS).to_string())
        .bind(offer.id)
        .execute(tx)
        .await?;
        Ok(())
    }
}

async fn drop_reply(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM crm_crm_offer_reply WHERE id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// What an address opens today.
struct Open {
    id: i64,
    page: String,
    interested: bool,
}

/// The offer a token opens: ready, in date, and its deal still one that may
/// be offered to. Checked on every read and press, not only at ready.
async fn open_offer(
    conn: &mut SqliteConnection,
    token: &str,
    today: NaiveDate,
) -> anyhow::Result<Option<Open>> {
    if token.is_empty() {
        return Ok(None);
    }
    let found: Option<(i64, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, opportunity_id, page, interested_at FROM crm_offer
         WHERE token = ? AND state = 'ready' AND valid_until >= ?",
    )
    .bind(token)
    .bind(today.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, opportunity, page, interested)) = found else {
        return Ok(None);
    };
    if !may_offer(conn, &opportunity).await? {
        return Ok(None);
    }
    Ok(Some(Open {
        id,
        page,
        interested: interested.is_some(),
    }))
}

/// Whether the deal is still one to offer to: it and its business are there,
/// no "do not contact", not rejected, not lost.
pub(crate) async fn may_offer(
    conn: &mut SqliteConnection,
    opportunity: &str,
) -> anyhow::Result<bool> {
    match deal(conn, opportunity).await {
        Ok((_, _, _, refused)) => Ok(refused.is_none()),
        Err(CommandError::EntityNotFound) => Ok(false),
        Err(e) => Err(anyhow::anyhow!("the offer's deal could not be read: {e:?}")),
    }
}

pub(crate) async fn forget_deal(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    crate::nudge::forget_deal(conn, id).await?;
    sqlx::query("DELETE FROM crm_offer WHERE opportunity_id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn forget_business(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    crate::nudge::forget_business(conn, id).await?;
    sqlx::query("DELETE FROM crm_offer WHERE business_id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

struct Row {
    id: i64,
    opportunity_id: String,
    state: String,
    token: Option<String>,
    what_we_do: String,
    included: String,
    not_included: String,
    price_rial: i64,
    payment_terms: String,
    valid_days: i64,
    page: Option<String>,
    valid_until: Option<String>,
    interested_at: Option<String>,
    picture: String,
}

type Columns = (
    i64,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    i64,
    String,
    i64,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

impl From<Columns> for Row {
    fn from(c: Columns) -> Row {
        Row {
            id: c.0,
            opportunity_id: c.1,
            state: c.2,
            token: c.3,
            what_we_do: c.4,
            included: c.5,
            not_included: c.6,
            price_rial: c.7,
            payment_terms: c.8,
            valid_days: c.9,
            page: c.10,
            valid_until: c.11,
            interested_at: c.12,
            picture: c.13,
        }
    }
}

const BY_ID: &str = "SELECT id, opportunity_id, state, token, what_we_do, included, not_included,
    price_rial, payment_terms, valid_days, page, valid_until, interested_at, picture
    FROM crm_offer WHERE id = ?";
const BY_DEAL: &str = "SELECT id, opportunity_id, state, token, what_we_do, included, not_included,
    price_rial, payment_terms, valid_days, page, valid_until, interested_at, picture
    FROM crm_offer WHERE opportunity_id = ? ORDER BY id DESC";

async fn row(conn: &mut SqliteConnection, id: i64) -> Result<Row, CommandError> {
    let found: Option<Columns> = sqlx::query_as(BY_ID)
        .bind(id)
        .fetch_optional(conn)
        .await
        .map_err(other)?;
    found.map(Row::from).ok_or(CommandError::EntityNotFound)
}

/// A deal and its business, and why it gets no offer, if it gets none.
async fn deal(
    conn: &mut SqliteConnection,
    opportunity: &str,
) -> Result<(Value, Value, String, Option<&'static str>), CommandError> {
    let (deal, _) = fetch(conn, SQL_OPPORTUNITY, opportunity)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let business = deal["business"].as_str().unwrap_or("").to_owned();
    let (biz, _) = fetch(conn, SQL_BUSINESS, &business)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let refused = if crate::said_no::business_said_no(conn, &business).await? {
        Some("do_not_contact")
    } else if biz["verification"] == json!(Verification::Rejected) || deal["stage"] == "lost" {
        Some("business_rejected")
    } else {
        None
    };
    Ok((deal, biz, business, refused))
}

/// The page a draft would freeze if it were made ready now.
async fn compose(
    conn: &mut SqliteConnection,
    draft: &Row,
    now: DateTime<Utc>,
) -> Result<(Page, Option<&'static str>), CommandError> {
    let (deal, biz, business, refused) = deal(conn, &draft.opportunity_id).await?;
    let website = biz["website"].as_str().unwrap_or("");
    let finding = current_sentence(conn, &business, website, now).await?;
    let demo = deal["demo_url"].as_str().unwrap_or("").trim();
    let days = u64::try_from(draft.valid_days.clamp(1, MAX_VALID_DAYS)).unwrap_or(1);
    let until = today(conn, now)
        .await?
        .checked_add_days(Days::new(days))
        .ok_or_else(|| other(anyhow::anyhow!("no such day")))?;
    let page = Page {
        business: biz["name"].as_str().unwrap_or("").to_owned(),
        finding: finding.map(str::to_owned),
        what_we_do: lines(&draft.what_we_do),
        included: lines(&draft.included),
        not_included: lines(&draft.not_included),
        price_rial: draft.price_rial,
        payment_terms: draft.payment_terms.trim().to_owned(),
        valid_until: until.to_string(),
        preview_url: (demo.starts_with("https://") || demo.starts_with("http://"))
            .then(|| demo.to_owned()),
        picture: Some(draft.picture.clone()).filter(|p| !p.is_empty()),
    };
    Ok((page, refused))
}

fn address(token: &str) -> String {
    format!("/proposal/{token}")
}

// ---------------------------------------------------------------- commands

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SaveInput {
    pub opportunity: String,
    #[schemars(length(min = 1, max = 2000))]
    pub what_we_do: String,
    #[schemars(length(min = 1, max = 2000))]
    pub included: String,
    #[serde(default)]
    #[schemars(length(max = 2000))]
    pub not_included: String,
    /// Whole rials, typed by the person for this offer.
    #[schemars(range(min = 1))]
    pub price_rial: i64,
    #[serde(default)]
    #[schemars(length(max = 500))]
    pub payment_terms: String,
    #[schemars(range(min = 1, max = 60))]
    pub valid_days: i64,
    /// Empty, or one of this site's own images: `/media/<id>`.
    #[serde(default)]
    #[schemars(length(max = 200))]
    pub picture: String,
}

/// Only this site's own media: the client's browser asks nobody else.
fn is_own_media(picture: &str) -> bool {
    picture.is_empty()
        || picture.strip_prefix("/media/").is_some_and(|id| {
            !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

pub struct Save {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Save {
    const NAME: &'static str = "crm.offer.save";
    const DESCRIPTION: &'static str = "A person only: writes the deal's one draft offer (what we do, what is included and what is not, the price in rials, how it is paid and for how many days it will be open, at most 60; optionally one of the site's own images as the sample's first screen). The draft answers to no address.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SaveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SaveInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        for (bad, pointer) in [
            (
                !(1..=MAX_VALID_DAYS).contains(&input.valid_days),
                "/valid_days",
            ),
            (input.price_rial < 1, "/price_rial"),
            (input.what_we_do.trim().is_empty(), "/what_we_do"),
            (input.included.trim().is_empty(), "/included"),
            (!is_own_media(&input.picture), "/picture"),
        ] {
            if bad {
                let mut errors = FieldErrors::default();
                errors.insert(
                    pointer.to_owned(),
                    "required".to_owned(),
                    "out of range".to_owned(),
                );
                return Err(CommandError::Invalid(errors));
            }
        }
        let mut tx = self.db.write(Self::NAME).await?;
        // An offer's price is a whole-rial SQL column: closed on a site whose
        // currency is not rial (ADR 0609, M2).
        if currency_in(tx.conn()).await.map_err(other)? != Currency::IRR {
            return Ok(json!({"refused": "currency_closed"}));
        }
        let (_, _, business, refused) = deal(tx.conn(), &input.opportunity).await?;
        if let Some(code) = refused {
            return Ok(json!({"refused": code}));
        }
        let draft: Option<(i64,)> =
            sqlx::query_as("SELECT id FROM crm_offer WHERE opportunity_id = ? AND state = 'draft'")
                .bind(&input.opportunity)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let sql = match draft {
            Some(_) => {
                "UPDATE crm_offer SET business_id = ?2, what_we_do = ?3, included = ?4,
                    not_included = ?5, price_rial = ?6, payment_terms = ?7, valid_days = ?8,
                    picture = ?9
                 WHERE id = ?10 AND opportunity_id = ?1 RETURNING id"
            }
            None => {
                "INSERT INTO crm_offer (opportunity_id, business_id, state, what_we_do, included,
                    not_included, price_rial, payment_terms, valid_days, picture)
                 VALUES (?1, ?2, 'draft', ?3, ?4, ?5, ?6, ?7, ?8, ?9) RETURNING id"
            }
        };
        let mut q = sqlx::query_scalar::<_, i64>(sql)
            .bind(&input.opportunity)
            .bind(&business)
            .bind(input.what_we_do.trim())
            .bind(input.included.trim())
            .bind(input.not_included.trim())
            .bind(input.price_rial)
            .bind(input.payment_terms.trim())
            .bind(input.valid_days)
            .bind(&input.picture);
        if let Some((id,)) = draft {
            q = q.bind(id);
        }
        let id = q.fetch_one(tx.conn()).await.map_err(other)?;
        audit(&mut tx, ctx, id, "crm_offer.saved").await?;
        tx.commit().await?;
        Ok(json!({"id": id}))
    }
}

async fn audit(
    tx: &mut karb_core::sdk::Tx,
    ctx: &Ctx,
    id: i64,
    event: &str,
) -> Result<(), CommandError> {
    tx.audit(
        ctx,
        Audit {
            entity_type: "crm_offer",
            entity_id: &id.to_string(),
            event,
            changed: &["state"],
        },
    )
    .await
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfferId {
    pub id: i64,
}

pub struct Preview {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Preview {
    const NAME: &'static str = "crm.offer.preview";
    const DESCRIPTION: &'static str =
        "A person only: the page a draft offer would show if it were made ready now.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = OfferId;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: OfferId) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut snapshot = self.db.read().await?;
        as_its_reader(&mut snapshot, ctx, input.id).await
    }
}

/// The page a draft would show if it were made ready now.
async fn as_its_reader(read: &mut Read, ctx: &Ctx, id: i64) -> Result<Value, CommandError> {
    let draft = row(read.conn(), id).await?;
    let page = match (&draft.page, draft.state.as_str()) {
        (Some(frozen), _) => serde_json::from_str(frozen).map_err(anyhow::Error::from)?,
        (None, _) => compose(read.conn(), &draft, ctx.clock.now()).await?.0,
    };
    Ok(serde_json::to_value(page).map_err(anyhow::Error::from)?)
}

/// `GET /v1/offers/{id}/preview`: the person's own look before the offer is
/// made ready. The button is shown and has no address yet.
fn preview(read: &mut Read, asked: AddressRequest) -> PageFuture<'_, Answer> {
    Box::pin(async move {
        let id = asked.params.get("id").and_then(|v| v.parse().ok());
        let id = id.ok_or(PageError::NotFound)?;
        let mut data = as_its_reader(read, &asked.ctx, id).await?;
        data["preview"] = json!(true);
        data["path"] = json!("");
        Ok(Answer::Page(data))
    })
}

/// `GET /d/{tag}`: a demo link that was sent to somebody. The command notes
/// the open; where it leads is the record's own `demo_url`.
fn demo_link(_read: &mut Read, asked: AddressRequest) -> PageFuture<'_, Answer> {
    Box::pin(async move {
        let tag = asked.params.get("tag").cloned().unwrap_or_default();
        Ok(Answer::Run {
            command: "crm.demo_link.open",
            input: json!({"tag": tag, "record": asked.note_visit}),
            then: Box::new(Answer::Away(tag)),
        })
    })
}

pub struct Ready {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Ready {
    const NAME: &'static str = "crm.offer.ready";
    const DESCRIPTION: &'static str = "A person only, after reading the preview: freezes the draft's text and opens its address until its date. Sends nothing.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = OfferId;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: OfferId) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let draft = row(tx.conn(), input.id).await?;
        if draft.state != "draft" {
            return Ok(json!({"refused": "not_a_draft"}));
        }
        let now = ctx.clock.now();
        let (page, refused) = compose(tx.conn(), &draft, now).await?;
        if let Some(code) = refused {
            return Ok(json!({"refused": code}));
        }
        let frozen = serde_json::to_string(&page).map_err(anyhow::Error::from)?;
        // 16 random bytes from the database's own generator.
        let token: String = sqlx::query_scalar(
            "UPDATE crm_offer SET state = 'ready', token = lower(hex(randomblob(16))),
                page = ?, valid_until = ?, ready_at = ?, ready_by = ?
             WHERE id = ? RETURNING token",
        )
        .bind(frozen)
        .bind(&page.valid_until)
        .bind(now.format(TS).to_string())
        .bind(&ctx.actor.sub)
        .bind(draft.id)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        // One open offer per deal: an earlier one closes with this press.
        let earlier: Vec<i64> = sqlx::query_scalar(
            "UPDATE crm_offer SET state = 'withdrawn'
             WHERE opportunity_id = ? AND state = 'ready' AND id <> ? RETURNING id",
        )
        .bind(&draft.opportunity_id)
        .bind(draft.id)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        for id in earlier {
            audit(&mut tx, ctx, id, "crm_offer.withdrawn").await?;
        }
        audit(&mut tx, ctx, draft.id, "crm_offer.ready").await?;
        tx.commit().await?;
        Ok(json!({"id": draft.id, "path": address(&token)}))
    }
}

pub struct Withdraw {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Withdraw {
    const NAME: &'static str = "crm.offer.withdraw";
    const DESCRIPTION: &'static str =
        "A person only: closes a ready offer's address at once, or throws a draft away.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = OfferId;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: OfferId) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let offer = row(tx.conn(), input.id).await?;
        let sql = match offer.state.as_str() {
            "draft" => "DELETE FROM crm_offer WHERE id = ?",
            "ready" => "UPDATE crm_offer SET state = 'withdrawn' WHERE id = ?",
            _ => return Ok(json!({"id": offer.id})),
        };
        sqlx::query(sql)
            .bind(offer.id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        audit(&mut tx, ctx, offer.id, "crm_offer.withdrawn").await?;
        tx.commit().await?;
        Ok(json!({"id": offer.id}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {
    pub opportunity: String,
}

pub struct List {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for List {
    const NAME: &'static str = "crm.offer.list";
    const DESCRIPTION: &'static str = "The offers of one deal, newest first.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ListInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut snapshot = self.db.read().await?;
        let rows: Vec<Columns> = sqlx::query_as(BY_DEAL)
            .bind(&input.opportunity)
            .fetch_all(snapshot.conn())
            .await
            .map_err(other)?;
        let may = may_offer(snapshot.conn(), &input.opportunity).await?;
        let now = today(snapshot.conn(), ctx.clock.now()).await?.to_string();
        let mut offers = Vec::with_capacity(rows.len());
        for r in rows.into_iter().map(Row::from) {
            let state = state_today(&r.state, r.valid_until.as_deref(), &now, may);
            let (sent_at, sent_by): (Option<String>, Option<String>) =
                sqlx::query_as("SELECT sent_at, sent_by FROM crm_offer WHERE id = ?")
                    .bind(r.id)
                    .fetch_one(snapshot.conn())
                    .await
                    .map_err(other)?;
            offers.push(json!({
                "id": r.id,
                "state": state,
                "path": r.token.as_deref().filter(|_| state == "ready").map(address),
                "valid_until": r.valid_until,
                "interested_at": r.interested_at,
                "sent_at": sent_at,
                "sent_by": sent_by,
                "what_we_do": r.what_we_do,
                "included": r.included,
                "not_included": r.not_included,
                "price_rial": r.price_rial,
                "payment_terms": r.payment_terms,
                "valid_days": r.valid_days,
                "picture": r.picture,
            }));
        }
        Ok(json!({ "offers": offers }))
    }
}

/// What an offer is today: its stored state, or why a ready one is closed.
fn state_today(stored: &str, valid_until: Option<&str>, today: &str, may: bool) -> &'static str {
    match stored {
        "ready" if valid_until < Some(today) => "expired",
        "ready" if !may => "blocked",
        "ready" => "ready",
        "draft" => "draft",
        _ => "withdrawn",
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatesInput {}

pub struct States {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for States {
    const NAME: &'static str = "crm.offer.states";
    const DESCRIPTION: &'static str = "A person only: for each deal that has an offer, whether one can be sent today and, if one was sent, when and by whom. No text, price or address.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StatesInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: StatesInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut snapshot = self.db.read().await?;
        type Seen = (
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        );
        let rows: Vec<Seen> = sqlx::query_as(
            "SELECT opportunity_id, state, valid_until, sent_at, sent_by FROM crm_offer
             ORDER BY opportunity_id, id DESC",
        )
        .fetch_all(snapshot.conn())
        .await
        .map_err(other)?;
        let now = today(snapshot.conn(), ctx.clock.now()).await?.to_string();
        let mut out = Vec::new();
        for of_deal in rows.chunk_by(|a, b| a.0 == b.0) {
            let opportunity = of_deal[0].0.as_str();
            // The ready one if there is one, else the newest closed one; a
            // draft only when that is all there is.
            let (_, stored, until, ..) = of_deal
                .iter()
                .find(|r| r.1 == "ready")
                .or_else(|| of_deal.iter().find(|r| r.1 != "draft"))
                .unwrap_or(&of_deal[0]);
            let may = stored != "ready" || may_offer(snapshot.conn(), opportunity).await?;
            let sent = of_deal
                .iter()
                .filter(|r| r.3.is_some())
                .max_by(|a, b| a.3.cmp(&b.3));
            out.push(json!({
                "opportunity": opportunity,
                "state": state_today(stored, until.as_deref(), &now, may),
                "sent_at": sent.and_then(|r| r.3.clone()),
                "sent_by": sent.and_then(|r| r.4.clone()),
            }));
        }
        Ok(json!({ "offers": out }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SentInput {
    pub id: i64,
    pub way: ContactWay,
    /// When to follow up: an RFC 3339 time in the future.
    pub follow_up: String,
    /// The person was told it had been sent and sent it once more.
    #[serde(default)]
    pub again: bool,
}

pub struct Sent {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Sent {
    const NAME: &'static str = "crm.offer.sent";
    const DESCRIPTION: &'static str = "A person records that they sent a ready offer's link themselves: who, when and which way, with the day to follow up. It sends nothing. A second record needs `again`.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SentInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SentInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let Ok(at) = DateTime::parse_from_rfc3339(input.follow_up.trim()) else {
            return Ok(json!({"refused": "date_invalid"}));
        };
        if at.with_timezone(&Utc) <= ctx.clock.now() {
            return Ok(json!({"refused": "date_in_past"}));
        }
        let next = at.with_timezone(&Utc).format(TS).to_string();
        let mut tx = self.db.write(Self::NAME).await?;
        let offer = row(tx.conn(), input.id).await?;
        let (deal, _, _, refused) = deal(tx.conn(), &offer.opportunity_id).await?;
        if let Some(code) = refused {
            return Ok(json!({"refused": code}));
        }
        let now = ctx.clock.now();
        let today = today(tx.conn(), now).await?.to_string();
        if state_today(&offer.state, offer.valid_until.as_deref(), &today, true) != "ready" {
            return Ok(json!({"refused": "not_open"}));
        }
        let before: Option<String> =
            sqlx::query_scalar("SELECT sent_at FROM crm_offer WHERE id = ?")
                .bind(offer.id)
                .fetch_one(tx.conn())
                .await
                .map_err(other)?;
        if before.is_some() && !input.again {
            return Ok(json!({"refused": "already_sent"}));
        }
        // The same record as a first contact; never the address.
        let summary = format!(
            "{}، توسط {}\nپیوند پیشنهاد فرستاده شد",
            input.way.label(),
            ctx.actor.username
        );
        activity(
            &mut tx,
            ctx,
            &offer.opportunity_id,
            input.way.kind(),
            &summary,
            "",
            Some(&next),
        )
        .await?;
        // The deal moves forward, never back.
        let mut also = vec![("next_follow_up", json!(next))];
        if matches!(
            deal["stage"].as_str(),
            Some(
                "discovered"
                    | "qualified"
                    | "demo_prepared"
                    | "ready_for_contact"
                    | "contacted"
                    | "responded"
                    | "meeting"
            )
        ) {
            also.push(("stage", json!("proposal")));
        }
        choose(
            &mut tx,
            ctx,
            &offer.opportunity_id,
            NextStep::FollowUp,
            "",
            &also,
        )
        .await?;
        sqlx::query("UPDATE crm_offer SET sent_at = ?, sent_by = ? WHERE id = ?")
            .bind(now.format(TS).to_string())
            .bind(&ctx.actor.username)
            .bind(offer.id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        audit(&mut tx, ctx, offer.id, "crm_offer.sent").await?;
        tx.commit().await?;
        Ok(json!({"next_follow_up": next}))
    }
}

/// What a subscription hands its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // a subscription's whole input; only the id is needed
pub struct FollowUpInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

pub struct FollowUp {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for FollowUp {
    const NAME: &'static str = "crm.offer.follow_up";
    const DESCRIPTION: &'static str = "System only: after the first press on an offer's button, puts the call on the deal's follow-up, once.";
    const PERMISSION: &'static str = "crm:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = FollowUpInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: FollowUpInput) -> Result<Value, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "visitors may not run this".to_owned(),
            });
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let waiting: Option<(i64, String, String)> = sqlx::query_as(
            "SELECT o.id, o.opportunity_id, o.interested_at FROM crm_offer o
             JOIN crm_crm_offer_reply r ON json_extract(r.data, '$.offer') = o.id
             WHERE r.id = ? AND o.interested_at IS NOT NULL AND o.tasked_at IS NULL",
        )
        .bind(&input.entity_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((offer, opportunity, at)) = waiting else {
            return Ok(json!({"tasked": false}));
        };
        if !may_offer(tx.conn(), &opportunity).await? {
            return Ok(json!({"tasked": false}));
        }
        let Some((mut deal, version)) = fetch(tx.conn(), SQL_OPPORTUNITY, &opportunity).await?
        else {
            return Ok(json!({"tasked": false}));
        };
        // The call takes the next step's place: what was there stays in the
        // deal's history.
        let step = deal["next_action"].as_str().unwrap_or("").trim().to_owned();
        let date = deal["next_follow_up"].as_str().unwrap_or("").to_owned();
        if !step.is_empty() || !date.is_empty() {
            let day = match DateTime::parse_from_rfc3339(&date) {
                Ok(d) => {
                    let day = today(tx.conn(), d.with_timezone(&Utc)).await?;
                    format!("، تاریخ {}", jalali_date(day))
                }
                Err(_) => String::new(),
            };
            let step = if step.is_empty() {
                "پیگیری"
            } else {
                &step
            };
            let summary = format!("پیش از دکمهٔ پیشنهاد، گام بعدی این بود: {step}{day}");
            tx.create(
                ctx,
                Activity::TYPE,
                json!({"opportunity": opportunity, "kind": "note",
                       "occurred_at": at, "summary": summary}),
            )
            .await?;
        }
        deal["next_follow_up"] = json!(at);
        deal["next_action"] = json!(FOLLOW_UP);
        sqlx::query("UPDATE crm_offer SET tasked_at = ? WHERE id = ?")
            .bind(ctx.clock.now().format(TS).to_string())
            .bind(offer)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        tx.update(ctx, Opportunity::TYPE, &opportunity, deal, version)
            .await?;
        audit(&mut tx, ctx, offer, "crm_offer.interest").await?;
        tx.commit().await?;
        Ok(json!({"tasked": true}))
    }
}

// ---------------------------------------------------------------- the page

fn load(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let token = input.params.get("token").map_or("", String::as_str);
        let day = today(read.conn(), Utc::now())
            .await
            .map_err(PageError::Failed)?;
        let Some(open) = open_offer(read.conn(), token, day)
            .await
            .map_err(PageError::Failed)?
        else {
            return Err(PageError::NotFound);
        };
        let mut data: Value =
            serde_json::from_str(&open.page).map_err(|e| PageError::Failed(e.into()))?;
        data["interested"] = json!(open.interested);
        data["path"] = json!(address(token));
        Ok(data)
    })
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.entity::<OfferReply>();
    m.setup(SETUP);
    m.setup(crate::nudge::SETUP);
    m.command_with(|db| crate::nudge::Opened { db });
    m.command_with(|db| crate::nudge::SendNudge { db });
    m.command_with(|db| Save { db });
    m.command_with(|db| Preview { db });
    m.command_with(|db| Ready { db });
    m.command_with(|db| Withdraw { db });
    m.command_with(|db| List { db });
    m.command_with(|db| States { db });
    m.command_with(|db| Sent { db });
    m.command_with(|db| FollowUp { db });
    m.on(SubscriptionDecl {
        name: "crm.offer.interest",
        event: "crm_offer_reply.created",
        command: FollowUp::NAME,
        delay: Duration::ZERO,
        perms: &["crm:system"],
    });
    m.public_page(PublicPage {
        path: "/proposal/{token}",
        load,
        template: TEMPLATE,
        intake: Some(OfferReply::TYPE),
    });
    m.public_page(Address::Person {
        path: "/offers/{id}/preview",
        permission: Preview::PERMISSION,
        form: false,
        headers: &[],
        template: TEMPLATE,
        away: None,
        answer: preview,
    });
    m.public_page(Address::Visitor {
        path: "/d/{tag}",
        headers: &[],
        template: "",
        away: Some(("crm_opportunity", "demo_tag", "demo_url")),
        answer: demo_link,
    });
    m.templates(&[(TEMPLATE, include_str!("../templates/offer.html"))]);
}

const TEMPLATE: &str = "crm/offer.html";
