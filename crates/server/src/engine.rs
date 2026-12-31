//! The agent engine's wiring: its stores and commands at every boot, and
//! its minute tick when `<data_dir>/engine/` holds a valid config.

use crate::app::AppState;
use crate::engine_alerts::OwnerAlertSink;
use crate::supervise::supervise_on;
use karb_core::auth::Actor;
use karb_core::capability::{AiProvider, CapabilityError};
use karb_core::clock::Clock;
use karb_core::ids::IdGen;
use karb_core::proposal::Proposals;
use karb_engine::agent::AgentDeps;
use karb_engine::{
    AlertSink, ApprovalStore, Assistant, AssistantDeps, AssistantEngine, BudgetGuard, ConfigHash,
    ConfigStore, Control, Credit, CreditSource, CreditWatch, EngineConfig, EngineDeps, EngineGuard,
    ExchangeRate, Gateway, GuardLimits, Guarded, Journal, ProviderCost, RunStore, Runner,
    Scheduler, WorkflowStore, Workflows, check_against_registry, gateway::Jitter, tool_autonomy,
};
use karb_provider_openai_compat::OpenAiCompat;
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::MissedTickBehavior;

/// The engine's config lives in `<data_dir>/engine/` (per site).
const ENGINE_DIR: &str = "engine";
const ENGINE_TICK_EVERY: Duration = Duration::from_secs(60);
/// The engine's one worker in this process.
const ENGINE_WORKER: &str = "server";
/// The `[[ai]]` host whose balance the runway check reads.
const AVALAI_HOST: &str = "api.avalai.ir";

/// The engine's stores, built once at boot: the `engine.*` commands and the
/// runner share them (and so share one spend lock).
pub(crate) struct EngineBoot {
    pub(crate) approvals: ApprovalStore,
    pub(crate) control: Control,
    pub(crate) budgets: BudgetGuard,
    /// What `engine.workflow.*` and `engine.run.start` work with.
    pub(crate) workflows: Workflows,
    sink: Arc<dyn AlertSink>,
    /// The site's engine config, when present and valid: only then does
    /// the engine tick run.
    loaded: Option<Arc<(EngineConfig, ConfigHash)>>,
}

/// The chat assistant on the engine, built at every boot: a site with no
/// engine folder gets the built-in config. Whether chat uses it is the
/// site's switch (`engine.assistant.set`), off until set.
pub(crate) async fn assistant(
    engine: &EngineBoot,
    pool: &SqlitePool,
    clock: &Arc<dyn Clock>,
    ids: &Arc<dyn IdGen>,
    agent: &AgentDeps,
) -> anyhow::Result<Assistant> {
    let deps = AssistantDeps {
        commands: agent.commands.clone(),
        changesets: agent.changesets.clone(),
        settings: agent.settings.clone(),
        entities: agent.entities.clone(),
        page: agent.page.clone(),
        records: agent.records.clone(),
    };
    let stores = AssistantEngine {
        pool: pool.clone(),
        gate: agent.gate.clone(),
        control: engine.control.clone(),
        approvals: engine.approvals.clone(),
        budgets: engine.budgets.clone(),
        sink: engine.sink.clone(),
        clock: clock.clone(),
        ids: ids.clone(),
    };
    let site = engine.loaded.as_deref().map(|(cfg, _)| cfg.clone());
    Assistant::new(deps, stores, site).await
}

/// Creates the engine's tables and stores. A missing or broken engine
/// config is logged and leaves the engine off; it never stops the server.
pub(crate) async fn engine_boot(
    data_dir: &Path,
    pool: &SqlitePool,
    clock: &Arc<dyn Clock>,
    ids: &Arc<dyn IdGen>,
    proposals: &Proposals,
) -> anyhow::Result<EngineBoot> {
    karb_engine::schema::setup(pool).await?;
    let dir = data_dir.join(ENGINE_DIR);
    let loaded = if matches!(dir.try_exists(), Ok(false)) {
        tracing::info!(dir = %dir.display(), "no engine config directory; agent engine off");
        None
    } else {
        // `ConfigError` names the file and key, never a value.
        karb_engine::load_dir(&dir)
            .inspect_err(|e| tracing::error!(error = %e, "engine config invalid; agent engine off"))
            .ok()
            .map(Arc::new)
    };
    let budgets = loaded
        .as_deref()
        .map(|(cfg, _)| cfg.budgets.clone())
        .unwrap_or_default();
    let sink: Arc<dyn AlertSink> = Arc::new(OwnerAlertSink::new(
        pool.clone(),
        clock.clone(),
        ids.clone(),
    ));
    let control = Control::new(pool.clone(), clock.clone());
    proposals.limit("engine", budgets.max_pending_approvals);
    // The kill switches hold approved actions too, not only new steps.
    proposals.guard(
        "engine",
        Arc::new(EngineGuard::new(pool.clone(), control.clone())),
    );
    Ok(EngineBoot {
        approvals: ApprovalStore::new(proposals.clone(), pool.clone()).with_ttl(
            chrono::Duration::hours(i64::from(budgets.approval_ttl_hours)),
        ),
        control,
        workflows: Workflows {
            runs: RunStore::new(pool.clone(), clock.clone()),
            switches: WorkflowStore::new(pool.clone(), clock.clone()),
            loaded: loaded.clone(),
            pool: pool.clone(),
        },
        budgets: BudgetGuard::new(pool.clone(), clock.clone(), budgets, sink.clone()),
        sink,
        loaded,
    })
}

/// Backoff before retrying a provider: 250 ms x 2^(attempt-1), plus a
/// random 0-100 % of that.
fn engine_backoff(attempt: u32) -> Duration {
    let base =
        Duration::from_millis(250).saturating_mul(2u32.saturating_pow(attempt.saturating_sub(1)));
    base.saturating_add(base.mul_f64(rand::random::<f64>()))
}

/// AvalAI's balance endpoint, as the engine's credit source.
struct AvalaiCreditSource(Arc<OpenAiCompat>);

#[async_trait::async_trait]
impl CreditSource for AvalaiCreditSource {
    async fn credit(&self) -> Result<Credit, CapabilityError> {
        let c = self.0.avalai_credit().await?;
        Ok(Credit {
            remaining_irt: c.remaining_irt,
            exchange_rate: c.exchange_rate,
        })
    }
}

/// What the engine tick drives.
struct EngineTick {
    runner: Runner,
    scheduler: Scheduler,
}

/// The balance runway watch, when an `[[ai]]` entry is AvalAI. It shares
/// `rate` with the engine's cost model, which charges in dollars at the
/// rate the last balance check read.
fn credit_watch(
    state: &AppState,
    engine: &EngineBoot,
    cfg: &EngineConfig,
    rate: ExchangeRate,
) -> anyhow::Result<Option<CreditWatch>> {
    let Some(a) = state
        .config
        .ai
        .iter()
        .find(|a| a.api_base.host_str() == Some(AVALAI_HOST))
    else {
        tracing::info!("no AvalAI [[ai]] provider; balance runway check off");
        return Ok(None);
    };
    let p = Arc::new(OpenAiCompat::new(
        a.id.clone(),
        a.api_base.clone(),
        a.token.clone(),
        a.model.clone(),
        Duration::from_secs(a.timeout_secs),
    )?);
    Ok(Some(CreditWatch::new(
        state.pool.clone(),
        state.clock.clone(),
        Arc::new(AvalaiCreditSource(p)),
        engine.sink.clone(),
        cfg.budgets.runway_alert_days,
        rate,
    )))
}

/// Pins the loaded config and builds the runner and the scheduler. The
/// gateway uses fresh providers built from `[[ai]]` (core does not hand
/// back the ones in `caps`), each behind `Guarded`.
async fn engine_tick(
    state: &AppState,
    engine: &EngineBoot,
    cfg: EngineConfig,
    hash: ConfigHash,
    rate: ExchangeRate,
) -> anyhow::Result<EngineTick> {
    let (pool, clock) = (&state.pool, &state.clock);
    let configs = ConfigStore::new(pool.clone(), clock.clone());
    configs.pin(&hash, &cfg).await?;
    let jitter: Jitter = Arc::new(engine_backoff);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    for a in &state.config.ai {
        let p = Arc::new(
            OpenAiCompat::new(
                a.id.clone(),
                a.api_base.clone(),
                a.token.clone(),
                a.model.clone(),
                Duration::from_secs(a.timeout_secs),
            )?
            .local(a.local),
        );
        providers.entry(a.id.clone()).or_insert_with(|| {
            Arc::new(Guarded::new(
                p,
                clock.clone(),
                engine.sink.clone(),
                jitter.clone(),
                GuardLimits::from(&cfg.budgets),
            ))
        });
    }
    let gateway = Gateway::new(cfg.routing.clone(), &cfg.nodes.this_node, providers);
    let cost = ProviderCost::new(&cfg.budgets, rate)?;
    let runs =
        RunStore::new(pool.clone(), clock.clone()).with_lease_secs(cfg.budgets.run_lease_secs);
    let runner = Runner::new(EngineDeps {
        runs: runs.clone(),
        journal: Journal::new(pool.clone(), clock.clone()),
        approvals: engine.approvals.clone(),
        budgets: engine.budgets.clone(),
        control: engine.control.clone(),
        gateway: Arc::new(gateway),
        commands: state.commands.clone(),
        configs,
        // A run a workflow started acts for the person who turned the
        // workflow on. Any other run has no owner: the system actor holds
        // no permissions, so the model is offered no tools, and the runner
        // denies any call to a tool it was not offered before it can reach
        // the approval queue (fail closed).
        owner: Actor::job(&[]),
        clock: clock.clone(),
        ids: state.ids.clone(),
        sink: engine.sink.clone(),
        pool: pool.clone(),
        cost: Arc::new(cost),
        gate: state.agent.gate.clone(),
    });
    let scheduler = Scheduler::new(runs, Arc::new(engine.approvals.clone()), clock.clone());
    Ok(EngineTick { runner, scheduler })
}

/// Every minute, one pass: wake and resume runs, then work due runs (so a
/// run approved or woken this tick is worked in the same tick). The passes
/// run one after another, so `work_once` never overlaps itself. Errors are
/// logged and retried at the next tick; a panic restarts it (H0-5). Not
/// started without a valid engine config.
///
/// The balance runway watch (once a day) is its own task, started before
/// the registry check: a config the registry refuses stops the tick but
/// cannot silence the balance alert (#237).
pub(crate) async fn spawn_engine(state: &AppState, engine: EngineBoot) {
    let Some((cfg, hash)) = engine.loaded.as_deref().cloned() else {
        return;
    };
    let rate = ExchangeRate::default();
    match credit_watch(state, &engine, &cfg, rate.clone()) {
        Ok(Some(watch)) => spawn_balance_watch(state, Arc::new(watch)),
        Ok(None) => {}
        Err(e) => tracing::error!(error = %e, "balance runway check not started"),
    }
    // The kernel's autonomy is a floor under the config's tiers. The error
    // names a role and a tool only, never a value.
    if let Err(e) = check_against_registry(&cfg, &tool_autonomy(&state.commands)) {
        tracing::error!(error = %e, "engine config disagrees with the command registry; agent engine off");
        return;
    }
    let tick = match engine_tick(state, &engine, cfg, hash, rate).await {
        Ok(tick) => Arc::new(tick),
        Err(e) => {
            tracing::error!(error = %e, "agent engine not started");
            return;
        }
    };
    let maintenance = state.maintenance.clone();
    supervise_on(&state.tasks, "engine-tick", move || {
        let (tick, maintenance) = (tick.clone(), maintenance.clone());
        async move {
            let mut every = tokio::time::interval(ENGINE_TICK_EVERY);
            every.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                every.tick().await;
                maintenance.open().await;
                if let Err(e) = tick.scheduler.tick().await {
                    tracing::warn!(error = %e, "engine scheduler failed; will retry");
                }
                if let Err(e) = tick.runner.work_once(ENGINE_WORKER).await {
                    tracing::warn!(error = %e, "engine runner failed; will retry");
                }
            }
        }
    });
}

/// Every minute, asks the watch whether a balance check is due; it checks
/// once a day (an hour after a failure). A panic restarts it (H0-5).
fn spawn_balance_watch(state: &AppState, watch: Arc<CreditWatch>) {
    let maintenance = state.maintenance.clone();
    supervise_on(&state.tasks, "balance-watch", move || {
        let (watch, maintenance) = (watch.clone(), maintenance.clone());
        async move {
            let mut every = tokio::time::interval(ENGINE_TICK_EVERY);
            every.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                every.tick().await;
                maintenance.open().await;
                if let Err(e) = watch.check_due().await {
                    tracing::warn!(error = %e, "balance runway check failed");
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_backoff_doubles_with_up_to_full_jitter() {
        for (attempt, base_ms) in [(1, 250), (2, 500), (3, 1000)] {
            let base = Duration::from_millis(base_ms);
            let d = engine_backoff(attempt);
            assert!(d >= base && d <= base * 2, "{attempt}: {d:?}");
        }
        // Huge attempt numbers saturate instead of panicking.
        engine_backoff(u32::MAX);
    }
}
