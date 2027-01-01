//! One message to several clients. The person picks them, reads the preview
//! and confirms once. Nothing is sent that was not confirmed.
//!
//! A client is a business with a deal at payment received or later, or one
//! the build names another way (a site we run for it). There are two kinds.
//! A *service* message is about what the client already has, and goes to
//! every client who has not said no. An *offer* is advertising, and goes only
//! to a contact marked as agreeing to offers.
//!
//! It goes through the one door for a message that is not a draft
//! ([`crate::direct`]): a business that said no is closed, quiet hours and
//! the daily cap apply, and an SMS carries the opt-out line.
//!
//! Confirming writes a waiting list, one row per notice and business, and
//! sends nothing. A job hands a few waiting rows to the outbox at a time,
//! each row marked in the transaction that queues its message: a server that
//! stops in the middle goes on from the list and queues nobody twice, and
//! stopping the notice drops whoever still waits. Whoever said no after the
//! confirmation is dropped when their turn comes. The rows hold no number
//! and no chat id. The outbox itself can send a message twice if the server
//! stops between the provider's yes and our mark.

use crate::direct;
use crate::outreach::{APPROVE_PERMISSION, other, queued_body};
use crate::payments::person;
use crate::said_no::{UNREADABLE, Unreadable, closed, text as bytes_as_text, unreadable};
use crate::take_back::{closed_unsent, take_back};
use crate::{Channel, load_settings};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    Audit, Autonomy, Column, Command, CommandError, Ctx, Db, FieldErrors, Find, JobDecl, Lane,
    ModuleBuilder, Read, SideTable, SqliteConnection, Tx, Value, anyhow, async_trait, json,
    normalize_ir_mobile, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::Duration;

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_notice (
        id TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at TEXT NOT NULL,
        created_by TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS crm_notice_to (
        notice_id TEXT NOT NULL,
        business_id TEXT NOT NULL,
        channel TEXT NOT NULL,
        state TEXT NOT NULL CHECK (state IN ('waiting', 'queued', 'stopped', 'left')),
        why TEXT,
        outbox_id TEXT,
        PRIMARY KEY (notice_id, business_id)
    );
    CREATE INDEX IF NOT EXISTS crm_notice_to_waiting
        ON crm_notice_to (state) WHERE state = 'waiting';
    CREATE TABLE IF NOT EXISTS crm_notice_price (
        one INTEGER PRIMARY KEY CHECK (one = 1),
        sms_part_rial INTEGER NOT NULL
    );";

/// What one part of an SMS costs, as last given; one row. [`SETUP`] makes the
/// table first.
pub(crate) fn price_table() -> SideTable {
    SideTable::new("crm_notice_price")
        .key("one", Column::Number)
        .required("sms_part_rial", Column::Number)
        .kept_for_ever("one row, the price; it holds nothing of a person")
}

/// Who a notice goes to, and how far it got. [`SETUP`] made the table first,
/// with its check and its index; this declares it.
fn to_table() -> SideTable {
    let word = |max| Column::Machine {
        max,
        made_by: "This program names it.",
    };
    SideTable::new("crm_notice_to")
        // The screen's key: `SendNotice` takes any text of at most 64 bytes.
        .key(
            "notice_id",
            Column::Machine {
                max: 64,
                made_by: "The dashboard's screen makes one for each notice.",
            },
        )
        .key("business_id", Column::Id)
        .required("channel", word(16))
        .required(
            "state",
            Column::Word(&["waiting", "queued", "stopped", "left"]),
        )
        .optional("why", word(64))
        .optional("outbox_id", Column::Id)
        .kept_for_ever("the record of who a notice went to")
}

/// Where else the build knows a client from. Set once by the module wiring,
/// by the module that owns that record, so that this one never reads it.
pub type Clients =
    for<'a> fn(
        &'a mut SqliteConnection,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, CommandError>> + Send + 'a>>;
pub static OTHER_CLIENTS: OnceLock<Clients> = OnceLock::new();

const SOURCE: &str = "crm.notice";
/// The most clients one notice goes to.
pub const MAX_RECIPIENTS: usize = 500;
const MAX_BODY_CHARS: usize = 600;
/// The most messages one run of the job hands to the outbox.
const BATCH: i64 = 20;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Kind {
    #[default]
    Service,
    Offer,
}

impl Kind {
    fn key(self) -> &'static str {
        match self {
            Kind::Service => "service",
            Kind::Offer => "offer",
        }
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    // In this order: `SETUP` makes the table with its check, on a new site too.
    m.setup(SETUP);
    m.setup(to_table());
    m.setup(price_table());
    m.command_with(|db| ClientList { db });
    m.command_with(|db| Preview { db });
    m.command_with(|db| SendNotice { db });
    m.command_with(|db| Result_ { db });
    m.command_with(|db| Stop { db });
    m.command_with(|db| Feed { db });
    m.job(JobDecl {
        name: "crm.notice.feed",
        command: "crm.notice.feed",
        every: Duration::from_secs(60),
        perms: &["crm:system"],
        lane: Lane::Default,
    });
}

struct Client {
    id: String,
    name: String,
    category: String,
    /// The channel and the address a message would go to, or why not.
    way: Result<(&'static str, String), &'static str>,
}

fn text(v: &Value, field: &str) -> String {
    v[field].as_str().unwrap_or_default().trim().to_owned()
}

/// What stops every notice, when something does: the rows nobody can read, how
/// many messages wait for them and since when. A page says it, the inbox once.
#[derive(Debug, Serialize)]
pub(crate) struct Held {
    why: &'static str,
    pub waiting: i64,
    pub since: Option<String>,
    pub rows: Vec<Unreadable>,
}

pub(crate) async fn held(conn: &mut SqliteConnection) -> Result<Option<Held>, CommandError> {
    let mut rows = unreadable(conn).await?;
    if rows.is_empty() {
        rows = unreadable_receivers(conn).await?;
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let (waiting, since) = sqlx::query_as(
        "SELECT COUNT(*), MIN(n.created_at)
         FROM crm_notice_to t JOIN crm_notice n ON n.id = t.notice_id
         WHERE t.state = 'waiting'",
    )
    .fetch_one(conn)
    .await
    .map_err(other)?;
    Ok(Some(Held {
        why: UNREADABLE,
        waiting,
        since,
        rows,
    }))
}

/// Of those a message waits for: records the database reads and we don't (half
/// a letter, a number too large, lists in lists by the hundred). To the kernel
/// they are no records either. Nobody can say what they would tell us, so they
/// hold as an [`Unreadable`] does and are shown the same way, in place of an
/// error at each round that tells nobody.
async fn unreadable_receivers(
    conn: &mut SqliteConnection,
) -> Result<Vec<Unreadable>, CommandError> {
    let rows: Vec<(bool, String, i64, String, Vec<u8>)> = sqlx::query_as(
        "WITH w AS (SELECT DISTINCT business_id FROM crm_notice_to WHERE state = 'waiting')
         SELECT 1, id, version, created_at, CAST(data AS BLOB) FROM crm_crm_business
         WHERE id IN (SELECT business_id FROM w)
         UNION ALL
         SELECT 0, id, version, created_at, CAST(data AS BLOB) FROM crm_crm_contact
         WHERE json_extract(data, '$.business') IN (SELECT business_id FROM w)
         ORDER BY 4, 2",
    )
    .fetch_all(conn)
    .await
    .map_err(other)?;
    Ok(rows
        .into_iter()
        .filter(|r| serde_json::from_slice::<Value>(&r.4).is_err())
        .map(|(business, id, version, created_at, _)| {
            Unreadable::of(business, id, version, created_at)
        })
        .collect())
}

/// On the connection, one copy for the page and for the write that sends, so
/// that both name the same people. SQL: by `Records` it took 205 ms for 176 at
/// 5,000 deals and 500 clients, with 10 clients 112 for 98 (31 December 2026).
async fn clients(conn: &mut SqliteConnection, kind: Kind) -> Result<Vec<Client>, CommandError> {
    let ids: Vec<Vec<u8>> = sqlx::query_scalar(
        "SELECT CAST(json_extract(data, '$.business') AS BLOB) FROM crm_crm_opportunity
         WHERE json_extract(data, '$.stage') IN
             ('payment_received', 'onboarding', 'delivered', 'active', 'won')
           AND json_extract(data, '$.business') IS NOT NULL",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let mut ids: Vec<String> = ids.into_iter().map(bytes_as_text).collect();
    if let Some(more) = OTHER_CLIENTS.get() {
        ids.extend(more(conn).await?);
    }
    ids.sort();
    ids.dedup();
    let closed = closed(conn).await?;
    let mut out = Vec::new();
    for id in ids {
        let row: Option<Vec<u8>> =
            sqlx::query_scalar("SELECT CAST(data AS BLOB) FROM crm_crm_business WHERE id = ?")
                .bind(&id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(other)?;
        let Some(row) = row else { continue };
        let contacts: Vec<Vec<u8>> = sqlx::query_scalar(
            "SELECT CAST(data AS BLOB) FROM crm_crm_contact
             WHERE json_extract(data, '$.business') = ?
             ORDER BY created_at, id",
        )
        .bind(&id)
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?;
        let business = serde_json::from_slice::<Value>(&row);
        let contacts: Result<Vec<Value>, _> =
            contacts.iter().map(|c| serde_json::from_slice(c)).collect();
        let (Ok(business), Ok(contacts)) = (&business, &contacts) else {
            // Its row on the list says why; the others stay on it.
            let known = business.unwrap_or_default();
            out.push(Client {
                way: Err(UNREADABLE),
                name: text(&known, "name"),
                category: text(&known, "category"),
                id,
            });
            continue;
        };
        out.push(Client {
            way: if closed.businesses.contains(&id) {
                Err("do_not_contact")
            } else {
                way(kind, business, contacts, &closed)
            },
            name: text(business, "name"),
            category: text(business, "category"),
            id,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

/// Bale to the first contact who wrote to the bot and whose chat isn't closed, else SMS to the first
/// mobile number: a contact's, then the business's own. An offer looks only
/// at contacts who agreed to offers.
fn way(
    kind: Kind,
    business: &Value,
    contacts: &[Value],
    closed: &crate::said_no::Closed,
) -> Result<(&'static str, String), &'static str> {
    let offer = kind == Kind::Offer;
    let contacts: Vec<&Value> = contacts
        .iter()
        .filter(|c| !offer || c["offers_ok"] == true)
        .collect();
    if offer && contacts.is_empty() {
        return Err("no_consent");
    }
    if let Some(chat) = contacts
        .iter()
        .map(|c| text(c, "bale_id"))
        .find(|c| !c.is_empty() && !closed.chat(c))
    {
        return Ok(("bale", chat));
    }
    contacts
        .into_iter()
        .chain((!offer).then_some(business))
        .filter_map(|v| normalize_ir_mobile(&text(v, "phone")))
        .find(|m| !closed.number(m))
        .map(|m| ("sms", m))
        .ok_or("no_way")
}

/// How many SMS parts a Persian text takes (UCS-2: 70, then 67 each).
fn sms_parts(text: &str) -> usize {
    match text.encode_utf16().count() {
        0..=70 => 1,
        n => n.div_ceil(67),
    }
}

async fn stored_price(conn: &mut SqliteConnection) -> Result<Option<i64>, CommandError> {
    sqlx::query_scalar("SELECT sms_part_rial FROM crm_notice_price WHERE one = 1")
        .fetch_optional(conn)
        .await
        .map_err(other)
}

fn invalid(field: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(field.to_owned(), "invalid".to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

fn checked(body: &str, businesses: &[String]) -> Result<String, CommandError> {
    let body = body.trim();
    if body.is_empty() {
        return Err(invalid("body", "متن پیام را بنویسید"));
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err(invalid("body", "متن بلند است"));
    }
    if businesses.is_empty() || businesses.len() > MAX_RECIPIENTS {
        return Err(invalid("businesses", "دست‌کم یک و دست‌بالا ۵۰۰ مشتری"));
    }
    Ok(body.to_owned())
}

/// The message one client would get, the SMS with its opt-out line.
fn message(
    client: &Client,
    body: &str,
    settings: &crate::OutreachSettings,
) -> Result<(&'static str, String, String), &'static str> {
    let (channel, to) = client.way.clone()?;
    let body = body
        .replace("{نام}", &client.name)
        .replace("{name}", &client.name);
    let body = match channel {
        "sms" => {
            if settings.optout_line.trim().is_empty() {
                return Err("optout_missing");
            }
            queued_body(Channel::Sms, &body, settings)
        }
        _ => body,
    };
    Ok((channel, to, body))
}

// ---------------------------------------------------------------- clients

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClientsInput {
    #[serde(default)]
    pub kind: Kind,
}

pub struct ClientList {
    db: Db,
}

#[async_trait]
impl Command for ClientList {
    const NAME: &'static str = "crm.notice.clients";
    const DESCRIPTION: &'static str = "The clients a message of this kind can go to: name, trade, by which channel, or why not. No number.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = ClientsInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ClientsInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut read: Read = self.db.read().await?;
        let list: Vec<Value> = clients(read.conn(), input.kind)
            .await?
            .iter()
            .map(|c| {
                json!({"business": c.id, "name": c.name, "category": c.category,
                    "channel": c.way.as_ref().ok().map(|w| w.0), "why": c.way.as_ref().err()})
            })
            .collect();
        let settings = load_settings(read.conn()).await?;
        Ok(json!({"clients": list, "daily_cap": settings.daily_cap,
            "sms_part_rial": stored_price(read.conn()).await?}))
    }
}

// ---------------------------------------------------------------- preview

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewInput {
    #[serde(default)]
    pub kind: Kind,
    /// The message; `{نام}` or `{name}` is filled with the business's name.
    pub body: String,
    pub businesses: Vec<String>,
    /// The price of one SMS part, when it differs from the remembered one.
    #[serde(default)]
    pub sms_part_rial: Option<i64>,
}

pub struct Preview {
    db: Db,
}

#[async_trait]
impl Command for Preview {
    const NAME: &'static str = "crm.notice.preview";
    const DESCRIPTION: &'static str = "What a message to clients would say and to whom, who is left out and why, and about what the SMS costs. Writes nothing.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PreviewInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PreviewInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let body = checked(&input.body, &input.businesses)?;
        let mut read: Read = self.db.read().await?;
        let settings = load_settings(read.conn()).await?;
        let price = match input.sms_part_rial {
            Some(p) => Some(p),
            None => stored_price(read.conn()).await?,
        };
        let (mut to, mut left, mut parts) = (Vec::new(), Vec::new(), 0usize);
        for c in clients(read.conn(), input.kind).await? {
            if !input.businesses.contains(&c.id) {
                continue;
            }
            match message(&c, &body, &settings) {
                Ok((channel, _, text)) => {
                    if channel == "sms" {
                        parts += sms_parts(&text);
                    }
                    to.push(
                        json!({"business": c.id, "name": c.name, "channel": channel, "text": text}),
                    );
                }
                Err(why) => left.push(json!({"business": c.id, "name": c.name, "why": why})),
            }
        }
        let cost = price.map(|p| p.saturating_mul(i64::try_from(parts).unwrap_or(i64::MAX)));
        Ok(
            json!({"recipients": to, "left_out": left, "sms_parts": parts, "cost_rial": cost,
            "daily_cap": settings.daily_cap}),
        )
    }
}

// ------------------------------------------------------------------- send

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    /// Made by the screen for this notice: confirming the same key twice
    /// adds nobody.
    pub key: String,
    #[serde(default)]
    pub kind: Kind,
    pub body: String,
    /// The receivers the preview listed.
    pub businesses: Vec<String>,
    /// The number of receivers the person confirmed: never more than this.
    pub confirmed: usize,
    #[serde(default)]
    pub sms_part_rial: Option<i64>,
}

pub struct SendNotice {
    db: Db,
}

#[async_trait]
impl Command for SendNotice {
    const NAME: &'static str = "crm.notice.send";
    const DESCRIPTION: &'static str = "A person confirms a previewed message to clients. It goes out by Bale or SMS a few at a time, within the day's cap and outside quiet hours, until it is done or stopped.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let body = checked(&input.body, &input.businesses)?;
        if input.key.is_empty() || input.key.len() > 64 {
            return Err(invalid("key", "کلید پیام درست نیست"));
        }
        if input
            .sms_part_rial
            .is_some_and(|p| !(0..=1_000_000).contains(&p))
        {
            return Err(invalid("sms_part_rial", "قیمت درست نیست"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let before: Option<(String, String)> =
            sqlx::query_as("SELECT kind, body FROM crm_notice WHERE id = ?")
                .bind(&input.key)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        if let Some((kind, old)) = before {
            // A key names one message, confirmed once.
            if kind != input.kind.key() || old != body {
                return Err(invalid("key", "این کلید برای پیام دیگری است"));
            }
            let n: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM crm_notice_to WHERE notice_id = ?")
                    .bind(&input.key)
                    .fetch_one(tx.conn())
                    .await
                    .map_err(other)?;
            return Ok(json!({"accepted": n, "left_out": []}));
        }
        sqlx::query(
            "INSERT INTO crm_notice (id, kind, body, created_at, created_by) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&input.key)
        .bind(input.kind.key())
        .bind(&body)
        .bind(to_db(ctx.clock.now()))
        .bind(&ctx.actor.sub)
        .execute(tx.conn())
        .await
        .map_err(other)?;
        if let Some(p) = input.sms_part_rial {
            let price = [("sms_part_rial", json!(p))];
            if !tx.set_row(&price_table(), "1", &price).await? {
                tx.add_row(&price_table(), "1", &price).await?;
            }
        }
        let settings = load_settings(tx.conn()).await?;
        let (mut accepted, mut left) = (0usize, Vec::new());
        for c in clients(tx.conn(), input.kind).await? {
            if !input.businesses.contains(&c.id) {
                continue;
            }
            match message(&c, &body, &settings) {
                Ok((channel, _, _)) if accepted < input.confirmed => {
                    let to = [
                        ("business_id", json!(c.id)),
                        ("channel", json!(channel)),
                        ("state", json!("waiting")),
                    ];
                    if !tx.add_row(&to_table(), &input.key, &to).await? {
                        let twice = anyhow::anyhow!("a notice names a client twice");
                        return Err(other(twice));
                    }
                    accepted += 1;
                }
                Ok(_) => left.push(json!({"business": c.id, "name": c.name, "why": "over_count"})),
                Err(why) => left.push(json!({"business": c.id, "name": c.name, "why": why})),
            }
        }
        audit(&mut tx, ctx, &input.key, "crm.notice.confirmed").await?;
        tx.commit().await?;
        Ok(json!({"accepted": accepted, "left_out": left}))
    }
}

async fn audit(tx: &mut Tx, ctx: &Ctx, id: &str, event: &str) -> Result<(), CommandError> {
    tx.audit(
        ctx,
        Audit {
            entity_type: "crm_notice",
            entity_id: id,
            event,
            changed: &["state"],
        },
    )
    .await
}

// ------------------------------------------------------------------- feed

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FeedInput {}

pub struct Feed {
    db: Db,
}

#[async_trait]
impl Command for Feed {
    const NAME: &'static str = "crm.notice.feed";
    const DESCRIPTION: &'static str = "Hands the next few waiting messages of confirmed notices to the outbox, within quiet hours and the day's cap. System only.";
    const PERMISSION: &'static str = "crm:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = FeedInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: FeedInput) -> Result<Value, CommandError> {
        // First what is on its way to somebody closed: the write that said no may
        // have found it in the sender's hands.
        let late = closed_unsent(self.db.read().await?.conn()).await?;
        if !late.is_empty() {
            let mut tx = self.db.write(Self::NAME).await?;
            // None: all of them are in the sender's hands still.
            if take_back(tx.conn(), ctx).await? > 0 {
                audit(&mut tx, ctx, "late", "crm.message.taken_back").await?;
                tx.commit().await?;
            }
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let waiting: Vec<(String, String, String, String, String)> = sqlx::query_as(
            "SELECT t.notice_id, t.business_id, t.channel, n.kind, n.body
             FROM crm_notice_to t JOIN crm_notice n ON n.id = t.notice_id
             WHERE t.state = 'waiting' ORDER BY n.created_at, t.rowid LIMIT ?",
        )
        .bind(BATCH)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        if waiting.is_empty() {
            return Ok(json!({"queued": 0}));
        }
        // Everybody waits: whose number that row closed, nobody knows.
        if let Some(held) = held(tx.conn()).await? {
            tracing::warn!(
                rows = held.rows.len(),
                waiting = held.waiting,
                "notices wait"
            );
            return Ok(json!({"queued": 0, "held": held}));
        }
        let settings = load_settings(tx.conn()).await?;
        let service = clients(tx.conn(), Kind::Service).await?;
        let offer = clients(tx.conn(), Kind::Offer).await?;
        let (mut queued, mut changed) = (0usize, Vec::new());
        for (notice, business, channel, kind, body) in waiting {
            let list = if kind == "offer" { &offer } else { &service };
            // Whoever is no longer a client, said no or changed channel
            // since the confirmation is dropped, not redirected.
            let found = list
                .iter()
                .find(|c| c.id == business)
                .ok_or("changed")
                .and_then(|c| message(c, &body, &settings))
                .and_then(|m| {
                    if m.0 == channel {
                        Ok(m)
                    } else {
                        Err("changed")
                    }
                });
            let (state, why, outbox_id) = match found {
                Ok((channel, to, text)) => {
                    // Quiet hours or a full day: the rest keep waiting.
                    if direct::limits(tx.conn(), &settings, ctx.clock.now())
                        .await
                        .is_err()
                    {
                        break;
                    }
                    let id = direct::queue(tx.conn(), ctx, SOURCE, channel, &to, &text).await?;
                    queued += 1;
                    ("queued", None, Some(id))
                }
                Err(why) => ("left", Some(why), None),
            };
            let this = Find::all()
                .eq("notice_id", notice.clone())
                .eq("business_id", business)
                .eq("state", "waiting");
            let now = [
                ("state", json!(state)),
                ("why", json!(why)),
                ("outbox_id", json!(outbox_id)),
            ];
            if tx.set_rows(&to_table(), &this, &now).await? != 1 {
                // Unmarked, the same person would be sent it again.
                return Err(other(anyhow::anyhow!("a notice's receiver isn't there")));
            }
            changed.push(notice);
        }
        changed.dedup();
        for notice in changed {
            audit(&mut tx, ctx, &notice, "crm.notice.fed").await?;
        }
        tx.commit().await?;
        Ok(json!({"queued": queued}))
    }
}

// ------------------------------------------------------------------- stop

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoticeKey {
    pub key: String,
}

pub struct Stop {
    db: Db,
}

#[async_trait]
impl Command for Stop {
    const NAME: &'static str = "crm.notice.stop";
    const DESCRIPTION: &'static str = "Stops a notice: whoever still waits gets nothing. A message already handed to the outbox still goes.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoticeKey;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: NoticeKey) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let waiting = Find::all()
            .eq("notice_id", input.key.clone())
            .eq("state", "waiting");
        let now = [("state", json!("stopped"))];
        let stopped = tx.set_rows(&to_table(), &waiting, &now).await?;
        if stopped > 0 {
            audit(&mut tx, ctx, &input.key, "crm.notice.stopped").await?;
            tx.commit().await?;
        }
        Ok(json!({"stopped": stopped}))
    }
}

// ----------------------------------------------------------------- result

pub struct Result_ {
    db: Db,
}

#[async_trait]
impl Command for Result_ {
    const NAME: &'static str = "crm.notice.result";
    const DESCRIPTION: &'static str = "Who got a notice and who did not: waiting, stopped, left out and why, queued, handed to the provider, or failed. Without a key, the latest notice.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = LatestKey;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: LatestKey) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut read: Read = self.db.read().await?;
        let key = match input.key {
            Some(key) => Some(key),
            None => sqlx::query_scalar(
                "SELECT id FROM crm_notice ORDER BY created_at DESC, rowid DESC LIMIT 1",
            )
            .fetch_optional(read.conn())
            .await
            .map_err(anyhow::Error::from)?,
        };
        // Gone from the outbox: taken back after a "no" (`take_back`).
        // `failed` with its delivery unknown may have arrived: not said to have failed.
        let rows: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
            "SELECT t.business_id, CASE WHEN json_valid(b.data)
                         THEN COALESCE(json_extract(b.data, '$.name'), '') ELSE '' END, t.channel,
                    CASE WHEN t.state = 'queued' AND o.status = 'failed'
                              AND o.delivery = 'unknown' THEN 'unknown'
                         WHEN t.state = 'queued' AND o.id IS NULL
                              AND t.outbox_id IS NOT NULL THEN 'left'
                         WHEN t.state = 'queued' THEN COALESCE(o.status, 'sent')
                         ELSE t.state END,
                    CASE WHEN t.state = 'queued' AND o.id IS NULL
                              AND t.outbox_id IS NOT NULL THEN 'do_not_contact'
                         ELSE t.why END
             FROM crm_notice_to t
             LEFT JOIN crm_crm_business b ON b.id = t.business_id
             LEFT JOIN outbox o ON o.id = t.outbox_id
             WHERE t.notice_id = ?
             ORDER BY 2",
        )
        .bind(&key)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(business, name, channel, state, why)| {
                json!({"business": business, "name": name, "channel": channel, "state": state, "why": why})
            })
            .collect();
        let held = held(read.conn()).await?;
        Ok(json!({ "key": key, "messages": rows, "held": held }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LatestKey {
    #[serde(default)]
    pub key: Option<String>,
}
