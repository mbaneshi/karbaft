//! Cart and order (shop step 2): the records, what happens inside their
//! create transaction, and the rules the database itself holds.
//!
//! **The generated writes.** `shop_order.intake` cannot be replaced, and
//! `shop_order.create` and `.update` exist beside it, so the rules are not in
//! a command of ours:
//!
//! - every create (visitor's or a person's) runs [`Order::on_created`],
//!   which takes prices from the catalogue, adds delivery, numbers the
//!   order and refuses a create that brings a number, a state or a total;
//! - every later write, ours or the generated `update`, passes the trigger
//!   in [`SETUP`]: only the allowed state moves, and the number, token,
//!   lines, amounts and payment method never change.
//!
//! The address of an order's status page is `/orders/{token}`. The token is
//! made by the server and is not stored: the row keeps its SHA-256, so no
//! export, list, event or agent answer holds it. The form's one-time key is
//! kept the same way.
//!
//! An order is personal data: the buyer's name, mobile, address, postal
//! code and note are never audited, never marked for an agent and never in
//! the owner's alert. `shop_order.retention` (`order_commands`) runs daily
//! and blanks them on finished orders older than the period the shop's
//! settings give; with none set, they are kept.

use crate::address;
use crate::attributes::fold;
use crate::cart::{self, Problem};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Column, CommandError, Ctx, Currency, Entity, FieldErrors, Lang, Money, SideTable,
    SqliteConnection, Value, anyhow, base_lang_in, country_in, currency_in, display_money, jalali,
    json, mobile_in, notify, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The first order of a site.
const FIRST_NUMBER: i64 = 1001;
/// Claims one order takes; more is noise.
pub(crate) const MAX_CLAIMS: i64 = 5;
/// Bytes of the status token and of the form's one-time key; each is written
/// as twice as many hex letters.
pub const TOKEN_BYTES: usize = 24;

/// The order's own tables, unique fields and the guard on every write.
///
/// The counter is its own row so a deleted order's number is never given
/// again. The guard passes the one write that fills a new row (its number
/// is still 0 then).
pub(crate) const SETUP: &str = "
    CREATE INDEX IF NOT EXISTS shop_shop_order_token_ix
        ON shop_shop_order (json_extract(data, '$.token_hash'));
    CREATE INDEX IF NOT EXISTS shop_shop_order_key_ix
        ON shop_shop_order (json_extract(data, '$.key_hash'));
    CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_settings_key_uq
        ON shop_shop_settings (json_extract(data, '$.key'));
    -- The claims already written into their order's history.
    CREATE TABLE IF NOT EXISTS shop_claim_noted (claim TEXT PRIMARY KEY);
    -- Orders a command of this module is moving, only inside its own
    -- transaction: nothing else changes where an order stands.
    CREATE TABLE IF NOT EXISTS shop_order_move (id TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS shop_order_counter (
        id INTEGER PRIMARY KEY CHECK (id = 1), last INTEGER NOT NULL);
    CREATE TRIGGER IF NOT EXISTS shop_shop_order_guard_3
    BEFORE UPDATE OF data ON shop_shop_order
    WHEN json_extract(OLD.data, '$.number') > 0 AND (
        json_extract(NEW.data, '$.number') IS NOT json_extract(OLD.data, '$.number')
        OR json_extract(NEW.data, '$.token_hash') IS NOT json_extract(OLD.data, '$.token_hash')
        OR json_extract(NEW.data, '$.key_hash') IS NOT json_extract(OLD.data, '$.key_hash')
        OR json_extract(NEW.data, '$.lines') IS NOT json_extract(OLD.data, '$.lines')
        OR json_extract(NEW.data, '$.items_rial') IS NOT json_extract(OLD.data, '$.items_rial')
        OR json_extract(NEW.data, '$.delivery_name') IS NOT json_extract(OLD.data, '$.delivery_name')
        OR json_extract(NEW.data, '$.delivery_rial') IS NOT json_extract(OLD.data, '$.delivery_rial')
        OR json_extract(NEW.data, '$.total_rial') IS NOT json_extract(OLD.data, '$.total_rial')
        OR json_extract(NEW.data, '$.payment_method') IS NOT json_extract(OLD.data, '$.payment_method')
        OR json_extract(NEW.data, '$.placed_at') IS NOT json_extract(OLD.data, '$.placed_at')
        OR (json_extract(NEW.data, '$.state') IS NOT json_extract(OLD.data, '$.state')
            AND (json_extract(OLD.data, '$.state') || '>' || json_extract(NEW.data, '$.state'))
                NOT IN ('new>confirmed', 'confirmed>packed', 'packed>sent', 'packed>delivered',
                        'sent>delivered', 'new>cancelled', 'confirmed>cancelled',
                        'packed>cancelled', 'sent>cancelled',
                        -- One step back, `shop_order.step_back`.
                        'confirmed>new', 'packed>confirmed', 'sent>packed', 'delivered>sent',
                        'delivered>packed'))
        OR (json_extract(NEW.data, '$.state') = 'cancelled'
            AND json_extract(OLD.data, '$.state') <> 'cancelled'
            AND coalesce(json_extract(NEW.data, '$.cancel_reason'), '') = '')
        OR (json_extract(NEW.data, '$.payment_state') IS NOT json_extract(OLD.data, '$.payment_state')
            AND (json_extract(OLD.data, '$.payment_state') || '>' || json_extract(NEW.data, '$.payment_state'))
                NOT IN ('unpaid>claimed', 'unpaid>paid', 'claimed>paid', 'paid>refunded',
                        'paid>claimed', 'paid>unpaid')
            -- A cancelled order's claim is closed: returned, or nothing came.
            AND NOT (json_extract(OLD.data, '$.state') = 'cancelled'
                     AND json_extract(OLD.data, '$.payment_state') = 'claimed'
                     AND json_extract(NEW.data, '$.payment_state') IN ('refunded', 'unpaid')))
        OR ((json_extract(NEW.data, '$.state') IS NOT json_extract(OLD.data, '$.state')
             OR json_extract(NEW.data, '$.payment_state') IS NOT json_extract(OLD.data, '$.payment_state')
             -- The reasons the history shows.
             OR json_extract(NEW.data, '$.backs') IS NOT json_extract(OLD.data, '$.backs'))
            AND NOT EXISTS (SELECT 1 FROM shop_order_move WHERE id = NEW.id))
        OR coalesce(json_extract(NEW.data, '$.token'), '') <> ''
        OR coalesce(json_extract(NEW.data, '$.key'), '') <> ''
    )
    BEGIN
        SELECT CASE
            WHEN json_extract(NEW.data, '$.total_rial') IS NOT json_extract(OLD.data, '$.total_rial')
            THEN RAISE(ABORT, 'field.locked:total_rial')
            WHEN json_extract(NEW.data, '$.items_rial') IS NOT json_extract(OLD.data, '$.items_rial')
            THEN RAISE(ABORT, 'field.locked:items_rial')
            WHEN json_extract(NEW.data, '$.delivery_rial') IS NOT json_extract(OLD.data, '$.delivery_rial')
            THEN RAISE(ABORT, 'field.locked:delivery_rial')
            WHEN json_extract(NEW.data, '$.lines') IS NOT json_extract(OLD.data, '$.lines')
            THEN RAISE(ABORT, 'field.locked:lines')
            WHEN json_extract(NEW.data, '$.state') IS NOT json_extract(OLD.data, '$.state')
            THEN RAISE(ABORT, 'field.locked:state')
            WHEN json_extract(NEW.data, '$.payment_state') IS NOT json_extract(OLD.data, '$.payment_state')
            THEN RAISE(ABORT, 'field.locked:payment_state')
            ELSE RAISE(ABORT, 'shop_order.guard')
        END;
    END;
    -- The currency an order was placed in never changes (ADR 0003: an amount is
    -- stored next to its currency; an order without the field is rial).
    CREATE TRIGGER IF NOT EXISTS shop_shop_order_guard_currency
    BEFORE UPDATE OF data ON shop_shop_order
    WHEN json_extract(OLD.data, '$.number') > 0
        AND coalesce(json_extract(NEW.data, '$.currency'), '')
            IS NOT coalesce(json_extract(OLD.data, '$.currency'), '')
    BEGIN
        SELECT RAISE(ABORT, 'field.locked:currency');
    END;
    -- Its earlier names; the guard above is in place before they go.
    DROP TRIGGER IF EXISTS shop_shop_order_guard_2;
    DROP TRIGGER IF EXISTS shop_shop_order_guard;";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["تازه", "تأیید شد", "بسته‌بندی شد", "فرستاده شد", "تحویل شد", "لغو شد"]))]
pub enum OrderState {
    #[default]
    New,
    Confirmed,
    Packed,
    Sent,
    Delivered,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پرداخت‌نشده", "پرداخت اعلام شد", "پرداخت شد", "بازپرداخت شد"]))]
pub enum PaymentState {
    #[default]
    Unpaid,
    Claimed,
    Paid,
    Refunded,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["در محل", "کارت به کارت"]))]
pub enum PaymentMethod {
    #[default]
    OnDelivery,
    Card,
}

/// What `shop_order.step_back` takes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["مرحلهٔ سفارش", "تأیید پرداخت"]))]
pub enum Step {
    State,
    Payment,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["step", "reason", "version"]))]
pub struct StepBack {
    /// The order's version this step back made: its line in the history.
    #[schemars(extend("x-label" = "نسخه"))]
    pub version: i64,
    #[schemars(extend("x-label" = "چه چیزی"))]
    pub step: Step,
    #[schemars(extend("x-label" = "دلیل", "x-widget" = "text"))]
    pub reason: String,
}

/// One bought product, as it was when the order was placed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["name", "qty", "price_rial", "total_rial", "slug"]))]
pub struct OrderLine {
    #[schemars(extend("x-label" = "نشانی کالا", "x-widget" = "text"))]
    pub slug: String,
    #[schemars(extend("x-label" = "نام کالا", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "قیمت هر عدد", "x-money" = true))]
    pub price_rial: i64,
    #[schemars(extend("x-label" = "تعداد"))]
    pub qty: u32,
    #[schemars(extend("x-label" = "جمع", "x-money" = true))]
    pub total_rial: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "title", "state", "payment_state", "payment_method", "lines", "items_rial",
        "delivery_name", "delivery_rial", "total_rial", "name", "mobile", "province", "city",
        "address", "postal_code", "note", "cancel_reason", "tracking_code"
    ],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "سفارش‌هایی که خریداران از سایت ثبت کرده‌اند."
))]
pub struct Order {
    /// «سفارش ۱۰۰۱»: what lists show. Never the buyer's name.
    #[serde(default)]
    #[schemars(extend("x-label" = "سفارش", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "شماره", "x-hidden" = true))]
    pub number: i64,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub state: OrderState,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت پرداخت"))]
    pub payment_state: PaymentState,
    #[serde(default)]
    #[schemars(extend("x-label" = "روش پرداخت"))]
    pub payment_method: PaymentMethod,
    #[serde(default)]
    #[schemars(extend("x-label" = "کالاها"))]
    pub lines: Vec<OrderLine>,
    #[serde(default)]
    #[schemars(extend("x-label" = "جمع کالاها", "x-money" = true))]
    pub items_rial: i64,
    #[serde(default)]
    #[schemars(length(max = 60), extend("x-label" = "روش ارسال", "x-widget" = "text"))]
    pub delivery_name: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "هزینهٔ ارسال", "x-money" = true))]
    pub delivery_rial: i64,
    #[serde(default)]
    #[schemars(extend("x-label" = "مبلغ کل", "x-money" = true))]
    pub total_rial: i64,
    // What the buyer typed. Lengths only here: the hook says what is required,
    // because retention empties these and the row must stay valid.
    #[serde(default)]
    #[schemars(length(max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "موبایل", "x-widget" = "text", "x-type" = "phone"))]
    pub mobile: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "استان", "x-widget" = "text"))]
    pub province: String,
    #[serde(default)]
    #[schemars(length(max = 60), extend("x-label" = "شهر", "x-widget" = "text"))]
    pub city: String,
    #[serde(default)]
    #[schemars(length(max = 400), extend("x-label" = "نشانی", "x-widget" = "textarea"))]
    pub address: String,
    #[serde(default)]
    #[schemars(length(max = 20), extend("x-label" = "کد پستی", "x-widget" = "text"))]
    pub postal_code: String,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "توضیح خریدار", "x-widget" = "textarea"))]
    pub note: String,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "دلیل لغو", "x-widget" = "text"))]
    pub cancel_reason: String,
    /// The postal tracking number, if the shop gave one when it sent the
    /// parcel. The buyer's order page shows it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(length(max = 40), extend("x-label" = "کد رهگیری مرسوله", "x-widget" = "text"))]
    pub tracking_code: String,
    /// The currency the amounts are in, as a code (`EUR`): written when the
    /// order is placed, from the site's currency; absent means rial. Every
    /// `*_rial` amount of the order is minor units of it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(length(max = 3), extend("x-label" = "ارز", "x-hidden" = true))]
    pub currency: String,
    /// The order has been marked sent: stepping back from delivered goes there.
    #[serde(default)]
    #[schemars(extend("x-label" = "فرستاده شده", "x-hidden" = true))]
    pub was_sent: bool,
    /// Each step taken back, with its reason.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(extend("x-label" = "برگشت‌ها", "x-hidden" = true))]
    pub backs: Vec<StepBack>,
    /// The cart as posted (`slug:qty,...`); emptied once read into `lines`.
    #[serde(default)]
    #[schemars(length(max = 2500), extend("x-label" = "فهرست سبد", "x-widget" = "text", "x-hidden" = true))]
    pub items: String,
    /// The chosen delivery method's id, as posted.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "ارسال انتخابی", "x-widget" = "text", "x-hidden" = true))]
    pub delivery: String,
    /// The totals the form showed (`{delivery id}={rial};...`); a total that
    /// is no longer true is not taken. Emptied once compared.
    #[serde(default)]
    #[schemars(length(max = 4000), extend("x-label" = "جمع نشان‌داده‌شده", "x-widget" = "text", "x-hidden" = true))]
    pub quoted: String,
    /// The consent tick as posted; emptied once recorded.
    #[serde(default)]
    #[schemars(length(max = 8), extend("x-label" = "تیک پذیرش", "x-widget" = "text", "x-hidden" = true))]
    pub agree: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "متن پذیرفته‌شده", "x-widget" = "text", "x-hidden" = true))]
    pub agreed_to: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان پذیرش", "x-widget" = "text", "x-hidden" = true))]
    pub agreed_at: Option<String>,
    /// The secret in `/orders/{token}`, as the server sends it in; emptied
    /// in the same transaction.
    #[serde(default)]
    #[schemars(length(max = 48), extend("x-label" = "کلید پیگیری", "x-widget" = "text", "x-hidden" = true))]
    pub token: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "اثر کلید پیگیری", "x-widget" = "text", "x-hidden" = true))]
    pub token_hash: String,
    /// The form's one-time key: it only recognises a second submit. Emptied
    /// like `token`.
    #[serde(default)]
    #[schemars(length(max = 48), extend("x-label" = "کلید فرم", "x-widget" = "text", "x-hidden" = true))]
    pub key: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "اثر کلید فرم", "x-widget" = "text", "x-hidden" = true))]
    pub key_hash: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان ثبت", "x-widget" = "text", "x-hidden" = true))]
    pub placed_at: Option<String>,
    /// The day a cancelled order's money was given back (`YYYY-MM-DD`).
    #[serde(default)]
    #[schemars(length(max = 10), extend("x-label" = "روز برگشت پول", "x-widget" = "text", "x-hidden" = true))]
    pub returned_on: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان پاک شدن مشخصات", "x-widget" = "text", "x-hidden" = true))]
    pub blanked_at: Option<String>,
}

/// What is stored of a token or a key: its SHA-256 in hex, or nothing for
/// nothing.
pub fn hash(secret: &str) -> String {
    if secret.is_empty() {
        return String::new();
    }
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The shape of a token or a key: 48 hex letters.
pub fn is_token(text: &str) -> bool {
    text.len() == TOKEN_BYTES * 2 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Refuses any text over its limit. The schema holds the same limits, but
/// what a visitor may send is not left to it alone.
fn within(fields: &[(&str, &str, usize)]) -> anyhow::Result<()> {
    let over: Vec<(&str, &str)> = fields
        .iter()
        .filter(|(_, text, max)| text.chars().count() > *max)
        .map(|(field, ..)| (*field, "maxLength"))
        .collect();
    if over.is_empty() {
        Ok(())
    } else {
        Err(refuse(&over))
    }
}

/// Field errors as a hook can return them (the server shows them under
/// their fields); `fields` are `(field, code)`.
fn refuse(fields: &[(&str, &str)]) -> anyhow::Error {
    let mut errors = FieldErrors::default();
    for (field, code) in fields {
        errors.insert(
            format!("/data/{field}"),
            (*code).to_owned(),
            format!("refused: {code}"),
        );
    }
    anyhow::Error::new(CommandError::Invalid(errors))
}

/// Agents never place an order or say one was paid, not even through the
/// intake command, which runs without approval.
fn no_agents(ctx: &Ctx) -> anyhow::Result<()> {
    if ctx.actor.kind == ActorKind::Agent {
        return Err(anyhow::Error::new(CommandError::Forbidden {
            reason: "an agent does not place or confirm orders".to_owned(),
        }));
    }
    Ok(())
}

/// Now, as the store writes its timestamps.
pub(crate) fn timestamp(ctx: &Ctx) -> String {
    to_db(ctx.clock.now())
}

// Why direct (`shop_order_move`, the two writes below): the table has the shape of a side table,
// but the claim's creation hook moves an order too and holds a connection, no kernel handle. Both
// go when that hook goes.
/// Lets the order's state and payment change until [`moved`], in the same
/// transaction.
pub(crate) async fn moving(tx: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
    sqlx::query("INSERT OR IGNORE INTO shop_order_move (id) VALUES (?)")
        .bind(id)
        .execute(tx)
        .await?;
    Ok(())
}

pub(crate) async fn moved(tx: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM shop_order_move WHERE id = ?")
        .bind(id)
        .execute(tx)
        .await?;
    Ok(())
}

/// Writes a record the hook finished, on the create's own transaction.
async fn save<T: Serialize>(
    tx: &mut SqliteConnection,
    table: &'static str,
    id: &str,
    record: &T,
    search: &str,
) -> anyhow::Result<()> {
    // Why direct (the two records below): a record finishing itself inside its creation hook. How
    // it could go: `Entity::fill` sets the program's fields before the one write. The claim's are
    // read from its order, so that is near; the order's number also needs the counter, and its
    // lines the cart's reads, which a `RecordHook` does not have.
    let data = serde_json::to_string(&serde_json::to_value(record)?)?;
    let sql = match table {
        "shop_shop_order" => "UPDATE shop_shop_order SET data = ?, search_key = ? WHERE id = ?",
        _ => "UPDATE shop_shop_payment_claim SET data = ?, search_key = ? WHERE id = ?",
    };
    sqlx::query(sql)
        .bind(data)
        .bind(search)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

impl Entity for Order {
    const TYPE: &'static str = "shop_order";
    const LABEL: &'static str = "سفارش";
    const LABEL_PLURAL: &'static str = "سفارش‌ها";
    const TITLE_FIELD: &'static str = "title";
    /// Removing an order is the owner's; working on one does not include it.
    const DELETE_APART: bool = true;
    const INTAKE_FIELDS: &'static [&'static str] = &[
        "items",
        "delivery",
        "quoted",
        "payment_method",
        "name",
        "mobile",
        "province",
        "city",
        "address",
        "postal_code",
        "note",
        "agree",
        "key",
        // The server's own: it overwrites whatever a form sends here.
        "token",
    ];
    /// Nothing the buyer typed (K6), and no amount: the create is logged
    /// before the hook has computed them.
    const AUDIT_VALUES: &'static [&'static str] = &["state", "payment_state", "payment_method"];
    /// Only gives the type its `erase` command: not a period anything is
    /// blanked by. The shop's `blank_after_days` is that.
    const RETENTION_DAYS: Option<u32> = Some(36_500);
    /// ON PURPOSE A CONDITION THAT SELECTS NOTHING. DO NOT "FIX" IT.
    ///
    /// The kernel's sweep deletes whole rows. An order must keep its number,
    /// lines and totals (the store's own books) and lose only what says who
    /// bought, which the sweep cannot do. So the sweep is told to take no
    /// order, and `shop_order.retention` blanks the buyer's fields. Removing
    /// this line would make the sweep delete orders.
    const RETENTION_WHERE: Option<&'static str> = Some("1 = 0");

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        no_agents(ctx)?;
        let mut order: Order = serde_json::from_value(data.clone())?;
        within(&[
            ("name", &order.name, 80),
            ("mobile", order.mobile.as_deref().unwrap_or(""), 20),
            ("province", &order.province, 40),
            ("city", &order.city, 60),
            ("address", &order.address, 400),
            ("postal_code", &order.postal_code, 20),
            ("note", &order.note, 500),
            ("items", &order.items, 2500),
            ("delivery", &order.delivery, 64),
            ("quoted", &order.quoted, 4000),
            ("agree", &order.agree, 8),
            ("token", &order.token, TOKEN_BYTES * 2),
            ("key", &order.key, TOKEN_BYTES * 2),
        ])?;
        // A create brings no number, state or amount of its own.
        if order.number != 0
            || order.state != OrderState::New
            || order.payment_state != PaymentState::Unpaid
            || !order.lines.is_empty()
            || !order.returned_on.is_empty()
            || (order.items_rial, order.delivery_rial, order.total_rial) != (0, 0, 0)
            || !order.currency.is_empty()
        {
            return Err(refuse(&[("state", "computed")]));
        }

        let rule = address::of(country_in(tx).await?)?;
        let mut missing: Vec<(&str, &str)> = vec![];
        for (field, text, asked) in [
            ("name", &order.name, true),
            ("province", &order.province, !rule.regions.is_empty()),
            ("city", &order.city, true),
            ("address", &order.address, true),
        ] {
            if asked && text.trim().is_empty() {
                missing.push((field, "required"));
            }
        }
        match mobile_in(tx, order.mobile.as_deref().unwrap_or("")).await? {
            Some(mobile) => order.mobile = Some(mobile),
            None => missing.push(("mobile", "phone")),
        }
        order.postal_code = fold(&order.postal_code).trim().to_owned();
        if !order.postal_code.is_empty() {
            match rule.postcode(&order.postal_code) {
                Some(code) => order.postal_code = code,
                None => missing.push(("postal_code", "postal_code")),
            }
        }
        if !order.province.is_empty() && !rule.regions.contains(&order.province.as_str()) {
            missing.push(("province", "province"));
        }
        if order.agree.is_empty() {
            missing.push(("agree", "consent"));
        }
        if !missing.is_empty() {
            return Err(refuse(&missing));
        }

        // A visitor's order comes with both; a person's in the dashboard has
        // neither, so it has no status page.
        if ctx.actor.kind == ActorKind::Visitor && !(is_token(&order.key) && is_token(&order.token))
        {
            return Err(refuse(&[("key", "key")]));
        }
        order.key_hash = hash(&order.key);
        order.token_hash = hash(&order.token);
        order.key = String::new();
        order.token = String::new();
        // A second send of the same form. The server makes the same token for
        // the same content, so an equal hash means nothing differs.
        if !order.key_hash.is_empty() {
            let first: Option<String> = sqlx::query_scalar(
                "SELECT json_extract(data, '$.token_hash') FROM shop_shop_order
                 WHERE json_extract(data, '$.key_hash') = ? AND id != ? LIMIT 1",
            )
            .bind(&order.key_hash)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(first) = first {
                return Err(if first == order.token_hash {
                    refuse(&[("token", "again")])
                } else {
                    refuse(&[("key", "sent")])
                });
            }
        }

        let settings = cart::settings(tx).await?;
        if !settings.allows(order.payment_method) {
            return Err(refuse(&[("payment_method", "payment_method")]));
        }
        let delivery = cart::deliveries(tx)
            .await?
            .into_iter()
            .find(|d| d.id == order.delivery);
        let Some(delivery) = delivery else {
            return Err(refuse(&[("delivery", "delivery")]));
        };

        // Every name and price is the catalogue's, whatever the form said.
        let wanted = cart::parse_items(&order.items).map_err(|code| refuse(&[("items", code)]))?;
        let mut items_rial: i64 = 0;
        for (slug, qty) in wanted {
            let line = cart::line(tx, &slug, qty).await?;
            let code = match line.problem {
                Some(Problem::Gone) => Some("unknown"),
                Some(Problem::OutOfStock) => Some("stock"),
                Some(Problem::NoPrice) => Some("price"),
                None => None,
            };
            if let Some(code) = code {
                return Err(refuse(&[("items", code)]));
            }
            items_rial = items_rial
                .checked_add(line.total_rial)
                .ok_or_else(|| refuse(&[("items", "quantity")]))?;
            order.lines.push(OrderLine {
                slug,
                name: line.name,
                price_rial: line.price_rial,
                qty,
                total_rial: line.total_rial,
            });
        }
        order.items_rial = items_rial;
        let currency = currency_in(tx).await?;
        order.currency = match currency {
            Currency::IRR => String::new(),
            other => other.code().to_owned(),
        };
        let delivery_id = delivery.id;
        order.delivery_name = delivery.name;
        order.delivery_rial = delivery.price_rial;
        order.total_rial = items_rial
            .checked_add(delivery.price_rial)
            .ok_or_else(|| refuse(&[("items", "quantity")]))?;

        // The buyer agreed to the total the form showed: after a change of a
        // price the form comes back with the new one, to be sent again. A
        // visitor's order says what it was shown; a person's in the dashboard
        // comes from no form.
        if ctx.actor.kind == ActorKind::Visitor || !order.quoted.is_empty() {
            let agreed = format!("{}={}", delivery_id, order.total_rial);
            if !order.quoted.split(';').any(|shown| shown == agreed) {
                return Err(refuse(&[("quoted", "price")]));
            }
        }

        // Why direct (`shop_order_counter`): one statement adds to the stored number and reads it,
        // and the number is used at once; `append` gives no number back and a kernel set cannot
        // add.
        order.number = sqlx::query_scalar(
            "INSERT INTO shop_order_counter (id, last) VALUES (1, ?)
             ON CONFLICT(id) DO UPDATE SET last = last + 1 RETURNING last",
        )
        .bind(FIRST_NUMBER)
        .fetch_one(&mut *tx)
        .await?;
        order.title = format!(
            "سفارش {}",
            jalali::persian_digits(&order.number.to_string())
        );
        let now = timestamp(ctx);
        // No language on the request means the site's own, not Persian.
        let lang = match ctx.lang {
            Some(lang) => lang,
            None => base_lang_in(&mut *tx).await?,
        };
        let agreed_to = crate::order_pages::consent_text(Some(lang));
        // A record of consent with nothing in it is worse than no order.
        if agreed_to.is_empty() {
            return Err(anyhow::anyhow!("shop.order.agree has no text"));
        }
        order.agreed_to = agreed_to.to_owned();
        order.agreed_at = Some(now.clone());
        order.placed_at = Some(now);
        order.items = String::new();
        order.delivery = String::new();
        order.quoted = String::new();
        order.agree = String::new();
        order.cancel_reason = String::new();
        order.blanked_at = None;
        save(tx, "shop_shop_order", id, &order, &order.number.to_string()).await?;

        // The number and the total; nobody's name, mobile or address.
        notify::owner(
            tx,
            ctx,
            &format!(
                "{} تازه ثبت شد، جمع {}",
                order.title,
                display_money(Money::new(order.total_rial, currency), Lang::Fa)
            ),
        )
        .await?;
        Ok(())
    }

    /// Erasing an order erases its claims.
    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        // Why direct (claims leaving with their order): the kernel takes side rows and a
        // customer's records with a record, not one record type of a module with another. It goes
        // when a record can be declared to go with another.
        sqlx::query("DELETE FROM shop_shop_payment_claim WHERE json_extract(data, '$.order') = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "price_rial", "position", "active"],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "راه‌های رساندن سفارش به خریدار و هزینهٔ هر کدام."
))]
pub struct DeliveryMethod {
    #[schemars(length(min = 1, max = 60), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(range(min = 0, max = 1_000_000_000_000_i64), extend("x-label" = "هزینه", "x-money" = true))]
    pub price_rial: i64,
    #[schemars(range(min = 0), extend("x-label" = "ترتیب"))]
    pub position: i64,
    #[schemars(extend("x-label" = "فعال است", "x-labels" = ["فعال", "خاموش"]))]
    pub active: bool,
}

impl Entity for DeliveryMethod {
    const TYPE: &'static str = "shop_delivery_method";
    const LABEL: &'static str = "روش ارسال";
    const LABEL_PLURAL: &'static str = "روش‌های ارسال";
    const TITLE_FIELD: &'static str = "name";
    const AUDIT_VALUES: &'static [&'static str] = &["name", "price_rial", "position", "active"];
}

/// The one settings row, `key = "site"`. Online ordering is offered only
/// while a payment method is on here and a delivery method is active.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "on_delivery", "card", "card_number", "card_holder", "after_note", "blank_after_days"
    ],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "روش‌های پرداخت سفارش‌ها و پیام پس از ثبت."
))]
pub struct ShopSettings {
    #[schemars(extend("x-label" = "کلید", "x-widget" = "text", "x-hidden" = true))]
    pub key: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پرداخت در محل"))]
    pub on_delivery: bool,
    #[serde(default)]
    #[schemars(extend("x-label" = "کارت به کارت"))]
    pub card: bool,
    #[serde(default)]
    #[schemars(length(max = 30), extend("x-label" = "شمارهٔ کارت", "x-widget" = "text"))]
    pub card_number: String,
    #[serde(default)]
    #[schemars(length(max = 60), extend("x-label" = "به نام", "x-widget" = "text"))]
    pub card_holder: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "پیام پس از ثبت سفارش", "x-widget" = "textarea"))]
    pub after_note: String,
    /// Empty: buyers' details are kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 30, max = 3650), extend("x-label" = "پاک کردن مشخصات خریدار پس از (روز)"))]
    pub blank_after_days: Option<u32>,
}

/// The claims already written into their order's history, one row each. The
/// table is made by [`SETUP`], as before; this says what it holds.
pub(crate) fn claim_noted() -> SideTable {
    SideTable::new("shop_claim_noted")
        .key("claim", Column::Id)
        .kept_for_ever("an id only: says a claim's line is in the history")
}

/// Sixteen digits that are not all zeros and whose check digit holds, as on
/// every bank card: without such a number card payment is not offered.
pub(crate) fn real_card(number: &str) -> bool {
    let number: String = fold(number)
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .collect();
    number.len() == 16
        && number.bytes().all(|b| b.is_ascii_digit())
        && number.bytes().any(|b| b != b'0')
        && number
            .bytes()
            .rev()
            .enumerate()
            .map(|(i, b)| {
                let d = u32::from(b - b'0') * (1 + u32::from(i % 2 == 1));
                if d > 9 { d - 9 } else { d }
            })
            .sum::<u32>()
            % 10
            == 0
}

impl ShopSettings {
    pub fn allows(&self, method: PaymentMethod) -> bool {
        match method {
            PaymentMethod::OnDelivery => self.on_delivery,
            PaymentMethod::Card => self.card && real_card(&self.card_number),
        }
    }
}

impl Entity for ShopSettings {
    const TYPE: &'static str = "shop_settings";
    const LABEL: &'static str = "تنظیمات فروش";
    const LABEL_PLURAL: &'static str = "تنظیمات فروش";
    const TITLE_FIELD: &'static str = "key";
    const AUDIT_VALUES: &'static [&'static str] = &["on_delivery", "card", "blank_after_days"];

    /// One row, `site`; a card number is sixteen digits.
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut errors = vec![];
        if data["key"] != json!("site") {
            errors.push(("/key".to_owned(), "pattern".to_owned()));
        }
        let number = data["card_number"].as_str().unwrap_or("").trim();
        if !real_card(number) && (!number.is_empty() || data["card"] == true) {
            errors.push(("/card_number".to_owned(), "card.number".to_owned()));
        }
        // A buyer checks the name before sending money.
        if data["card"] == true && data["card_holder"].as_str().unwrap_or("").trim().is_empty() {
            errors.push(("/card_holder".to_owned(), "card.holder".to_owned()));
        }
        errors
    }
}

/// The longest thing a claim keeps: a tracking number. A card number has
/// sixteen digits, so none is ever stored.
const MAX_DIGITS: usize = 12;

/// What was typed, in Latin digits and without spaces or dashes.
fn bare(typed: &str) -> String {
    fold(typed)
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '\u{200c}'))
        .collect()
}

/// A buyer saying they paid by card: the last four digits or the tracking
/// number. Personal data: blanked with its order, erased with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "order", "digits"],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "پرداخت‌هایی که خریداران اعلام کرده‌اند."
))]
pub struct PaymentClaim {
    #[serde(default)]
    #[schemars(extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "سفارش", "x-ref" = "shop_order"))]
    pub order: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "چهار رقم آخر یا شمارهٔ پیگیری", "x-widget" = "text"))]
    pub digits: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان اعلام", "x-widget" = "text", "x-hidden" = true))]
    pub said_at: Option<String>,
    /// The address the form was on, set by the server: it names the order.
    /// Emptied once read, because it holds the order's token.
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "صفحه", "x-widget" = "text", "x-hidden" = true))]
    pub page: Option<String>,
}

/// The token in `orders/{token}` (or `{lang}/orders/{token}`).
fn token_of(page: &str) -> Option<&str> {
    let mut segments = page.rsplit('/');
    let token = segments.next().filter(|t| is_token(t))?;
    (segments.next() == Some("orders")).then_some(token)
}

impl Entity for PaymentClaim {
    const TYPE: &'static str = "shop_payment_claim";
    const LABEL: &'static str = "اعلام پرداخت";
    const LABEL_PLURAL: &'static str = "اعلام‌های پرداخت";
    const TITLE_FIELD: &'static str = "title";
    const INTAKE_FIELDS: &'static [&'static str] = &["page", "digits"];

    /// Also holds a person's later edit to [`MAX_DIGITS`].
    fn check(data: &Value) -> Vec<(String, String)> {
        match data["digits"].as_str() {
            Some(digits) if bare(digits).chars().count() > MAX_DIGITS => {
                vec![("/digits".to_owned(), "digits".to_owned())]
            }
            _ => vec![],
        }
    }

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        no_agents(ctx)?;
        let mut claim: PaymentClaim = serde_json::from_value(data.clone())?;
        within(&[
            ("digits", &claim.digits, 40),
            ("page", claim.page.as_deref().unwrap_or(""), 200),
        ])?;
        claim.digits = bare(&claim.digits);
        if !(4..=MAX_DIGITS).contains(&claim.digits.len())
            || !claim.digits.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(refuse(&[("digits", "digits")]));
        }
        // The order: the one whose status page the form was on. A person in
        // the dashboard may name one instead; a visitor cannot.
        let (column, key) = match claim.page.as_deref().and_then(token_of) {
            Some(token) => ("$.token_hash", Some(hash(token))),
            None if ctx.actor.kind == ActorKind::Human => ("id", claim.order.clone()),
            None => ("$.token_hash", None),
        };
        let sql = if column == "id" {
            "SELECT id, data FROM shop_shop_order WHERE id = ?"
        } else {
            "SELECT id, data FROM shop_shop_order WHERE json_extract(data, '$.token_hash') = ?"
        };
        let row: Option<(String, String)> = match key {
            Some(key) => {
                sqlx::query_as(sql)
                    .bind(key)
                    .fetch_optional(&mut *tx)
                    .await?
            }
            None => None,
        };
        let Some((order_id, order)) = row else {
            return Err(refuse(&[("digits", "order")]));
        };
        let order: Order = serde_json::from_str(&order)?;
        // A buyer is shown the card only once the store has confirmed the order.
        if order.payment_method != PaymentMethod::Card
            || order.state == OrderState::Cancelled
            || (ctx.actor.kind == ActorKind::Visitor && order.state == OrderState::New)
            || !matches!(
                order.payment_state,
                PaymentState::Unpaid | PaymentState::Claimed
            )
        {
            return Err(refuse(&[("digits", "closed")]));
        }
        // A buyer saying the same thing again (a double click, Back and send)
        // adds no second claim.
        if ctx.actor.kind == ActorKind::Visitor {
            let said: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM shop_shop_payment_claim
                 WHERE json_extract(data, '$.order') = ? AND json_extract(data, '$.digits') = ?",
            )
            .bind(&order_id)
            .bind(&claim.digits)
            .fetch_one(&mut *tx)
            .await?;
            if said > 0 {
                return Err(refuse(&[("token", "again")]));
            }
        }
        let claims: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM shop_shop_payment_claim WHERE json_extract(data, '$.order') = ?",
        )
        .bind(&order_id)
        .fetch_one(&mut *tx)
        .await?;
        if claims >= MAX_CLAIMS {
            return Err(refuse(&[("digits", "many")]));
        }
        if order.payment_state == PaymentState::Unpaid {
            // Covered by this claim's own event. The version is left alone:
            // the order's history counts versions from its own events.
            // Why direct (the claim marks its order claimed): a hook may read records, not write
            // another one, and `Tx::update` would raise the version that is left alone here. It
            // goes with a kernel way for a hook to set a field of its module's record without a
            // new version, or with the claim filed by a command that the public form can call.
            moving(tx, &order_id).await?;
            sqlx::query(
                "UPDATE shop_shop_order
                 SET data = json_set(data, '$.payment_state', 'claimed'), updated_at = ?
                 WHERE id = ?",
            )
            .bind(timestamp(ctx))
            .bind(&order_id)
            .execute(&mut *tx)
            .await?;
            moved(tx, &order_id).await?;
        }
        claim.title = format!(
            "سفارش {}: {}",
            jalali::persian_digits(&order.number.to_string()),
            jalali::persian_digits(&claim.digits)
        );
        claim.order = Some(order_id);
        claim.said_at = Some(timestamp(ctx));
        claim.page = None;
        save(tx, "shop_shop_payment_claim", id, &claim, &claim.digits).await?;

        // The order's number only: nothing the buyer typed.
        notify::owner(
            tx,
            ctx,
            &format!("{}: خریدار می‌گوید پول را واریز کرده است", order.title),
        )
        .await?;
        Ok(())
    }
}
