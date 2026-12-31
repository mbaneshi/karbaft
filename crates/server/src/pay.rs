//! Payments over HTTP: `POST /v1/wallet/topup` opens a wallet top-up for a
//! signed-in owner (C4); `GET /pay/callback` is where the gateway sends the
//! payer back, for a top-up or a plan purchase (#92), each to its own page. The callback trusts nothing it is given: the intent is
//! found by track id and the gateway is asked to verify.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Query, State, rejection::JsonRejection},
    response::Redirect,
    routing::{get, post},
};
use karb_core::command::Command;
use karb_core::{
    auth::Actor,
    ctx::Ctx,
    module::ModuleBuilder,
    payment::{Payments, Purpose, Reconcile, Settlement, TopupRequest},
    wallet,
};
use serde_json::Value;
use std::collections::HashMap;

/// Where the payer lands after the callback; `?topup=<status>` is added.
pub const RETURN_PATH: &str = "/admin/wallet";

/// Under `/v1` (same-origin checked).
pub fn api_routes() -> Router<AppState> {
    Router::new().route("/wallet/topup", post(topup))
}

/// Public: the gateway redirects the payer's browser here.
pub fn callback_routes() -> Router<AppState> {
    Router::new().route("/pay/callback", get(callback))
}

/// Runs `wallet.topup_request` through the command registry, so policy and
/// the agent ban apply exactly as for any command.
async fn topup(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(input) = body?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    Ok(Json(
        state.commands.run(&ctx, TopupRequest::NAME, input).await?,
    ))
}

fn system_ctx(state: &AppState, cause: &str) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::job(&[]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some(cause.to_owned()),
    }
}

/// Always redirects with a status, never an error page from the gateway's
/// side: a top-up to the dashboard, a purchase to the payer's receipt.
async fn callback(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Redirect {
    // Zibal calls back with `trackId`, ZarinPal with `Authority` (its track id).
    let Some(track) = q
        .get("trackId")
        .or_else(|| q.get("Authority"))
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
    else {
        return Redirect::to(&format!("{RETURN_PATH}?topup=unknown"));
    };
    let intent = state.payments.lookup(track).await.ok().flatten();
    let ctx = system_ctx(&state, "payment:callback");
    let status = match state.payments.settle(&ctx, track).await {
        // Settled before (a replay, or a late callback): report what that
        // settlement was, not "ok" for an order that was closed unpaid.
        Ok(Settlement::AlreadySettled) => match &intent {
            Some(i) => settled_status(&state, &i.id).await,
            None => Settlement::AlreadySettled.status(),
        },
        Ok(s) => s.status(),
        Err(e) => {
            tracing::warn!(error = %e, "payment callback could not settle");
            "pending"
        }
    };
    if let Some(i) = intent.filter(|i| i.purpose == Purpose::Purchase)
        && let Ok(Some(page)) = state.payments.purchase_page(&i.id).await
    {
        return Redirect::to(&format!("{page}?pay={status}"));
    }
    Redirect::to(&format!("{RETURN_PATH}?topup={status}"))
}

/// The payer-facing status of an intent that was already settled: `ok` only
/// when it was verified; one closed for not matching its order is `mismatch`
/// again, since money may have been taken; a closed unpaid or expired one is
/// `failed`; one still open (another request is settling it) is `pending`.
async fn settled_status(state: &AppState, intent_id: &str) -> &'static str {
    let row: Result<Option<(String, bool)>, _> = sqlx::query_as(
        "SELECT state, EXISTS(SELECT 1 FROM event_log WHERE entity_type = 'payment_intent'
             AND entity_id = payment_intent.id AND event IN
             ('payment_intent.amount_mismatch', 'payment_intent.order_mismatch'))
         FROM payment_intent WHERE id = ?",
    )
    .bind(intent_id)
    .fetch_optional(&state.pool)
    .await;
    match row {
        Ok(Some((s, _))) if s == "verified" => "ok",
        Ok(Some((s, true))) if s == "failed" => "mismatch",
        Ok(Some((s, _))) if s == "failed" || s == "expired" => "failed",
        Ok(_) => "pending",
        Err(e) => {
            tracing::warn!(error = %e, "reading a settled intent failed");
            "pending"
        }
    }
}

/// How old an open intent is before the `payment.reconcile` job asks the
/// gateway about it.
pub const STALE_AFTER_MINUTES: i64 = 15;

/// The wallet primitive (C1) behind the payments seam: a verified payment
/// credits the wallet inside the callback's transaction (#61, #59).
pub struct CoreWallet;

#[async_trait::async_trait]
impl karb_core::payment::WalletSink for CoreWallet {
    async fn topup_tx(
        &self,
        tx: &mut sqlx::SqliteConnection,
        ctx: &karb_core::ctx::Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()> {
        karb_core::wallet::topup_tx(tx, ctx, amount_rial, reference)
            .await
            .map_err(anyhow::Error::from)
    }
}

/// The site's payments; a verified one credits the wallet primitive (C1).
pub(crate) fn payments(
    config: &karb_core::config::Config,
    pool: &sqlx::SqlitePool,
    caps: &karb_core::module::Capabilities,
) -> anyhow::Result<Payments> {
    let back = config.base_url.join("pay/callback")?;
    let payments = Payments::new(pool.clone(), caps.payments(), back);
    payments.set_wallet(std::sync::Arc::new(CoreWallet));
    payments.set_purchases(std::sync::Arc::new(karb_core::plans::PlanGrants));
    Ok(payments)
}

/// Topping up. The kernel's own jobs' commands too (#702): always registered,
/// declared as jobs only for the providers this site has (`kernel_jobs`).
pub(crate) fn register(m: &mut ModuleBuilder, pool: &sqlx::SqlitePool, payments: &Payments) {
    m.command(TopupRequest::new(payments.clone()));
    let stale = chrono::Duration::minutes(STALE_AFTER_MINUTES);
    m.command(Reconcile::new(payments.clone(), stale));
    m.command(wallet::ExpireHold::new(pool.clone()));
    m.command(wallet::SweepHolds::new(pool.clone()));
}
