//! `GET /v1/brief`: the morning brief as the dashboard home shows it, for the
//! owner. The same lines `brief.send` sends ([`crate::brief`]), whether or not
//! a channel can carry them, and at most one waiting follow-up card of the
//! proactive rules ([`crate::proactive`]) with its exact text and receiver.
//! Empty while the brief is off. Read-only: nothing is written or sent; the
//! card is decided by the inbox's own calls.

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
use karb_core::{
    auth::Actor,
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
    pub lines: Vec<BriefLine>,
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
    let lines = SendBrief {
        pool: state.pool.clone(),
        settings: state.settings.clone(),
        modules: (*state.modules).clone(),
        sources,
        base_url: config.base_url.clone(),
        tz: config.tz(),
        bale,
        sms,
    }
    .today(now)
    .await
    .into_iter()
    .map(|(text, path)| BriefLine {
        text,
        path: path.strip_prefix("admin").unwrap_or(path),
    })
    .collect();

    let can_leave = brief::channel(&to) != "none";
    Ok(Brief {
        enabled: true,
        can_leave,
        no_provider: !can_leave && number && !sms,
        lines,
        proposal: proposal(state, user).await?,
    })
}

/// The proactive card that runs out first. One whose case has moved on (its
/// preview is gone) is left to the inbox.
async fn proposal(state: &AppState, user: Actor) -> anyhow::Result<Option<BriefProposal>> {
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let item = InboxSource::waiting(&state.proposals, &ctx, INBOX_LIMIT)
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
    let (name, phone) = receiver(state, &detail).await?;
    Ok(Some(BriefProposal {
        id,
        text: text.to_owned(),
        name,
        phone,
        held: detail["preview"]["held"].as_str().map(str::to_owned),
        approve,
        reject,
    }))
}

/// Whom the card's command would message: the name its preview shows and the
/// number on the record it names.
async fn receiver(state: &AppState, detail: &Value) -> anyhow::Result<(String, String)> {
    let to = &detail["preview"]["sms"]["to"];
    // A lead's preview names the page too; the others give the name alone.
    let name = to.as_str().or_else(|| to["name"].as_str());
    let (sql, id) = match detail["command"].as_str() {
        Some("lead.followup.send") => (
            "SELECT json_extract(data, '$.phone') FROM leads_lead WHERE id = ?",
            detail["input"]["id"].as_str(),
        ),
        Some("appointment.approve_and_tell") => (
            "SELECT json_extract(data, '$.mobile') FROM appointments_booking WHERE id = ?",
            detail["input"]["booking"].as_str(),
        ),
        _ => ("", None),
    };
    let phone: Option<String> = match id {
        Some(id) => sqlx::query_scalar::<_, Option<String>>(sql)
            .bind(id)
            .fetch_optional(&state.pool)
            .await?
            .flatten(),
        None => match detail["input"]["id"].as_i64() {
            Some(offer) if detail["command"] == "crm.offer.nudge" => {
                let mut conn = state.pool.acquire().await?;
                karb_module_crm::nudge_target(&mut conn, offer, state.clock.now())
                    .await
                    .map_err(|_| anyhow::anyhow!("offer {offer} could not be read"))?
                    .ok()
                    .map(|n| n.phone)
            }
            _ => None,
        },
    };
    Ok((
        name.unwrap_or_default().to_owned(),
        phone.unwrap_or_default(),
    ))
}
