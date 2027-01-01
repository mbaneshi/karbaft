//! A "no" also stops what is on its way: a message that waits in the outbox is
//! taken back, and one that failed loses its text, so nobody can send it again.
//!
//! Only messages that ask about a "no" before they are queued: the drafts and
//! notices of this module, and those of a module that names its own
//! ([`OTHERS`]), and every SMS that ends with the opt-out line, which only those
//! carry that asked. A booking's reminder or the owner's own notice is never
//! touched. It runs with the write that says no, and each minute with
//! `crm.notice.feed` for what that write could not take: a message in the
//! sender's hands just then, that failed afterwards.

use crate::direct::stopped;
use crate::load_settings;
use crate::outreach::other;
use crate::said_no::{UNREADABLE, known, text};
use karb_core::sdk::{
    CommandError, Ctx, ModuleBuilder, NamedRead, Read, SqliteConnection, Value, json, outbox, sqlx,
};
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

/// Of these outbox ids, the ones the asked module queued, each with the contact
/// it wrote to. Set once by the module wiring, so that this module never reads
/// that one's records.
pub type Queued = for<'a> fn(&'a mut SqliteConnection, &'a [String]) -> Theirs<'a>;
/// Its answer.
pub type Theirs<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<(String, Option<String>)>, CommandError>> + Send + 'a>>;
pub static OTHERS: OnceLock<Queued> = OnceLock::new();

/// A message in the outbox: its id, channel and recipient.
type Message = (String, String, String);

/// The messages that have not left and whose person, number or chat is closed.
/// While a "no" can't be read none is: what is on its way isn't taken back for
/// "I don't know", and nothing new goes out meanwhile.
pub(crate) async fn closed_unsent(
    conn: &mut SqliteConnection,
) -> Result<Vec<String>, CommandError> {
    let unsent: Vec<Message> = sqlx::query_as(
        "SELECT id, channel, recipient FROM outbox
         WHERE status = 'pending' OR (status = 'failed' AND body != '')",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    Ok(match closed_of(conn, &unsent).await? {
        Ours::Closed(ids) => ids,
        Ours::Unknown | Ours::None => Vec::new(),
    })
}

/// For `outbox.retry`: a failed message of ours is not sent again to somebody
/// closed, nor while a "no" can't be read. It answers for the modules that send
/// through this one ([`OTHERS`]) too.
pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("crm.ask_again")
            .value("answer")
            .gives(&["why"])
            .narrow_by(&["id"])
            .for_the_program()
            .load(|read, asked| Box::pin(ask_again(read, asked))),
    );
}

async fn ask_again(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let message: Vec<Message> =
        sqlx::query_as("SELECT id, channel, recipient FROM outbox WHERE id = ?")
            .bind(id)
            .fetch_all(read.conn())
            .await
            .map_err(other)?;
    let why = match closed_of(read.conn(), &message).await? {
        Ours::Closed(ids) if !ids.is_empty() => Some("do_not_contact"),
        Ours::Unknown => Some(UNREADABLE),
        Ours::Closed(_) | Ours::None => None,
    };
    Ok(json!({"answer": {"why": why}}))
}

enum Ours {
    /// None of them asks about a "no".
    None,
    /// Some do, and a "no" can't be read.
    Unknown,
    /// Those of ours that are closed.
    Closed(Vec<String>),
}

async fn closed_of(conn: &mut SqliteConnection, unsent: &[Message]) -> Result<Ours, CommandError> {
    if unsent.is_empty() {
        return Ok(Ours::None);
    }
    let ids: Vec<String> = unsent.iter().map(|m| m.0.clone()).collect();
    let asked = json!(ids).to_string();
    // An SMS another module sent through `direct::send_sms` keeps no id here. It
    // ends with the opt-out line, as every SMS does that asked about a "no".
    let line = load_settings(conn).await?.optout_line;
    // CASE and bytes: a draft that is no JSON, or half a letter in a deal, is no
    // error for everybody else's.
    let own: Vec<(String, Option<Vec<u8>>)> = sqlx::query_as(
        "SELECT q.value, CASE WHEN json_valid(p.data)
                              THEN CAST(json_extract(p.data, '$.business') AS BLOB) END
         FROM crm_crm_outreach_draft d
         JOIN json_each(?1) q ON q.value = CASE WHEN json_valid(d.data)
                                                THEN json_extract(d.data, '$.outbox_id') END
         LEFT JOIN crm_crm_opportunity p ON p.id = json_extract(d.data, '$.opportunity')
         UNION ALL
         SELECT outbox_id, CAST(business_id AS BLOB) FROM crm_notice_to
         WHERE outbox_id IN (SELECT value FROM json_each(?1))
         UNION ALL
         SELECT id, NULL FROM outbox
         WHERE ?2 != '' AND channel = 'sms' AND id IN (SELECT value FROM json_each(?1))
           AND substr(rtrim(body, ' ' || char(10)), -length(char(10) || ?2)) = char(10) || ?2",
    )
    .bind(asked)
    .bind(line.trim())
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let others = match OTHERS.get() {
        Some(of) => of(&mut *conn, &ids).await?,
        None => Vec::new(),
    };
    if own.is_empty() && others.is_empty() {
        return Ok(Ours::None);
    }
    let Some(closed) = known(&mut *conn).await? else {
        return Ok(Ours::Unknown);
    };
    let way_closed = |id: &str| {
        let message = unsent.iter().find(|m| m.0 == id);
        message.is_some_and(|(_, channel, to)| match channel.as_str() {
            "bale" => closed.chat(to),
            _ => closed.number(to),
        })
    };
    let mut out = Vec::new();
    for (id, business) in own {
        if way_closed(&id) || business.is_some_and(|b| closed.businesses.contains(&text(b))) {
            out.push(id);
        }
    }
    for (id, contact) in others {
        let own_no = match contact {
            Some(contact) => stopped(&mut *conn, &contact, &closed).await?,
            None => false,
        };
        if own_no || way_closed(&id) {
            out.push(id);
        }
    }
    Ok(Ours::Closed(out))
}

/// Takes them back, on the caller's write; how many. A notice's receiver is
/// marked as left out here; a draft is by `crm.outreach.reconcile`.
pub(crate) async fn take_back(conn: &mut SqliteConnection, ctx: &Ctx) -> Result<u64, CommandError> {
    let ids = closed_unsent(conn).await?;
    take_these(conn, ctx, &ids).await
}

/// The same of what [`closed_unsent`] found.
pub(crate) async fn take_these(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    ids: &[String],
) -> Result<u64, CommandError> {
    if ids.is_empty() {
        return Ok(0);
    }
    let taken = outbox::withdraw(conn, ctx, ids)
        .await
        .map_err(CommandError::Other)?;
    sqlx::query(
        "UPDATE crm_notice_to SET state = 'left', why = 'do_not_contact', outbox_id = NULL
         WHERE state = 'queued' AND outbox_id IN (SELECT value FROM json_each(?))
           AND outbox_id NOT IN (SELECT id FROM outbox)",
    )
    .bind(json!(ids).to_string())
    .execute(conn)
    .await
    .map_err(other)?;
    if taken > 0 {
        tracing::info!(taken, "messages taken back: their person said no");
    }
    Ok(taken)
}
