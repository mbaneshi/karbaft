//! Switching a colleague off from the dashboard, with the owner alerts in
//! view: alerts go to one chat and one number for the whole site, so before
//! the switch the screen shows them, says whether they are this person's, and
//! lets the owner change them in the same step. Nothing is unlinked unasked.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use karb_core::auth::{Actor, ActorKind};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::notify::NotifySettings;
use karb_core::policy::Decision;
use karb_core::settings::SettingsGroup;
use karb_core::staff::SetActiveInput;
use karb_core::types::phone::local_mobile;
use karb_core::{phone_signin, staff};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/colleagues/{id}/alerts", get(alerts))
        .route("/colleagues/{id}/off", post(switch_off))
}

fn may_manage(state: &AppState, user: &Actor) -> Result<(), Problem> {
    let allowed = matches!(state.policy.check(user, staff::PERMISSION), Decision::Allow);
    if allowed && user.kind == ActorKind::Human {
        Ok(())
    } else {
        Err(Problem::forbidden())
    }
}

fn internal(e: impl Into<anyhow::Error>) -> Problem {
    Problem::internal(&e.into())
}

/// Who gets the owner alerts now, and which of the two are this person's.
#[derive(Serialize)]
struct Alerts {
    sms_phone: Option<String>,
    bale: bool,
    theirs_sms: bool,
    theirs_bale: bool,
}

async fn current(state: &AppState) -> Result<(NotifySettings, i64), Problem> {
    let (value, version) = state.settings.get(NotifySettings::GROUP).await?;
    let settings = serde_json::from_value(value).map_err(internal)?;
    Ok((settings, version))
}

async fn alerts(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    may_manage(&state, &user)?;
    let (settings, _) = current(&state).await?;
    let phone = phone_signin::phone_of(&state.pool, &id)
        .await
        .map_err(internal)?;
    let chats = phone_signin::bale_chats(&state.pool, &id, state.clock.now())
        .await
        .map_err(internal)?;
    let sms_phone = settings.sms_phone.filter(|p| !p.trim().is_empty());
    let chat = settings.bale_chat_id.filter(|c| !c.is_empty());
    Ok(Json(json!(Alerts {
        theirs_sms: sms_phone.is_some()
            && sms_phone
                .as_deref()
                .and_then(|p| local_mobile(p, state.config.country))
                == phone,
        theirs_bale: chat.as_ref().is_some_and(|c| chats.contains(c)),
        bale: chat.is_some(),
        sms_phone,
    })))
}

/// The owner's choice about the alerts; absent means "leave them".
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    /// The number for SMS alerts from now on; empty for none.
    sms_phone: String,
    /// Stop sending alerts to the linked Bale chat.
    stop_bale: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OffBody {
    alerts: Option<Change>,
}

async fn switch_off(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
    // Held as a result: who may is decided before what the body looks like.
    body: Result<Json<OffBody>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    may_manage(&state, &user)?;
    let Json(body) = body?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // The new alert settings are checked before anyone is switched off.
    let change = match body.alerts {
        None => None,
        Some(change) => {
            let (mut settings, version) = current(&state).await?;
            let before = settings.clone();
            settings.sms_phone = Some(change.sms_phone).filter(|p| !p.trim().is_empty());
            if change.stop_bale {
                settings.bale_chat_id = None;
            }
            let lang = state.settings.base_lang().await.map_err(internal)?;
            let value = serde_json::to_value(&settings).map_err(internal)?;
            state
                .settings
                .check(NotifySettings::GROUP, value.clone(), lang)?;
            (settings != before).then_some((value, version))
        }
    };
    // One transaction: the person off, the alerts moved and the review logged,
    // or none of it.
    state.commands.authorize(&ctx, "users.set_active")?;
    if change.is_some() {
        state.commands.authorize(&ctx, "settings.update")?;
    }
    let mut tx = karb_core::db::begin_write_in(&state.pool)
        .await
        .map_err(internal)?;
    let off = SetActiveInput {
        id: id.clone(),
        active: false,
    };
    staff::set_active_in(&mut tx, &ctx, &off).await?;
    let changed = change.is_some();
    if let Some((value, version)) = change {
        let (group, command) = (NotifySettings::GROUP, Some("settings.update"));
        state
            .settings
            .put_in_tx(&mut tx, &ctx, command, group, value, version)
            .await?;
    }
    eventlog::append(
        &mut tx,
        &ctx,
        None,
        NewEvent {
            entity_type: "user",
            entity_id: &id,
            event: "user.alerts_reviewed",
            before: None,
            after: Some(json!({ "alerts_changed": changed })),
            changed: None,
        },
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    if changed {
        state.settings.changed(NotifySettings::GROUP);
    }
    Ok(Json(json!({ "alerts_changed": changed })))
}
