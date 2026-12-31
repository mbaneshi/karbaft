//! Where the engine's alerts go (#382 gap 2).
//!
//! The engine decides when to alert; this sink decides who hears it.
//!
//! - **The owner** (`Budget`, `WalletShort`): queued through
//!   `notify::owner` (Bale, and SMS when set), because spend and the wallet
//!   are the owner's business.
//! - **The provider account** (`BalanceRunway`, `BreakerOpen`): the AI
//!   provider account is ours (ADR 0019), so these never reach the owner.
//!   They are logged and recorded as an audited `engine_alert.provider`
//!   event; no operator push channel exists yet.
//!
//! `WalletShort` and the provider alerts are recorded at most once in 24
//! hours, so a hundred runs hitting an empty wallet make one message. `Budget`
//! is not limited here: the budget guard already sends each threshold once per
//! window and role, and clears its mark when `send` says nobody was told. An
//! owner alert is recorded only when a channel took it: with no Bale or SMS
//! set up, nothing is marked as sent and the next alert tries again. No prompt, reply, phone number or
//! key is ever written here.

use crate::{Alert, AlertSink, BudgetScope};
use chrono::Duration;
use karb_core::auth::Actor;
use karb_core::clock::{Clock, to_db};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::IdGen;
use karb_core::notify;
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::Arc;

const ENTITY: &str = "engine_alert";
const OWNER_EVENT: &str = "engine_alert.sent";
const PROVIDER_EVENT: &str = "engine_alert.provider";
/// The same alert is recorded once per this long.
const REPEAT_HOURS: i64 = 24;

pub struct OwnerAlertSink {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGen>,
}

impl OwnerAlertSink {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>, ids: Arc<dyn IdGen>) -> Self {
        OwnerAlertSink { pool, clock, ids }
    }

    /// `Ok(true)`: recorded now, or already recorded in the last day.
    /// `Ok(false)`: the owner has no channel, so nothing was recorded.
    async fn record(
        &self,
        key: &str,
        event: &str,
        owner_text: Option<&str>,
        dedupe: bool,
    ) -> anyhow::Result<bool> {
        let ctx = Ctx {
            actor: Actor::job(&[]),
            clock: self.clock.clone(),
            ids: self.ids.clone(),
            cause: Some("engine:alert".to_owned()),
            lang: None,
        };
        let since = to_db(self.clock.now() - Duration::hours(REPEAT_HOURS));
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let recent: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log WHERE entity_type = ?1 AND entity_id = ?2 AND at >= ?3 LIMIT 1",
        )
        .bind(ENTITY)
        .bind(key)
        .bind(&since)
        .fetch_optional(&mut *tx)
        .await?;
        if dedupe && recent.is_some() {
            return Ok(true);
        }
        if let Some(text) = owner_text
            && !notify::owner(&mut tx, &ctx, text).await?
        {
            tracing::warn!(key, "engine alert: the owner has no channel set up");
            return Ok(false);
        }
        eventlog::append(
            &mut tx,
            &ctx,
            None,
            NewEvent {
                entity_type: ENTITY,
                entity_id: key,
                event,
                before: None,
                after: Some(json!({ "key": key })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(true)
    }
}

fn scope_label(s: BudgetScope) -> &'static str {
    match s {
        BudgetScope::Run => "این کار",
        BudgetScope::RoleDay => "روزانهٔ این نقش",
        BudgetScope::GlobalDay => "روزانه",
        BudgetScope::GlobalMonth => "ماهانه",
    }
}

fn scope_key(s: BudgetScope) -> &'static str {
    match s {
        BudgetScope::Run => "run",
        BudgetScope::RoleDay => "role_day",
        BudgetScope::GlobalDay => "global_day",
        BudgetScope::GlobalMonth => "global_month",
    }
}

/// The dedupe key, the event name, and the owner's text (`None`: the alert
/// concerns the provider account and never goes to the owner).
fn route(a: &Alert) -> (String, &'static str, Option<String>) {
    match a {
        Alert::Budget { scope, percent } => (
            format!("budget:{}:{percent}", scope_key(*scope)),
            OWNER_EVENT,
            Some(format!(
                "هزینهٔ دستیار هوشمند به {percent}٪ سقف {} رسید.",
                scope_label(*scope)
            )),
        ),
        Alert::WalletShort { available_rial, .. } => (
            "wallet".to_owned(),
            OWNER_EVENT,
            Some(format!(
                "موجودی کیف پول برای ادامهٔ کار دستیار کافی نیست. موجودی قابل استفاده: {available_rial} ریال."
            )),
        ),
        Alert::BalanceRunway { .. } => ("runway".to_owned(), PROVIDER_EVENT, None),
        Alert::BreakerOpen { provider } => (format!("breaker:{provider}"), PROVIDER_EVENT, None),
    }
}

#[async_trait::async_trait]
impl AlertSink for OwnerAlertSink {
    async fn send(&self, a: Alert) -> bool {
        tracing::warn!(alert = ?a, "engine alert");
        let (key, event, text) = route(&a);
        let dedupe = !matches!(a, Alert::Budget { .. });
        match self.record(&key, event, text.as_deref(), dedupe).await {
            Ok(told) => told,
            Err(e) => {
                tracing::warn!(error = %e, key, "engine alert not recorded");
                false
            }
        }
    }
}
