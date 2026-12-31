//! The control room's check of the public demos; the door `GET /demo/{trade}`
//! is the fleet module's.
//!
//! The check asks each listed demo for its front page every ten minutes: a
//! GET with a short time limit, no redirect followed, a bounded read. What
//! makes it ready are the module's front-page rules
//! ([`karb_module_fleet::inspect`]).
//!
//! A page that breaks one of these rules puts the demo down at once, as does
//! an address that may no longer be listed (without any request). No answer,
//! a slow one or a front page of another status counts towards three in a
//! row. The row records the codes of what failed
//! ([`karb_module_fleet::demo_code`]).

use super::DemoProbe;
use crate::app::AppState;
use crate::sample_site::{INTAKE_DISCARDED, LINE_AR, LINE_EN, LINE_FA, LINE_PT};
use crate::supervise::supervise_on;
use chrono::{DateTime, Utc};
use karb_core::auth::Actor;
use karb_core::clock::to_db;
use karb_core::ctx::Ctx;
use karb_module_fleet::{
    CHECK_CAUSE, CHECK_EVERY_SECS, CheckResult, DemoRow, Sample, Verdict, demo_code as code,
    inspect, listed_demos, made_for_a_prospect, own_host, provision_zone,
};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::MissedTickBehavior;

const DEMO_TASK: &str = "fleet-demos";
/// How often the task looks for a demo that is due (a new row waits no longer).
const TICK: Duration = Duration::from_secs(60);
const DOWN_AFTER: u32 = 3;
const SAMPLE: Sample<'static> = Sample {
    lines: &[LINE_FA, LINE_AR, LINE_EN, LINE_PT],
    intake_discarded: INTAKE_DISCARDED,
};
/// The host a listed row may send a visitor to, by today's rules, or the
/// code of the rule that says no.
async fn listable_host<'a>(
    state: &AppState,
    row: &'a DemoRow,
) -> anyhow::Result<Result<&'a str, &'static str>> {
    let mut conn = state.read_pool.acquire().await?;
    let Some(zone) = provision_zone(&mut conn).await? else {
        return Ok(Err(code::ADDRESS));
    };
    let Some(host) = own_host(&row.data.address, &zone) else {
        return Ok(Err(code::ADDRESS));
    };
    Ok(if made_for_a_prospect(&mut conn, host).await? {
        Err(code::PROSPECT)
    } else {
        Ok(host)
    })
}

fn due(row: &DemoRow, now: DateTime<Utc>) -> bool {
    row.current_check().is_none_or(|c| {
        DateTime::parse_from_rfc3339(&c.checked_at).map_or(true, |at| {
            (now - at.to_utc()).num_seconds() >= CHECK_EVERY_SECS
        })
    })
}

/// One round: every listed demo that is due at `now`. Errors are logged per
/// row and never stop the others.
pub async fn check_demos(state: &AppState, probe: &dyn DemoProbe, now: DateTime<Utc>) {
    if !state.modules.is_enabled("fleet") {
        return;
    }
    let rows = async {
        let mut conn = state.read_pool.acquire().await?;
        listed_demos(&mut conn).await
    };
    let rows = match rows.await {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "demo check: rows not read");
            return;
        }
    };
    for row in rows.iter().filter(|r| due(r, now)) {
        let host = match listable_host(state, row).await {
            Ok(h) => h,
            Err(e) => {
                tracing::warn!(demo = %row.id, error = %e, "demo check: rules not read");
                continue;
            }
        };
        let verdict = match host {
            Ok(host) => inspect(probe, host, &SAMPLE).await,
            Err(code) => {
                let mut verdict = Verdict::default();
                verdict.broke(code);
                verdict
            }
        };
        save(state, row, verdict, now).await;
    }
}

/// `fleet.demo.record` as the system actor, cause [`CHECK_CAUSE`].
async fn save(state: &AppState, row: &DemoRow, verdict: Verdict, now: DateTime<Utc>) {
    let last = row.current_check();
    let mut next = row.data.clone();
    next.failed = verdict.codes.join(" ");
    next.advice = verdict
        .codes
        .iter()
        .map(|c| code::advice(c))
        .collect::<Vec<_>>()
        .join("\n");
    (next.check_result, next.failures) = if verdict.codes.is_empty() {
        (CheckResult::Up, 0)
    } else if verdict.at_once {
        (CheckResult::Down, DOWN_AFTER)
    } else {
        let failures = last.map_or(0, |c| c.failures).saturating_add(1);
        let result = if failures >= DOWN_AFTER {
            CheckResult::Down
        } else {
            match last {
                Some(c) if c.up => CheckResult::Up,
                // Not up before: what it was, unless the address is new.
                Some(_) => row.data.check_result,
                None => CheckResult::Never,
            }
        };
        (result, failures)
    };
    next.checked_at = Some(to_db(now));
    let mut actor = Actor::job(&[]);
    actor.perms = vec!["fleet_demo:write".to_owned()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some(CHECK_CAUSE.to_owned()),
    };
    let input = json!({
        "id": row.id, "version": row.version,
        "check_result": next.check_result, "failed": next.failed, "advice": next.advice,
        "failures": next.failures, "checked_at": next.checked_at,
    });
    if let Err(e) = state.commands.run(&ctx, "fleet.demo.record", input).await {
        tracing::warn!(demo = %row.id, error = %e.code(), "demo check: result not saved");
    }
}

/// Starts `fleet-demos` on the state's task board.
pub fn spawn_demo_checker(state: &AppState, probe: Arc<dyn DemoProbe>) {
    let app = state.clone();
    supervise_on(&state.tasks, DEMO_TASK, move || {
        let (app, probe) = (app.clone(), probe.clone());
        async move {
            let mut tick = tokio::time::interval(TICK);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                app.maintenance.open().await;
                check_demos(&app, probe.as_ref(), app.clock.now()).await;
            }
        }
    });
}
