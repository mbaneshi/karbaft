//! One `ai_invocation` row per model call: numbers and names only, never
//! prompt or reply text (that stays in `agent_message`). The row is written
//! outside the wallet transaction; the ledger stays the financial truth and
//! `'ai:' || turn_ref || ':' || call_index = wallet_hold.ref` joins the two.
//! [`captures_without_invocation`] is the operator query for the gap.

use crate::capability::CapabilityError;
use crate::clock::{Clock, to_db};
use anyhow::{Context, anyhow};
use serde::Serialize;
use sqlx::{Row, SqlitePool};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InvStatus {
    Ok,
    Error,
}

impl InvStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            InvStatus::Ok => "ok",
            InvStatus::Error => "error",
        }
    }

    fn parse(s: &str) -> anyhow::Result<InvStatus> {
        match s {
            "ok" => Ok(InvStatus::Ok),
            "error" => Ok(InvStatus::Error),
            other => Err(anyhow!("unknown invocation status {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCategory {
    Auth,
    Quota,
    Unavailable,
    InsufficientFunds,
    Other,
}

impl ErrorCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCategory::Auth => "auth",
            ErrorCategory::Quota => "quota",
            ErrorCategory::Unavailable => "unavailable",
            ErrorCategory::InsufficientFunds => "insufficient_funds",
            ErrorCategory::Other => "other",
        }
    }

    fn parse(s: &str) -> ErrorCategory {
        match s {
            "auth" => ErrorCategory::Auth,
            "quota" => ErrorCategory::Quota,
            "unavailable" => ErrorCategory::Unavailable,
            "insufficient_funds" => ErrorCategory::InsufficientFunds,
            _ => ErrorCategory::Other,
        }
    }
}

impl From<&CapabilityError> for ErrorCategory {
    fn from(e: &CapabilityError) -> ErrorCategory {
        match e {
            CapabilityError::Auth => ErrorCategory::Auth,
            CapabilityError::Quota => ErrorCategory::Quota,
            CapabilityError::Unavailable(_) | CapabilityError::Unknown(_) => {
                ErrorCategory::Unavailable
            }
            CapabilityError::InvalidRecipient | CapabilityError::Other(_) => ErrorCategory::Other,
        }
    }
}

/// One model call. `actor_sub` is the human on whose behalf the agent acts;
/// `agent_sub` is the agent actor's own sub (`agent:<actor_sub>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Invocation {
    pub turn_ref: String,
    /// The `n` of the hold ref `ai:{turn_ref}:{n}`.
    pub call_index: i64,
    pub conversation_id: String,
    pub actor_sub: String,
    pub agent_sub: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub cached_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub estimated_cost_rial: Option<i64>,
    /// `prices.ai_charge(usage)` plus the pictures' unit price.
    pub list_price_rial: i64,
    /// What the wallet actually debited (0 in free mode).
    pub customer_charge_rial: i64,
    pub latency_ms: Option<i64>,
    pub status: InvStatus,
    pub error_category: Option<ErrorCategory>,
    /// Function names only, never arguments.
    pub tool_call_names: Vec<String>,
    /// Pictures the call sent.
    pub images: i64,
}

impl Invocation {
    /// An error row: no usage, no price, no charge.
    pub fn failed(
        turn_ref: &str,
        call_index: i64,
        conversation_id: &str,
        actor_sub: &str,
        agent_sub: &str,
        category: ErrorCategory,
        latency_ms: Option<i64>,
    ) -> Invocation {
        Invocation {
            turn_ref: turn_ref.to_owned(),
            call_index,
            conversation_id: conversation_id.to_owned(),
            actor_sub: actor_sub.to_owned(),
            agent_sub: agent_sub.to_owned(),
            provider: None,
            model: None,
            prompt_tokens: None,
            completion_tokens: None,
            cached_tokens: None,
            reasoning_tokens: None,
            estimated_cost_rial: None,
            list_price_rial: 0,
            customer_charge_rial: 0,
            latency_ms,
            status: InvStatus::Error,
            error_category: Some(category),
            tool_call_names: Vec::new(),
            images: 0,
        }
    }
}

/// Appends the row. `actual_cost_rial` is always NULL (no provider reports it).
pub async fn record(pool: &SqlitePool, clock: &dyn Clock, row: &Invocation) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO ai_invocation
            (at, turn_ref, call_index, conversation_id, actor_sub, agent_sub, provider, model,
             prompt_tokens, completion_tokens, cached_tokens, reasoning_tokens,
             estimated_cost_rial, actual_cost_rial, list_price_rial, customer_charge_rial,
             latency_ms, status, error_category, tool_call_names, images)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(to_db(clock.now()))
    .bind(&row.turn_ref)
    .bind(row.call_index)
    .bind(&row.conversation_id)
    .bind(&row.actor_sub)
    .bind(&row.agent_sub)
    .bind(&row.provider)
    .bind(&row.model)
    .bind(row.prompt_tokens)
    .bind(row.completion_tokens)
    .bind(row.cached_tokens)
    .bind(row.reasoning_tokens)
    .bind(row.estimated_cost_rial)
    .bind(row.list_price_rial)
    .bind(row.customer_charge_rial)
    .bind(row.latency_ms)
    .bind(row.status.as_str())
    .bind(row.error_category.map(ErrorCategory::as_str))
    .bind(serde_json::to_string(&row.tool_call_names)?)
    .bind(row.images)
    .execute(pool)
    .await
    .context("recording ai invocation")?;
    Ok(())
}

/// A stored invocation: the row id and its `at` timestamp plus the data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InvocationRow {
    pub id: i64,
    pub at: String,
    #[serde(flatten)]
    pub inv: Invocation,
}

#[derive(Debug, Clone)]
pub struct InvocationFilter {
    pub status: Option<InvStatus>,
    pub conversation_id: Option<String>,
    /// Rows at or after this `at` (text compare on the `clock::to_db` shape).
    pub since: Option<String>,
    /// Clamped to 1..=500.
    pub limit: i64,
}

impl Default for InvocationFilter {
    fn default() -> Self {
        InvocationFilter {
            status: None,
            conversation_id: None,
            since: None,
            limit: 100,
        }
    }
}

/// Newest first.
pub async fn list(pool: &SqlitePool, f: &InvocationFilter) -> anyhow::Result<Vec<InvocationRow>> {
    let rows = sqlx::query(
        "SELECT id, at, turn_ref, call_index, conversation_id, actor_sub, agent_sub, provider, model,
                prompt_tokens, completion_tokens, cached_tokens, reasoning_tokens,
                estimated_cost_rial, list_price_rial, customer_charge_rial, latency_ms,
                status, error_category, tool_call_names, images
         FROM ai_invocation
         WHERE (?1 IS NULL OR status = ?1)
           AND (?2 IS NULL OR conversation_id = ?2)
           AND (?3 IS NULL OR at >= ?3)
         ORDER BY at DESC, id DESC
         LIMIT ?4",
    )
    .bind(f.status.map(InvStatus::as_str))
    .bind(&f.conversation_id)
    .bind(&f.since)
    .bind(f.limit.clamp(1, 500))
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|r| {
            Ok(InvocationRow {
                id: r.try_get("id")?,
                at: r.try_get("at")?,
                inv: Invocation {
                    turn_ref: r.try_get("turn_ref")?,
                    call_index: r.try_get("call_index")?,
                    conversation_id: r.try_get("conversation_id")?,
                    actor_sub: r.try_get("actor_sub")?,
                    agent_sub: r.try_get("agent_sub")?,
                    provider: r.try_get("provider")?,
                    model: r.try_get("model")?,
                    prompt_tokens: r.try_get("prompt_tokens")?,
                    completion_tokens: r.try_get("completion_tokens")?,
                    cached_tokens: r.try_get("cached_tokens")?,
                    reasoning_tokens: r.try_get("reasoning_tokens")?,
                    estimated_cost_rial: r.try_get("estimated_cost_rial")?,
                    list_price_rial: r.try_get("list_price_rial")?,
                    customer_charge_rial: r.try_get("customer_charge_rial")?,
                    latency_ms: r.try_get("latency_ms")?,
                    status: InvStatus::parse(&r.try_get::<String, _>("status")?)?,
                    error_category: r
                        .try_get::<Option<String>, _>("error_category")?
                        .as_deref()
                        .map(ErrorCategory::parse),
                    tool_call_names: serde_json::from_str(
                        &r.try_get::<String, _>("tool_call_names")?,
                    )?,
                    images: r.try_get("images")?,
                },
            })
        })
        .collect()
}

/// Hold refs (`ai:...`) with a capture in the ledger but no `ai_invocation`
/// row: model calls the ledger billed that telemetry never saw.
pub async fn captures_without_invocation(pool: &SqlitePool) -> anyhow::Result<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT h.ref FROM wallet_hold h
         WHERE h.ref LIKE 'ai:%'
           AND EXISTS (SELECT 1 FROM ledger_entry l WHERE l.hold_id = h.id AND l.kind = 'capture')
           AND NOT EXISTS (SELECT 1 FROM ai_invocation i
                           WHERE 'ai:' || i.turn_ref || ':' || i.call_index = h.ref)
         ORDER BY h.id",
    )
    .fetch_all(pool)
    .await?)
}
