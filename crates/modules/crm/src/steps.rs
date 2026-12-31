//! What another module does of the CRM's inside its own write (`tx.run`): the
//! one outreach path of [`crate::direct`], so that a send is counted and kept
//! together with the caller's own rows, or not at all.
//!
//! A send and a check answer `{"Ok": ..}` or `{"Err": code}`: a refusal is a
//! value and nothing was written.

use crate::direct;
use karb_core::sdk::{CommandError, Ctx, Tx, Value, anyhow, json};
use serde::{Deserialize, de::DeserializeOwned};
use std::future::Future;
use std::pin::Pin;

/// `crm.message.send`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Send {
    /// The module whose count row this is.
    source: String,
    /// `sms` or `bale`.
    channel: String,
    /// A mobile in any spelling, or a chat id.
    to: String,
    body: String,
    /// Needed for `bale` and for an answer.
    #[serde(default)]
    contact: String,
    /// A person's answer to someone who wrote in ([`direct::send_answer`]).
    #[serde(default)]
    answer: bool,
}

/// `crm.message.check`: whether an SMS may go `later_seconds` from now.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    to: String,
    body: String,
    later_seconds: i64,
}

/// `crm.contact.reach`: how a contact may be written to; `null` when gone.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reach {
    contact: String,
}

fn read<T: DeserializeOwned>(input: Value) -> Result<T, CommandError> {
    serde_json::from_value(input).map_err(|e| CommandError::Other(e.into()))
}

pub(crate) type Ran<'a> =
    Pin<Box<dyn Future<Output = Result<Value, CommandError>> + std::marker::Send + 'a>>;

pub(crate) fn send<'a>(tx: &'a mut Tx, ctx: &'a Ctx, input: Value) -> Ran<'a> {
    Box::pin(async move {
        let m: Send = read(input)?;
        let (conn, source, body) = (tx.conn(), m.source.as_str(), m.body.as_str());
        let sent = match m.channel.as_str() {
            _ if m.answer => {
                let (channel, contact) = (&m.channel, &m.contact);
                direct::send_answer(conn, ctx, source, channel, contact, &m.to, body).await?
            }
            "sms" => direct::send_sms(conn, ctx, source, &m.to, body).await?,
            "bale" => direct::send_bale(conn, ctx, source, &m.contact, &m.to, body).await?,
            other => {
                return Err(anyhow::anyhow!("crm.message.send: unknown channel {other}").into());
            }
        };
        Ok(json!(sent))
    })
}

pub(crate) fn check<'a>(tx: &'a mut Tx, ctx: &'a Ctx, input: Value) -> Ran<'a> {
    Box::pin(async move {
        let m: Check = read(input)?;
        let at = ctx.clock.now() + chrono::Duration::seconds(m.later_seconds);
        let checked = direct::check_sms(tx.conn(), at, &m.to, &m.body).await?;
        Ok(json!(checked))
    })
}

pub(crate) fn reach<'a>(tx: &'a mut Tx, _: &'a Ctx, input: Value) -> Ran<'a> {
    Box::pin(async move {
        let Reach { contact } = read(input)?;
        let Some(flags) = direct::contact_flags(tx.conn(), &contact).await? else {
            return Ok(Value::Null);
        };
        let stopped = direct::contact_stopped(tx.conn(), &contact).await?;
        Ok(json!({
            "phone": flags.phone,
            "bale_id": flags.bale_id,
            "offers_ok": flags.offers_ok,
            "stopped": stopped,
        }))
    })
}
