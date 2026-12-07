//! Liveness and readiness.
//!
//! `GET /healthz` (and `ground health`): the process answers and the
//! database reads. `GET /readyz` (and `ground health --ready`, H0-12): the
//! site can actually do its job: the database takes writes, migrations are
//! current, notifications flow and the audit chain verifies.

use crate::app::AppState;
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use ground_core::{clock, db, eventlog};
use serde::Serialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub fn health_router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
}

/// 200 `ok` when the database answers, 503 otherwise.
async fn healthz(State(state): State<AppState>) -> (StatusCode, &'static str) {
    match sqlx::query("select 1").execute(&state.pool).await {
        Ok(_) => (StatusCode::OK, "ok"),
        Err(err) => {
            tracing::warn!(%err, "health check: database unavailable");
            (StatusCode::SERVICE_UNAVAILABLE, "db unavailable")
        }
    }
}

/// The oldest a due message may wait before deliveries count as stuck.
pub const OUTBOX_MAX_WAIT_MINUTES: i64 = 15;
const AUDIT_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// The last `audit verify` this process ran.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AuditStatus {
    pub last_verified_at: Option<String>,
    /// `None` until the first verification has run.
    pub ok: Option<bool>,
    pub first_bad_seq: Option<i64>,
    pub events: i64,
}

/// Verifies the chain now and records the result for `/readyz`.
pub async fn refresh_audit(state: &AppState) {
    let status = match eventlog::verify(&state.pool).await {
        Ok(v) => {
            if let Some(seq) = v.first_bad_seq {
                tracing::error!(seq, "audit chain broken");
            }
            AuditStatus {
                last_verified_at: Some(clock::to_db(state.clock.now())),
                ok: Some(v.first_bad_seq.is_none()),
                first_bad_seq: v.first_bad_seq,
                events: v.rows,
            }
        }
        Err(e) => {
            tracing::warn!(error = %e, "audit verify failed to run");
            return;
        }
    };
    *state.audit.write().expect("audit status lock") = status;
}

/// Verifies the chain at start-up and then daily (supervised, H0-5).
pub fn spawn_audit_verifier(state: AppState) {
    crate::supervise::supervise("audit-verify", move || {
        let state = state.clone();
        async move {
            let mut tick = tokio::time::interval(AUDIT_EVERY);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                refresh_audit(&state).await;
            }
        }
    });
}

/// 200 `ready` when every check passes, 503 `not_ready` otherwise; the
/// body lists each check. Counts only, never message contents.
async fn readyz(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let now = state.clock.now();
    let writable = match sqlx::query(
        "INSERT INTO heartbeat (id, at) VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET at = excluded.at",
    )
    .bind(clock::to_db(now))
    .execute(&state.pool)
    .await
    {
        Ok(_) => true,
        Err(err) => {
            tracing::error!(%err, "readiness: database refuses writes");
            false
        }
    };
    let (applied, carried) = db::migration_status(&state.pool).await.unwrap_or((-1, -1));
    let migrations_current = applied >= 0 && applied == carried;

    let outbox: (i64, Option<String>, i64, i64) = sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM outbox WHERE status = 'pending'),
            (SELECT MIN(next_at) FROM outbox WHERE status = 'pending' AND next_at <= ?1),
            (SELECT COUNT(*) FROM outbox WHERE status = 'failed' AND next_at > ?2),
            (SELECT COUNT(*) FROM outbox WHERE status = 'failed')",
    )
    .bind(clock::to_db(now))
    .bind(clock::to_db(now - chrono::Duration::hours(24)))
    .fetch_one(&state.pool)
    .await
    .unwrap_or((-1, None, -1, -1));
    let (pending, oldest_due, failed_24h, failed_total) = outbox;
    let oldest_due_minutes = oldest_due
        .as_deref()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| (now - t.with_timezone(&chrono::Utc)).num_minutes().max(0));
    let outbox_ok = pending >= 0
        && failed_24h == 0
        && oldest_due_minutes.is_none_or(|m| m < OUTBOX_MAX_WAIT_MINUTES);

    let audit = state.audit.read().expect("audit status lock").clone();
    // Not verified yet (start-up) counts as ready; a broken chain does not.
    let audit_ok = audit.ok != Some(false);

    let ready = writable && migrations_current && outbox_ok && audit_ok;
    let body = json!({
        "status": if ready { "ready" } else { "not_ready" },
        "checks": {
            "database_writable": writable,
            "migrations": {"current": migrations_current, "applied": applied, "carried": carried},
            "outbox": {
                "ok": outbox_ok,
                "pending": pending,
                "oldest_due_minutes": oldest_due_minutes,
                "failed_24h": failed_24h,
                "failed_total": failed_total,
            },
            "audit": audit,
        }
    });
    let code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(body))
}

/// The address a local probe should dial: an unspecified bind (0.0.0.0 or ::) means loopback.
pub fn probe_addr(bind: SocketAddr) -> SocketAddr {
    let mut addr = bind;
    if addr.ip().is_unspecified() {
        addr.set_ip(match bind {
            SocketAddr::V4(_) => std::net::Ipv4Addr::LOCALHOST.into(),
            SocketAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into(),
        });
    }
    addr
}

/// Probe `path` (`/healthz` or `/readyz`) over plain TCP (no HTTP client,
/// no shell: the image is `FROM scratch`).
pub fn probe(bind: SocketAddr, path: &str, timeout: Duration) -> Result<(), String> {
    let addr = probe_addr(bind);
    let mut stream =
        TcpStream::connect_timeout(&addr, timeout).map_err(|e| format!("{addr}: {e}"))?;
    stream.set_read_timeout(Some(timeout)).ok();
    stream.set_write_timeout(Some(timeout)).ok();
    stream
        .write_all(
            format!("GET {path} HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .map_err(|e| e.to_string())?;
    let mut head = [0u8; 16];
    let n = stream.read(&mut head).map_err(|e| e.to_string())?;
    let status = String::from_utf8_lossy(&head[..n]);
    if status.starts_with("HTTP/1.1 200") || status.starts_with("HTTP/1.0 200") {
        Ok(())
    } else {
        Err(format!(
            "unhealthy: {}",
            status.lines().next().unwrap_or("")
        ))
    }
}
