//! Liveness, readiness and their background inputs (H0-12, corrected by
//! #58 / decision D2).
//!
//! - `GET /healthz` (and `karb health`): public. The process answers and
//!   the database reads; `ok` (`maintenance` while the site is closed for an
//!   upgrade, still 200) or 503, no details, no writes.
//! - `GET /readyz` (and `karb health --ready`): loopback only, never
//!   through the proxy (a request carrying a forwarding header gets 404).
//!   Ready when the background write probe succeeded within 90 s, every
//!   migration the binary carries is applied, the audit chain verified
//!   within 26 h, and no critical task is crash-looping. The body names
//!   each check and its state, nothing else. Outbox and provider state are
//!   deliberately not inputs: a provider outage must not take the site out
//!   of rotation. They are reported by `karb status` (see `status.rs`).

use crate::app::AppState;
use crate::supervise::supervise_on;
use axum::{
    Json, Router,
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use karb_core::{clock, db, eventlog};
use serde_json::json;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub fn health_router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
}

/// Every readiness check (and `/healthz`) gives up after this long.
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(2);
/// How often the background probe writes the heartbeat row.
pub const PROBE_EVERY: Duration = Duration::from_secs(30);
/// The oldest a successful probe may be for the site to count as ready.
pub const PROBE_MAX_AGE: Duration = Duration::from_secs(90);
/// The oldest an audit verification may be (it runs daily).
pub const AUDIT_MAX_AGE_HOURS: i64 = 26;
const AUDIT_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// Supervised tasks whose crash loop makes the site not ready. The outbox
/// worker and the Bale link poller are provider-facing and excluded.
pub const CRITICAL_TASKS: &[&str] = &[
    "readiness-probe",
    "audit-verify",
    "retention-sweep",
    "live-reloader",
];

/// 200 `ok`, or `maintenance` ([`crate::maintenance`]), when the database
/// answers a read; 503 `unavailable` otherwise.
async fn healthz(State(state): State<AppState>) -> (StatusCode, &'static str) {
    let read =
        tokio::time::timeout(CHECK_TIMEOUT, sqlx::query("select 1").execute(&state.pool)).await;
    match read {
        Ok(Ok(_)) if state.maintenance.on() => (StatusCode::OK, "maintenance"),
        Ok(Ok(_)) => (StatusCode::OK, "ok"),
        Ok(Err(err)) => {
            tracing::warn!(%err, "health check: database unavailable");
            (StatusCode::SERVICE_UNAVAILABLE, "unavailable")
        }
        Err(_) => {
            tracing::warn!("health check: database read timed out");
            (StatusCode::SERVICE_UNAVAILABLE, "unavailable")
        }
    }
}

/// The background write probe's last success.
#[derive(Debug, Default)]
pub struct Readiness {
    last_probe_ok: Mutex<Option<Instant>>,
}

impl Readiness {
    pub fn last_probe_ok(&self) -> Option<Instant> {
        *self.last_probe_ok.lock().expect("readiness lock")
    }

    pub fn set_last_probe_ok(&self, at: Option<Instant>) {
        *self.last_probe_ok.lock().expect("readiness lock") = at;
    }
}

/// Writes the heartbeat row once (bounded by [`CHECK_TIMEOUT`]) and, on
/// success, records it for `/readyz`. Returns whether the write landed.
pub async fn write_probe(state: &AppState) -> bool {
    // Why direct (`heartbeat`): the server's probe that the pool can write; it is no module, and
    // the kernel reaches a table only from one.
    let write = tokio::time::timeout(
        CHECK_TIMEOUT,
        sqlx::query(
            "INSERT INTO heartbeat (id, at) VALUES (1, ?) \
             ON CONFLICT(id) DO UPDATE SET at = excluded.at",
        )
        .bind(clock::to_db(state.clock.now()))
        .execute(&state.pool),
    )
    .await;
    match write {
        Ok(Ok(_)) => {
            state.readiness.set_last_probe_ok(Some(Instant::now()));
            true
        }
        Ok(Err(err)) => {
            tracing::error!(%err, "readiness probe: database refuses writes");
            false
        }
        Err(_) => {
            tracing::error!("readiness probe: write timed out");
            false
        }
    }
}

/// Probes a write at start-up and then every [`PROBE_EVERY`] (supervised).
pub fn spawn_write_probe(state: AppState) {
    let tasks = state.tasks.clone();
    supervise_on(&tasks, "readiness-probe", move || {
        let state = state.clone();
        async move {
            let mut tick = tokio::time::interval(PROBE_EVERY);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                write_probe(&state).await;
            }
        }
    });
}

/// Where the audit-chain verification stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AuditState {
    /// No verification has finished yet (start-up).
    #[default]
    Initializing,
    Ok,
    /// The chain was tampered with.
    Broken,
    /// The walk itself failed to run.
    Failed,
}

impl AuditState {
    pub fn as_str(self) -> &'static str {
        match self {
            AuditState::Initializing => "initializing",
            AuditState::Ok => "ok",
            AuditState::Broken => "broken",
            AuditState::Failed => "failed",
        }
    }
}

/// The last `audit verify` this process ran.
#[derive(Debug, Clone, Default)]
pub struct AuditStatus {
    pub state: AuditState,
    /// When the last walk finished (successfully or not).
    pub verified_at: Option<DateTime<Utc>>,
    pub first_bad_seq: Option<i64>,
}

/// Verifies the chain now and records the result for `/readyz`.
pub async fn refresh_audit(state: &AppState) {
    let now = state.clock.now();
    let status = match eventlog::verify(&state.pool).await {
        Ok(v) => {
            if let Some(seq) = v.first_bad_seq {
                tracing::error!(seq, "audit chain broken");
            }
            AuditStatus {
                state: if v.first_bad_seq.is_none() {
                    AuditState::Ok
                } else {
                    AuditState::Broken
                },
                verified_at: Some(now),
                first_bad_seq: v.first_bad_seq,
            }
        }
        Err(e) => {
            tracing::error!(error = %e, "audit verify failed to run");
            AuditStatus {
                state: AuditState::Failed,
                verified_at: Some(now),
                first_bad_seq: None,
            }
        }
    };
    *state.audit.write().expect("audit status lock") = status;
}

/// Verifies the chain at start-up and then daily (supervised, H0-5).
pub fn spawn_audit_verifier(state: AppState) {
    let tasks = state.tasks.clone();
    supervise_on(&tasks, "audit-verify", move || {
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

/// Whether a request came through a reverse proxy or from off the host:
/// `/readyz` is then hidden (404).
fn off_host(headers: &HeaderMap, peer: Option<SocketAddr>) -> bool {
    let proxied = ["x-forwarded-for", "forwarded", "x-real-ip"]
        .iter()
        .any(|h| headers.contains_key(*h));
    proxied || peer.is_some_and(|p| !p.ip().is_loopback())
}

/// The four readiness checks and their states (`ok` when passing). Shared
/// by `/readyz` and the owner's overview (`GET /v1/overview`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadyChecks {
    pub write_probe: &'static str,
    pub migrations: &'static str,
    pub audit: &'static str,
    pub tasks: &'static str,
}

impl ReadyChecks {
    pub fn ready(&self) -> bool {
        [self.write_probe, self.migrations, self.audit, self.tasks]
            .iter()
            .all(|s| *s == "ok")
    }
}

/// Runs the readiness checks (each bounded by [`CHECK_TIMEOUT`]).
pub async fn ready_checks(state: &AppState) -> ReadyChecks {
    let write_probe = match state.readiness.last_probe_ok() {
        Some(at) if at.elapsed() <= PROBE_MAX_AGE => "ok",
        _ => "stale",
    };

    let migrations =
        match tokio::time::timeout(CHECK_TIMEOUT, db::migration_status(&state.pool)).await {
            Ok(Ok((applied, carried))) if applied == carried => "ok",
            Ok(Ok(_)) => "pending",
            Ok(Err(err)) => {
                tracing::error!(%err, "readiness: migration status unavailable");
                "unknown"
            }
            Err(_) => "timeout",
        };

    let audit = state.audit.read().expect("audit status lock").clone();
    let audit_state = match audit.state {
        AuditState::Ok
            if audit.verified_at.is_some_and(|t| {
                state.clock.now() - t <= chrono::Duration::hours(AUDIT_MAX_AGE_HOURS)
            }) =>
        {
            "ok"
        }
        AuditState::Ok => "stale",
        other => other.as_str(),
    };

    let tasks = if CRITICAL_TASKS.iter().any(|t| state.tasks.crash_looping(t)) {
        "crash_loop"
    } else {
        "ok"
    };

    ReadyChecks {
        write_probe,
        migrations,
        audit: audit_state,
        tasks,
    }
}

/// 200 `ready` when every check passes, 503 `not_ready` otherwise; 404 when
/// asked through a proxy or from another host. The body lists each check's
/// name and state only.
async fn readyz(State(state): State<AppState>, req: Request) -> Response {
    let peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0);
    if off_host(req.headers(), peer) {
        return StatusCode::NOT_FOUND.into_response();
    }

    let checks = ready_checks(&state).await;
    let ready = checks.ready();
    let body = json!({
        "status": if ready { "ready" } else { "not_ready" },
        "checks": {
            "write_probe": checks.write_probe,
            "migrations": checks.migrations,
            "audit": checks.audit,
            "tasks": checks.tasks,
        }
    });
    let code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(body)).into_response()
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
