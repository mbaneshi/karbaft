//! The silent-gateway alarm (#318). A phone gateway (`smsgate`) can stop
//! sending without a sound: battery optimisation, a lost network. Failover
//! hides it from customers, so nobody would notice.
//!
//! Every [`EVERY`] the server looks at each smsgate provider's in-memory
//! health. When it starts failing, an audited `sms_gateway.failing` event
//! is written and the owner is told once (`notify::owner`; its SMS copy goes
//! out through the next provider); when a send succeeds again,
//! `sms_gateway.recovered`, and the owner is told once more. The last event
//! is the record: `karb status` reads it, and it survives a restart (the
//! provider's own counters do not).

use crate::app::AppState;
use crate::supervise::supervise_on;
use chrono::{DateTime, Utc};
use karb_core::auth::Actor;
use karb_core::clock;
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::notify;
use karb_provider_smsgate::SmsGate;
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Duration;

pub const EVERY: Duration = Duration::from_secs(30);
const ENTITY: &str = "sms_gateway";
const FAILING: &str = "sms_gateway.failing";
const RECOVERED: &str = "sms_gateway.recovered";

/// One look at a gateway's health.
#[derive(Debug, Clone, Copy, Default)]
pub struct Observation {
    /// When its current run of failures began; `None`: not failing now.
    pub failing_since: Option<DateTime<Utc>>,
    /// When a send last succeeded since the server started.
    pub last_ok: Option<DateTime<Utc>>,
}

/// Since when `provider` is recorded as failing: the `since` of its last
/// event, when that event is `sms_gateway.failing`.
pub async fn recorded_failing(pool: &SqlitePool, provider: &str) -> sqlx::Result<Option<String>> {
    let last: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, json_extract(after, '$.since') FROM event_log
         WHERE entity_type = ?1 AND entity_id = ?2 ORDER BY seq DESC LIMIT 1",
    )
    .bind(ENTITY)
    .bind(provider)
    .fetch_optional(pool)
    .await?;
    Ok(last.and_then(|(event, since)| (event == FAILING).then_some(since).flatten()))
}

/// Records a change of state and tells the owner; does nothing when the
/// state is as recorded. A gateway with no send since a restart is never
/// "recovered": only a success after the recorded failure is.
pub async fn observe(state: &AppState, provider: &str, o: Observation) -> anyhow::Result<()> {
    let recorded = recorded_failing(&state.pool, provider)
        .await?
        .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
        .map(|t| t.with_timezone(&Utc));
    let (event, since, text) = match (recorded, o.failing_since) {
        (None, Some(since)) => (
            FAILING,
            Some(since),
            format!(
                "پیامک‌رسان گوشی ({provider}) پیامک نمی‌فرستد. پیامک‌ها از راه دیگر فرستاده \
                 می‌شوند؛ گوشی، شارژ، اینترنت و برنامهٔ SMSGate را بررسی کنید."
            ),
        ),
        (Some(at), None) if o.last_ok.is_some_and(|ok| ok > at) => (
            RECOVERED,
            None,
            format!("پیامک‌رسان گوشی ({provider}) دوباره پیامک می‌فرستد."),
        ),
        _ => return Ok(()),
    };
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&[]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("sms:gateway-health".to_owned()),
    };
    let mut tx = karb_core::db::begin_write_in(&state.pool).await?;
    eventlog::append(
        &mut tx,
        &ctx,
        None,
        NewEvent {
            entity_type: ENTITY,
            entity_id: provider,
            event,
            before: None,
            after: since.map(|s| json!({ "since": clock::to_db(s) })),
            changed: None,
        },
    )
    .await?;
    if !notify::owner(&mut tx, &ctx, &text).await? {
        tracing::warn!(provider, event, "sms gateway: no owner channel to alert");
    }
    tx.commit().await?;
    tracing::warn!(provider, event, "sms gateway state changed");
    Ok(())
}

/// Watches each smsgate provider (supervised). Nothing runs without one.
pub fn spawn(state: &AppState, gates: Vec<Arc<SmsGate>>) {
    if gates.is_empty() {
        return;
    }
    let state = state.clone();
    supervise_on(&state.tasks.clone(), "sms-alarm", move || {
        let (state, gates) = (state.clone(), gates.clone());
        async move {
            let mut tick = tokio::time::interval(EVERY);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                state.maintenance.open().await;
                for g in &gates {
                    let o = Observation {
                        failing_since: g.failing_since().map(DateTime::<Utc>::from),
                        last_ok: g.last_ok().map(DateTime::<Utc>::from),
                    };
                    if let Err(e) = observe(&state, "smsgate", o).await {
                        tracing::warn!(error = %e, "sms alarm check failed; will retry");
                    }
                }
            }
        }
    });
}
