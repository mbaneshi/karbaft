//! `GET /v1/overview` (polish note 65): the dashboard home's site overview,
//! for the owner (`site:status`; the owner holds `*:*`). Read-only and
//! metadata only: states, counts, times and provider kinds, never a secret,
//! a key, a path, a recipient or a message.
//!
//! Health folds the readiness checks `/readyz` runs ([`health::ready_checks`])
//! with what `karb status` adds (outbox backlog and failures, backup age):
//! a failed readiness check is `critical`; an outbox problem or an overdue
//! backup is `degraded`. Wallet balance, visits and the failed-message list
//! have their own endpoints; this one adds only what they lack (this
//! month's spend, the newest migration and backup, the connected services).

use crate::{
    api::{auth::CurrentUser, site},
    app::AppState,
    brief, health,
    problem::Problem,
    status::{self, BACKUP_MAX_AGE_HOURS},
};
use axum::{Json, Router, extract::State, routing::get};
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use karb_core::{backup, bot_link, clock, db, policy::Decision};
use serde::Serialize;

pub fn routes() -> Router<AppState> {
    Router::new().route("/overview", get(overview))
}

/// The permission behind the overview; only `*:*` (the owner) holds it.
pub const PERMISSION: &str = "site:status";

#[derive(Debug, Serialize)]
pub struct Overview {
    pub health: Health,
    pub version: site::VersionInfo,
    pub migrations: Migrations,
    pub backup: Backup,
    pub services: Services,
    pub outbox: Outbox,
    pub alerts: Alerts,
    pub spend: Spend,
    /// The one channel a morning brief queued now would use: `bale`, `sms`
    /// or `none`.
    pub brief_channel: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Alerts {
    /// Visitor requests arrive but no owner alert target is set (#321).
    pub unheard: bool,
    /// Unheard only because the site has no SMS provider for the mobile set.
    pub no_provider: bool,
}

#[derive(Debug, Serialize)]
pub struct Health {
    /// `healthy`, `degraded` or `critical`.
    pub level: &'static str,
    /// The readiness checks by name, each `ok` or what is wrong.
    pub checks: Vec<Check>,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub name: &'static str,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Migrations {
    pub applied: i64,
    pub carried: i64,
    /// The newest applied migration's number and when it ran (UTC).
    pub last_version: Option<i64>,
    pub last_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Backup {
    /// When the newest backup was taken (UTC), if one was recorded.
    pub last_at: Option<String>,
    /// Older than a day and a bit: the daily backup did not run.
    pub overdue: bool,
}

#[derive(Debug, Serialize)]
pub struct Services {
    pub ai: Provider,
    pub sms: Provider,
    pub bale: Bale,
    pub payments: Payments,
}

/// A provider kind by configured entries: ids or kinds only.
#[derive(Debug, Serialize)]
pub struct Provider {
    pub configured: bool,
    pub providers: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Bale {
    /// The site has its own Bale bot (`[bale]`).
    pub own_bot: bool,
    /// The signed-in owner linked a chat with the shared bot.
    pub linked: bool,
}

#[derive(Debug, Serialize)]
pub struct Payments {
    pub configured: bool,
    /// The gateway's shared test merchant, not real money.
    pub test_mode: bool,
}

#[derive(Debug, Serialize)]
pub struct Outbox {
    pub pending: i64,
    pub failed: i64,
    pub failed_24h: i64,
    pub stuck: bool,
    /// When the oldest message still waiting was queued.
    pub waiting_since: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Spend {
    /// The first day of this Jalali month in the site's zone, `YYYY-MM-DD`.
    pub month_from: String,
    /// Charges captured from the wallet since then.
    pub month_rial: i64,
}

async fn overview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Overview>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, PERMISSION) {
        return Err(Problem::forbidden());
    }
    let internal = |e: anyhow::Error| Problem::internal(&e);
    let now = state.clock.now();
    let pool = &state.pool;

    let checks = health::ready_checks(&state).await;
    let counts = status::outbox_counts(pool, now)
        .await
        .map_err(|e| internal(e.into()))?;

    let (_, waiting_since) = status::outbox_waiting(pool)
        .await
        .map_err(|e| internal(e.into()))?;

    let (applied, carried) = db::migration_status(pool).await.map_err(internal)?;
    let last: Option<(i64, String)> = sqlx::query_as(
        "SELECT version, installed_on FROM _sqlx_migrations \
         WHERE success = 1 ORDER BY version DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| internal(e.into()))?;

    let backup_at = backup::last_recorded(pool).await.map_err(internal)?;
    let overdue = backup_at.is_some_and(|t| now - t > Duration::hours(BACKUP_MAX_AGE_HOURS));

    let alerts = status::alerts(pool, &state.config)
        .await
        .map_err(internal)?;

    let has_messenger = state.config.bale.is_some();
    let level = if !checks.ready() {
        "critical"
    } else if counts.failed_24h > 0
        || counts.stuck()
        || (counts.pending > 0 && !has_messenger)
        || overdue
        || alerts.unheard()
    {
        "degraded"
    } else {
        "healthy"
    };

    let linked = !bot_link::list(pool, state.clock.as_ref(), &user.sub)
        .await
        .map_err(internal)?
        .is_empty();

    let notify = state
        .settings
        .get_typed()
        .await
        .map_err(|e| Problem::internal(&e))?;
    let brief_channel = brief::channel(
        &brief::recipients(
            pool,
            notify,
            has_messenger,
            !state.config.sms.is_empty(),
            now,
        )
        .await
        .map_err(|e| Problem::internal(&e))?,
    );

    let month_start = jalali_month_start(now, state.config.tz());
    let month_rial: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_rial), 0) FROM ledger_entry \
         WHERE kind = 'capture' AND at >= ?",
    )
    .bind(clock::to_db(month_start.1))
    .fetch_one(pool)
    .await
    .map_err(|e| internal(e.into()))?;

    let config = &state.config;
    Ok(Json(Overview {
        health: Health {
            level,
            checks: vec![
                Check {
                    name: "write_probe",
                    state: checks.write_probe,
                },
                Check {
                    name: "migrations",
                    state: checks.migrations,
                },
                Check {
                    name: "audit",
                    state: checks.audit,
                },
                Check {
                    name: "tasks",
                    state: checks.tasks,
                },
            ],
        },
        version: site::VersionInfo {
            version: site::VERSION.to_owned(),
            build: site::BUILD.to_owned(),
        },
        migrations: Migrations {
            applied,
            carried,
            last_version: last.as_ref().map(|(v, _)| *v),
            last_at: last.and_then(|(_, at)| sqlite_utc(&at)),
        },
        backup: Backup {
            last_at: backup_at.map(clock::to_db),
            overdue,
        },
        services: Services {
            ai: Provider {
                configured: !config.ai.is_empty(),
                providers: config.ai.iter().map(|a| a.id.clone()).collect(),
            },
            sms: Provider {
                configured: !config.sms.is_empty(),
                providers: config.sms.iter().map(|s| s.provider.clone()).collect(),
            },
            bale: Bale {
                own_bot: has_messenger,
                linked,
            },
            payments: Payments {
                configured: config.zibal.is_some() || config.zarinpal.is_some(),
                test_mode: config.zibal.as_ref().is_some_and(|z| z.merchant == "zibal")
                    || config.zarinpal.as_ref().is_some_and(|z| {
                        z.api_base
                            .as_ref()
                            .and_then(|u| u.host_str())
                            .is_some_and(|h| h.starts_with("sandbox."))
                    }),
            },
        },
        outbox: Outbox {
            pending: counts.pending,
            failed: counts.failed,
            failed_24h: counts.failed_24h,
            stuck: counts.stuck(),
            waiting_since,
        },
        alerts: Alerts {
            unheard: alerts.unheard(),
            no_provider: alerts.no_provider(),
        },
        spend: Spend {
            month_from: month_start.0.format("%Y-%m-%d").to_string(),
            month_rial,
        },
        brief_channel,
    }))
}

/// The first day of `now`'s Jalali month in `tz`, as that local day and as
/// the instant its midnight begins.
pub fn jalali_month_start(now: DateTime<Utc>, tz: chrono_tz::Tz) -> (NaiveDate, DateTime<Utc>) {
    let local = now.with_timezone(&tz).date_naive();
    let (_, _, jd) = karb_core::jalali::to_jalali(local.year(), local.month(), local.day());
    let first = local - Duration::days(i64::from(jd) - 1);
    let midnight = first.and_hms_opt(0, 0, 0).expect("midnight exists");
    let start = tz
        .from_local_datetime(&midnight)
        .earliest()
        .map(|t| t.with_timezone(&Utc))
        .unwrap_or_else(|| midnight.and_utc());
    (first, start)
}

/// SQLite's `CURRENT_TIMESTAMP` text (`YYYY-MM-DD HH:MM:SS`, UTC) as RFC 3339.
fn sqlite_utc(t: &str) -> Option<String> {
    chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|t| clock::to_db(t.and_utc()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_starts_on_the_first_of_the_jalali_month_in_tehran() {
        // 2026-12-10 12:00 UTC is 19 Azar 1405; 1 Azar 1405 is 2026-11-22.
        let now = Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap();
        let (day, at) = jalali_month_start(now, chrono_tz::Asia::Tehran);
        assert_eq!(day, NaiveDate::from_ymd_opt(2026, 11, 22).unwrap());
        // Tehran is UTC+3:30 (no daylight saving since 2022).
        assert_eq!(at, Utc.with_ymd_and_hms(2026, 11, 21, 20, 30, 0).unwrap());
    }

    #[test]
    fn the_first_day_of_a_month_is_its_own_start() {
        // 2026-11-22 (1 Azar) at 00:10 Tehran time.
        let now = Utc.with_ymd_and_hms(2026, 11, 21, 20, 40, 0).unwrap();
        let (day, _) = jalali_month_start(now, chrono_tz::Asia::Tehran);
        assert_eq!(day, NaiveDate::from_ymd_opt(2026, 11, 22).unwrap());
    }

    #[test]
    fn sqlite_times_become_rfc3339() {
        assert_eq!(
            sqlite_utc("2026-12-09 08:15:00").as_deref(),
            Some("2026-12-09T08:15:00.000Z")
        );
        assert_eq!(sqlite_utc("not a time"), None);
    }
}
