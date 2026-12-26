//! `GET /v1/brief`: the morning brief as the dashboard home shows it, for the
//! owner. The same lines `brief.send` sends ([`crate::brief`]), whether or not
//! a channel can carry them, and at most one waiting follow-up card of the
//! proactive rules ([`crate::proactive`]) with its exact text and receiver.
//! Empty while the brief is off. Read-only: nothing is written or sent; the
//! card is decided by the inbox's own calls.
//!
//! One proposal a day: once a person decided a proactive card that day, here
//! or in the inbox, none is offered until the next. The proposal's own row
//! remembers it (`status`, `decided_at`).

use crate::{
    api::{auth::CurrentUser, overview::PERMISSION},
    app::AppState,
    brief::{self, BriefSettings, SendBrief},
    proactive,
    problem::Problem,
};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, header},
    response::IntoResponse,
    routing::get,
};
use chrono::{DateTime, NaiveDate, NaiveTime, TimeZone, Utc};
use karb_core::{
    auth::Actor,
    clock::to_db,
    ctx::Ctx,
    inbox::{Call, INBOX_LIMIT, InboxItem, InboxSource},
    notify::NotifySettings,
    policy::Decision,
};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/brief", get(today))
}

#[derive(Debug, Default, Serialize)]
pub struct Brief {
    pub enabled: bool,
    /// Whether a channel is set that the brief can leave by.
    pub can_leave: bool,
    /// It cannot, although a mobile is set: the site has no SMS provider.
    pub no_provider: bool,
    /// What waits in the inbox sources the reader may read, the proposal included.
    pub waiting: u64,
    pub lines: Vec<BriefLine>,
    /// `sent` or `set_aside`: what was done with today's proposal.
    pub done: Option<&'static str>,
    pub proposal: Option<BriefProposal>,
}

#[derive(Debug, Serialize)]
pub struct BriefLine {
    pub text: String,
    /// The dashboard screen it is about, from the dashboard's root.
    pub path: &'static str,
}

#[derive(Debug, Serialize)]
pub struct BriefProposal {
    pub id: String,
    /// The rule that filed it: `lead`, `booking` or `offer`.
    pub kind: &'static str,
    /// What an approval sends it by; all three rules send SMS.
    pub channel: &'static str,
    /// A lead: days unanswered. A booking: days until it (0 is today).
    pub days: i64,
    /// The exact message an approval sends.
    pub text: String,
    pub name: String,
    pub phone: String,
    /// The outreach rule that would hold it back if approved now.
    pub held: Option<String>,
    pub approve: Call,
    pub reject: Call,
}

async fn today(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<impl IntoResponse, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, PERMISSION) {
        return Err(Problem::forbidden());
    }
    let out = read(&state, user)
        .await
        .map_err(|e| Problem::internal(&e))?;
    // A receiver and a message are personal data: never kept by a cache.
    Ok((
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(out),
    ))
}

async fn read(state: &AppState, user: Actor) -> anyhow::Result<Brief> {
    let settings: BriefSettings = state.settings.get_typed().await?;
    if !settings.enabled {
        return Ok(Brief::default());
    }
    let now = state.clock.now();
    let config = &state.config;
    let (bale, sms) = (config.bale.is_some(), !config.sms.is_empty());
    let notify: NotifySettings = state.settings.get_typed().await?;
    let number = notify
        .sms_phone
        .as_deref()
        .is_some_and(|p| !p.trim().is_empty());
    let to = brief::recipients(&state.pool, notify, bale, sms, now).await?;

    // The inbox's sources, as the brief job counts them.
    let mut sources: Vec<Arc<dyn InboxSource>> = vec![
        Arc::new(state.proposals.clone()),
        Arc::new(state.changesets.clone()),
    ];
    sources.extend(state.modules.inbox_sources());
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let (lines, waiting) = SendBrief {
        pool: state.pool.clone(),
        settings: state.settings.clone(),
        modules: (*state.modules).clone(),
        sources,
        base_url: config.base_url.clone(),
        tz: config.tz(),
        bale,
        sms,
    }
    .today(&ctx, now)
    .await;
    let lines = lines
        .into_iter()
        .map(|(text, path)| BriefLine {
            text,
            path: path.strip_prefix("admin").unwrap_or(path),
        })
        .collect();

    let can_leave = brief::channel(&to) != "none";
    let done = decided_today(state, now).await?;
    Ok(Brief {
        enabled: true,
        can_leave,
        no_provider: !can_leave && number && !sms,
        waiting,
        lines,
        done,
        proposal: match done {
            Some(_) => None,
            None => proposal(state, &ctx).await?,
        },
    })
}

/// What a person last did with a proactive card today, by the site's calendar.
async fn decided_today(
    state: &AppState,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<&'static str>> {
    let tz = state.config.tz();
    let midnight = now.with_timezone(&tz).date_naive().and_time(NaiveTime::MIN);
    let since = tz
        .from_local_datetime(&midnight)
        .earliest()
        .map_or_else(|| midnight.and_utc(), |t| t.with_timezone(&Utc));
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM proposal
         WHERE origin = ? AND status IN ('approved', 'rejected') AND decided_at >= ?
         ORDER BY decided_at DESC LIMIT 1",
    )
    .bind(proactive::ORIGIN)
    .bind(to_db(since))
    .fetch_optional(&state.pool)
    .await?;
    Ok(status.map(|s| if s == "approved" { "sent" } else { "set_aside" }))
}

/// The proactive card that runs out first. One whose case has moved on (its
/// preview is gone) is left to the inbox.
async fn proposal(state: &AppState, ctx: &Ctx) -> anyhow::Result<Option<BriefProposal>> {
    let item = InboxSource::waiting(&state.proposals, ctx, INBOX_LIMIT)
        .await?
        .into_iter()
        .filter(|i| {
            i.detail["origin"] == proactive::ORIGIN && !i.detail["preview"]["sms"].is_null()
        })
        .min_by(|a, b| a.expires_at.cmp(&b.expires_at));
    let Some(InboxItem {
        id,
        detail,
        approve: Some(approve),
        reject: Some(reject),
        ..
    }) = item
    else {
        return Ok(None);
    };
    let Some(text) = detail["input"]["body"].as_str() else {
        return Ok(None);
    };
    let kind = match detail["command"].as_str() {
        Some("lead.followup.send") => "lead",
        Some("appointment.approve_and_tell") => "booking",
        Some("crm.offer.nudge") => "offer",
        _ => return Ok(None),
    };
    let Receiver { name, phone, days } = receiver(state, &detail).await?;
    Ok(Some(BriefProposal {
        id,
        kind,
        channel: "sms",
        days,
        text: text.to_owned(),
        name,
        phone,
        held: detail["preview"]["held"].as_str().map(str::to_owned),
        approve,
        reject,
    }))
}

/// Whom the card's command would message, and how long its case has been so.
struct Receiver {
    name: String,
    phone: String,
    days: i64,
}

/// The name is the one the command's preview shows; the number and the dates
/// are on the record the command names.
async fn receiver(state: &AppState, detail: &Value) -> anyhow::Result<Receiver> {
    let to = &detail["preview"]["sms"]["to"];
    // A lead's preview names the page too; the others give the name alone.
    let name = to.as_str().or_else(|| to["name"].as_str());
    let now = state.clock.now();
    let today = now.with_timezone(&state.config.tz()).date_naive();
    let (mut phone, mut days) = (None, 0);
    match detail["command"].as_str() {
        Some("lead.followup.send") => {
            let row: Option<(Option<String>, String)> = sqlx::query_as(
                "SELECT json_extract(data, '$.phone'), created_at FROM leads_lead WHERE id = ?",
            )
            .bind(detail["input"]["id"].as_str())
            .fetch_optional(&state.pool)
            .await?;
            if let Some((number, created)) = row {
                phone = number;
                days = DateTime::parse_from_rfc3339(&created)
                    .map_or(0, |t| (now - t.with_timezone(&Utc)).num_days());
            }
        }
        Some("appointment.approve_and_tell") => {
            let row = booking_contact(state, detail["input"]["booking"].as_str()).await?;
            if let Some((number, date)) = row {
                phone = number;
                days = date
                    .and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
                    .map_or(0, |d| (d - today).num_days());
            }
        }
        Some("crm.offer.nudge") => {
            if let Some(offer) = detail["input"]["id"].as_i64() {
                let mut conn = state.pool.acquire().await?;
                phone = karb_module_crm::nudge_target(&mut conn, offer, now)
                    .await
                    .map_err(|_| anyhow::anyhow!("offer {offer} could not be read"))?
                    .ok()
                    .map(|n| n.phone);
            }
        }
        _ => {}
    }
    Ok(Receiver {
        name: name.unwrap_or_default().to_owned(),
        phone: phone.unwrap_or_default(),
        days,
    })
}

/// One booking's mobile and local date: a direct call into the appointments
/// module (a hook would replace it); a build without it has no booking rows.
#[cfg(feature = "appointments")]
async fn booking_contact(
    state: &AppState,
    id: Option<&str>,
) -> anyhow::Result<Option<karb_module_appointments::BookingContact>> {
    let mut conn = state.pool.acquire().await?;
    Ok(karb_module_appointments::booking_contact(&mut conn, id).await?)
}

#[cfg(not(feature = "appointments"))]
async fn booking_contact(
    _: &AppState,
    _: Option<&str>,
) -> anyhow::Result<Option<(Option<String>, Option<String>)>> {
    Ok(None)
}
