//! `appointment.cancel_by_link`: the patient half of self-cancel (spec §6).
//! The confirmation SMS carries `/b/cancel/{token}`; the booking keeps only
//! the token's sha256. Until the cancellation window the page offers a
//! cancel button (a POST, `cancel: true`); after it, or with self-cancel
//! off, the clinic's phone. A cancel frees the cells and burns the token.

use crate::confirm::sha256_hex;
use crate::messages::{facts, queue_cancelled};
use crate::own::{data_of, versioned};
use crate::switches::Effective;
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Find, Records, SqliteConnection, Value, async_trait,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The token lookup is by an index, never a scan.
pub const SETUP: &str = "
CREATE UNIQUE INDEX IF NOT EXISTS appointments_booking_cancel
    ON appointments_booking (json_extract(data,'$.cancel_token_hash'))
    WHERE json_extract(data,'$.cancel_token_hash') IS NOT NULL;
";

/// Statuses a patient may cancel.
const CANCELLABLE: &[&str] = &["booked", "confirmed", "pending_approval"];

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CancelInput {
    /// The token from the SMS link.
    pub token: String,
    /// False: only show the booking. True: cancel it, when still allowed.
    #[serde(default)]
    pub cancel: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CancelOut {
    pub service: String,
    pub day_label: String,
    /// `HH:MM` in Persian digits, local time.
    pub time: String,
    pub tracking_code: String,
    pub status: String,
    /// Whether the page may offer the cancel button.
    pub cancellable: bool,
    /// The clinic's phone, when the patient must call instead.
    pub phone: Option<String>,
}

pub struct CancelByLink {
    pub(crate) db: Db,
}

/// A token is 64 lowercase hex characters; anything else is not looked up.
fn well_formed(token: &str) -> bool {
    token.len() == 64
        && token
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The booking a link names. `ge` and `le`, not `eq`: the index on the token
/// holds only rows with one, and SQLite does not use it for `IS`.
async fn find(
    records: &mut Records<'_>,
    token: &str,
) -> Result<(String, Value, i64), CommandError> {
    if !well_formed(token) {
        return Err(CommandError::EntityNotFound);
    }
    let hash = sha256_hex(token);
    let named = Find::all()
        .ge("cancel_token_hash", hash.as_str())
        .le("cancel_token_hash", hash.as_str());
    let found = records.find("booking", &named).await?;
    versioned(
        found
            .into_iter()
            .next()
            .ok_or(CommandError::EntityNotFound)?,
    )
}

fn cancellable(b: &Value, now: DateTime<Utc>) -> bool {
    let Ok(eff) = serde_json::from_value::<Effective>(b["switches"].clone()) else {
        return false;
    };
    let status_ok = b["status"]
        .as_str()
        .is_some_and(|s| CANCELLABLE.contains(&s));
    let start = b["start_at"]
        .as_str()
        .and_then(|t| t.parse::<DateTime<Utc>>().ok());
    status_ok
        && eff.self_cancel
        && start.is_some_and(|s| now < s - Duration::hours(eff.cancel_window_hours.into()))
}

/// The clinic's phone, for a booking that can't be cancelled here any more.
async fn phone(records: &mut Records<'_>, b: &Value, now: DateTime<Utc>) -> Option<String> {
    if cancellable(b, now) {
        return None;
    }
    let place = b["location"].as_str().unwrap_or_default();
    let place = data_of(records, "location", place).await.ok().flatten()?;
    let phone = place["phone"].as_str()?;
    (!phone.trim().is_empty()).then(|| phone.to_owned())
}

async fn out(
    conn: &mut SqliteConnection,
    b: &Value,
    now: DateTime<Utc>,
    phone: Option<String>,
) -> Result<CancelOut, CommandError> {
    let f = facts(conn, b).await?;
    Ok(CancelOut {
        service: f.service,
        day_label: f.day,
        time: f.time,
        tracking_code: f.code,
        status: b["status"].as_str().unwrap_or_default().to_owned(),
        cancellable: cancellable(b, now),
        phone,
    })
}

#[async_trait]
impl Command for CancelByLink {
    const NAME: &'static str = "appointment.cancel_by_link";
    const DESCRIPTION: &'static str = "The patient's cancel link: show the booking the token names and, with cancel set and while self-cancel and the cancellation window allow, cancel it. Visitors only; never an agent.";
    const PERMISSION: &'static str = "appointment:visit";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::WITH_VISITORS;
    type Input = CancelInput;
    type Output = CancelOut;

    async fn execute(&self, ctx: &Ctx, input: CancelInput) -> Result<CancelOut, CommandError> {
        let now = ctx.clock.now();
        let token = input.token.trim();
        if !input.cancel {
            let mut read = self.db.read().await?;
            let (_, b, _) = find(&mut read.records(), token).await?;
            let phone = phone(&mut read.records(), &b, now).await;
            return out(read.conn(), &b, now, phone).await;
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let (id, mut b, version) = find(&mut tx.records(), token).await?;
        if !cancellable(&b, now) {
            let phone = phone(&mut tx.records(), &b, now).await;
            return out(tx.conn(), &b, now, phone).await;
        }
        // The update hook frees the cells; the cleared hash burns the link.
        b["status"] = Value::from("cancelled");
        b["cancel_token_hash"] = Value::Null;
        tx.update(ctx, "booking", &id, b.clone(), version).await?;
        queue_cancelled(&mut tx, ctx, &b, true).await?;
        let phone = phone(&mut tx.records(), &b, now).await;
        let shown = out(tx.conn(), &b, now, phone).await?;
        tx.commit().await?;
        Ok(shown)
    }
}
