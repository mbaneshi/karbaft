//! One service notice to several clients: the person picks them, reads the
//! preview, confirms once. A client is a business with a deal at payment
//! received or later, or one the build names as a client another way (a site
//! we run for it). Offers and campaigns are not this: the text is a notice
//! about a service the client already has.
//!
//! It goes through the one door for a message that is not a draft
//! ([`crate::direct`]): a business that said no is closed, quiet hours and
//! the daily cap apply, and an SMS carries the opt-out line.
//!
//! One row per notice and business, written in the transaction that queues
//! the message, so sending the same notice again reaches only those it has
//! not reached. The rows hold no number and no chat id. The outbox itself
//! can send a message twice if the server stops between the provider's yes
//! and our mark.

use crate::direct;
use crate::outreach::{APPROVE_PERMISSION, TS, other, queued_body};
use crate::payments::person;
use crate::said_no::closed;
use crate::{Channel, load_settings};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, ModuleBuilder, Read,
    SqliteConnection, Value, anyhow, async_trait, json, normalize_ir_mobile, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_notice (
        id TEXT PRIMARY KEY,
        body TEXT NOT NULL,
        created_at TEXT NOT NULL,
        created_by TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS crm_notice_to (
        notice_id TEXT NOT NULL,
        business_id TEXT NOT NULL,
        channel TEXT NOT NULL,
        outbox_id TEXT NOT NULL,
        PRIMARY KEY (notice_id, business_id)
    );
    CREATE TABLE IF NOT EXISTS crm_notice_price (
        one INTEGER PRIMARY KEY CHECK (one = 1),
        sms_part_rial INTEGER NOT NULL
    );";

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

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.setup(SETUP);
    m.command_with(|db| ClientList { db });
    m.command_with(|db| Preview { db });
    m.command_with(|db| SendNotice { db });
    m.command_with(|db| Result_ { db });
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

async fn clients(conn: &mut SqliteConnection) -> Result<Vec<Client>, CommandError> {
    let mut ids: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(json_extract(data, '$.business') AS TEXT) FROM crm_crm_opportunity
         WHERE json_extract(data, '$.stage') IN
             ('payment_received', 'onboarding', 'delivered', 'active', 'won')
           AND json_extract(data, '$.business') IS NOT NULL",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    if let Some(more) = OTHER_CLIENTS.get() {
        ids.extend(more(conn).await?);
    }
    ids.sort();
    ids.dedup();
    let closed = closed(conn).await?;
    let mut out = Vec::new();
    for id in ids {
        let row: Option<String> =
            sqlx::query_scalar("SELECT data FROM crm_crm_business WHERE id = ?")
                .bind(&id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(other)?;
        let Some(row) = row else { continue };
        let business: Value = serde_json::from_str(&row).map_err(other)?;
        let contacts: Vec<String> = sqlx::query_scalar(
            "SELECT data FROM crm_crm_contact WHERE json_extract(data, '$.business') = ?
             ORDER BY created_at, id",
        )
        .bind(&id)
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?;
        let contacts = contacts
            .iter()
            .map(|c| serde_json::from_str(c).map_err(other))
            .collect::<Result<Vec<Value>, _>>()?;
        out.push(Client {
            way: if closed.businesses.contains(&id) {
                Err("do_not_contact")
            } else {
                way(&business, &contacts, &closed)
            },
            name: text(&business, "name"),
            category: text(&business, "category"),
            id,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

/// Bale to the first contact who wrote to the bot, else SMS to the first
/// mobile number: a contact's, then the business's own.
fn way(
    business: &Value,
    contacts: &[Value],
    closed: &crate::said_no::Closed,
) -> Result<(&'static str, String), &'static str> {
    if let Some(chat) = contacts
        .iter()
        .map(|c| text(c, "bale_id"))
        .find(|c| !c.is_empty())
    {
        return Ok(("bale", chat));
    }
    contacts
        .iter()
        .chain([business])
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
    let body = body.replace("{name}", &client.name);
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
pub struct NoInput {}

pub struct ClientList {
    db: Db,
}

#[async_trait]
impl Command for ClientList {
    const NAME: &'static str = "crm.notice.clients";
    const DESCRIPTION: &'static str = "The clients a service notice can go to: name, trade, by which channel, or why not. No number.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: NoInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut read: Read = self.db.read().await?;
        let list: Vec<Value> = clients(read.conn())
            .await?
            .iter()
            .map(|c| {
                json!({"business": c.id, "name": c.name, "category": c.category,
                    "channel": c.way.as_ref().ok().map(|w| w.0), "why": c.way.as_ref().err()})
            })
            .collect();
        Ok(json!({"clients": list, "sms_part_rial": stored_price(read.conn()).await?}))
    }
}

// ---------------------------------------------------------------- preview

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewInput {
    /// The notice; `{name}` is filled with the business's name.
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
    const DESCRIPTION: &'static str = "What a service notice would send and to whom, with who is left out and why and about what the SMS costs. Writes nothing.";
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
        for c in clients(read.conn()).await? {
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
        Ok(json!({"recipients": to, "left_out": left, "sms_parts": parts, "cost_rial": cost}))
    }
}

// ------------------------------------------------------------------- send

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    /// Made by the screen for this notice; the same key again reaches only
    /// those the notice has not reached.
    pub key: String,
    pub body: String,
    pub businesses: Vec<String>,
    #[serde(default)]
    pub sms_part_rial: Option<i64>,
}

pub struct SendNotice {
    db: Db,
}

#[async_trait]
impl Command for SendNotice {
    const NAME: &'static str = "crm.notice.send";
    const DESCRIPTION: &'static str = "A person sends a previewed service notice to the chosen clients by Bale or SMS. Clients who said no are left out. Over the day's cap the rest stay unsent; send again with the same key.";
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
        let settings = load_settings(tx.conn()).await?;
        let before: Option<String> = sqlx::query_scalar("SELECT body FROM crm_notice WHERE id = ?")
            .bind(&input.key)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
        match before {
            // A key names one text.
            Some(old) if old != body => {
                return Err(invalid("key", "این کلید برای متن دیگری است"));
            }
            Some(_) => {}
            None => {
                sqlx::query(
                    "INSERT INTO crm_notice (id, body, created_at, created_by) VALUES (?, ?, ?, ?)",
                )
                .bind(&input.key)
                .bind(&body)
                .bind(ctx.clock.now().format(TS).to_string())
                .bind(&ctx.actor.sub)
                .execute(tx.conn())
                .await
                .map_err(other)?;
            }
        }
        if let Some(p) = input.sms_part_rial {
            sqlx::query(
                "INSERT INTO crm_notice_price (one, sms_part_rial) VALUES (1, ?)
                 ON CONFLICT (one) DO UPDATE SET sms_part_rial = excluded.sms_part_rial",
            )
            .bind(p)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        }
        let done: Vec<String> =
            sqlx::query_scalar("SELECT business_id FROM crm_notice_to WHERE notice_id = ?")
                .bind(&input.key)
                .fetch_all(tx.conn())
                .await
                .map_err(other)?;
        let (mut queued, mut left) = (0usize, Vec::new());
        for c in clients(tx.conn()).await? {
            if !input.businesses.contains(&c.id) || done.contains(&c.id) {
                continue;
            }
            let (channel, to, text) = match message(&c, &body, &settings) {
                Ok(m) => m,
                Err(why) => {
                    left.push(json!({"business": c.id, "name": c.name, "why": why}));
                    continue;
                }
            };
            if let Err(why) = direct::limits(tx.conn(), &settings, ctx.clock.now()).await {
                left.push(json!({"business": c.id, "name": c.name, "why": why}));
                continue;
            }
            let outbox_id = direct::queue(tx.conn(), ctx, SOURCE, channel, &to, &text).await?;
            sqlx::query(
                "INSERT INTO crm_notice_to (notice_id, business_id, channel, outbox_id)
                 VALUES (?, ?, ?, ?)",
            )
            .bind(&input.key)
            .bind(&c.id)
            .bind(channel)
            .bind(&outbox_id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
            queued += 1;
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "crm_notice",
                entity_id: &input.key,
                event: "crm.notice.sent",
                changed: &["recipients"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"queued": queued, "already": done.len(), "left_out": left}))
    }
}

// ----------------------------------------------------------------- result

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResultInput {
    pub key: String,
}

pub struct Result_ {
    db: Db,
}

#[async_trait]
impl Command for Result_ {
    const NAME: &'static str = "crm.notice.result";
    const DESCRIPTION: &'static str =
        "What became of each message of a notice: waiting, handed to the provider, or failed.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ResultInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ResultInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let mut read: Read = self.db.read().await?;
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT COALESCE(json_extract(b.data, '$.name'), ''), t.channel,
                    COALESCE(o.status, 'sent')
             FROM crm_notice_to t
             LEFT JOIN crm_crm_business b ON b.id = t.business_id
             LEFT JOIN outbox o ON o.id = t.outbox_id
             WHERE t.notice_id = ?
             ORDER BY 1",
        )
        .bind(&input.key)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(name, channel, state)| json!({"name": name, "channel": channel, "state": state}))
            .collect();
        Ok(json!({ "messages": rows }))
    }
}
