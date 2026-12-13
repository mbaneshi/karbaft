use crate::supervise::{TaskBoard, supervise_on};
use crate::{
    admin, api,
    forms::RateLimiter,
    health,
    live::{Live, spawn_reloader},
    public,
    render::Renderer,
};
use axum::Router;
use karb_core::{
    agent::{AgentDeps, Brain},
    auth::{Actor, PasswordGate},
    capability::{AiProvider, CapabilityError},
    changeset::Changesets,
    clock::{Clock, SystemClock},
    command::Commands,
    config::Config,
    db,
    entity::EntityStore,
    events::Bus,
    ids::{IdGen, UuidV7},
    module::{Capabilities, Module, ModuleRegistry},
    notify::{self, LinkCode, NotifySettings},
    outbox,
    payment::{Payments, TopupRequest},
    policy::{Policy, RolePolicy},
    settings::{Registry, SettingsStore, commands::UpdateSettings, site::SiteSettings},
    site::{ChromeSettings, SiteModule, theme::ThemeSettings},
    wallet,
};
use karb_engine::{
    AlertSink, ApprovalStore, BudgetGuard, ConfigHash, ConfigStore, Control, Credit, CreditSource,
    CreditWatch, EngineConfig, EngineDeps, ExchangeRate, Gateway, GuardLimits, Guarded, Journal,
    LogAlertSink, ProviderCost, RunStore, Runner, Scheduler, gateway::Jitter,
    register_engine_commands,
};
use karb_provider_bale::Bale;
use karb_provider_kavenegar::Kavenegar;
use karb_provider_openai_compat::OpenAiCompat;
use karb_provider_zibal::Zibal;
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use tokio::time::MissedTickBehavior;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub registry: Arc<Registry>,
    pub bus: Bus,
    pub config: Arc<Config>,
    pub live: Arc<Live>,
    pub renderer: Arc<Renderer>,
    pub commands: Arc<Commands>,
    pub policy: Arc<dyn Policy>,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
    pub passwords: PasswordGate,
    pub modules: Arc<ModuleRegistry>,
    pub entities: EntityStore,
    /// Queued agent writes awaiting a person's approval.
    pub changesets: Changesets,
    /// The chat agent's dependencies (its ai sender may have no provider).
    pub agent: AgentDeps,
    /// Per-IP limit for public form submissions.
    pub intake_limiter: Arc<RateLimiter>,
    /// Failed sign-ins per client address and per username (#53).
    pub login_by_ip: Arc<RateLimiter>,
    pub login_by_user: Arc<RateLimiter>,
    /// Chat link redeem misses per `external_ref` and per site.
    pub bot_limits: Arc<crate::api::bot::BotLimits>,
    /// The last audit-chain verification, for `/readyz` (H0-12).
    pub audit: Arc<std::sync::RwLock<crate::health::AuditStatus>>,
    /// Privacy-preserving page-view counts, buffered in memory (C6).
    pub analytics: Arc<crate::analytics::Analytics>,
    /// Bazdid: daily salt, open visit paths, live map, aggregate buffer.
    pub bazdid: Arc<crate::bazdid::Bazdid>,
    /// Payments through the gateway: wallet top-up (C4), plan purchases (#92).
    pub payments: Payments,
    /// Plans on the public site: who the end user is, checkout limits (#92).
    pub plans: Arc<crate::plans::PlansState>,
    /// The background write probe's last success, for `/readyz` (#58).
    pub readiness: Arc<crate::health::Readiness>,
    /// Recent panics of supervised tasks, for `/readyz` (#58).
    pub tasks: Arc<TaskBoard>,
    /// File storage: blob store, quotas, share links, media (#90).
    pub files: Arc<crate::storage::Files>,
    /// End-user SMS sign-in: config, sender and throttles (#91).
    pub end_users: Arc<crate::end_users::EndUsers>,
}

pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = capabilities(&config)?;
    build_app_with(config, modules, caps).await
}

/// Providers from the site config: Bale when `[bale]` is present, each
/// `[[sms]]` and then each `[[ai]]` in file order (failover order), then
/// Zibal when `[zibal]` is.
pub fn capabilities(config: &Config) -> anyhow::Result<Capabilities> {
    let mut caps = Capabilities::default();
    if let Some(b) = &config.bale {
        caps = caps.with_messenger(Arc::new(Bale::new(b.token.clone(), b.api_base.clone())?));
    }
    for s in &config.sms {
        // The key lives in a file, never in the config; errors name the path only.
        let key = std::fs::read_to_string(&s.key_file).map_err(|e| {
            anyhow::anyhow!(
                "reading [[sms]] key_file {}: {}",
                s.key_file.display(),
                e.kind()
            )
        })?;
        caps = caps.with_sms(Arc::new(Kavenegar::new(
            key,
            s.api_base
                .clone()
                .unwrap_or_else(Kavenegar::default_api_base),
            s.sender.clone(),
            Some(Duration::from_secs(s.timeout_secs)),
        )?));
    }
    for a in &config.ai {
        caps = caps.with_ai(Arc::new(OpenAiCompat::new(
            a.id.clone(),
            a.api_base.clone(),
            a.token.clone(),
            a.model.clone(),
            Duration::from_secs(a.timeout_secs),
        )?));
    }
    if let Some(z) = &config.zibal {
        caps = caps.with_payments(Arc::new(Zibal::new(
            z.merchant.clone(),
            z.api_base
                .clone()
                .unwrap_or_else(karb_provider_zibal::default_api_base),
            Duration::from_secs(z.timeout_secs),
        )?));
    }
    Ok(caps)
}

/// A startup warning when the config looks like it sits behind a local
/// reverse proxy (loopback bind) without `trust_proxy`: every visitor would
/// then share the proxy's address, and so one public-form rate limit.
pub fn proxy_warning(config: &Config) -> Option<&'static str> {
    (config.bind.ip().is_loopback() && !config.trust_proxy).then_some(
        "bind is a loopback address but trust_proxy is false: behind a reverse proxy every \
         visitor shares one form rate limit; set trust_proxy = true",
    )
}

const OUTBOX_EVERY: Duration = Duration::from_secs(5);
const OUTBOX_BATCH: u32 = 20;

/// Delivers due outbox rows every 5 s. Not started when no messenger is
/// configured (rows wait); errors are logged, panics restart it (H0-5).
fn spawn_outbox_worker(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    caps: Capabilities,
    clock: Arc<dyn Clock>,
) {
    if !caps.has("messenger") {
        return;
    }
    supervise_on(tasks, "outbox", move || {
        let (pool, caps, clock) = (pool.clone(), caps.clone(), clock.clone());
        async move {
            let mut tick = tokio::time::interval(OUTBOX_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                if let Err(e) = outbox::run_due(&pool, &caps, clock.as_ref(), OUTBOX_BATCH).await {
                    tracing::warn!(error = %e, "outbox run failed; will retry");
                }
            }
        }
    });
}

const LINK_POLL_EVERY: Duration = Duration::from_secs(3);

/// While a link code is live, polls the bot every 3 s for the code; idle
/// sites make no Bale calls. The offset lives in memory, outside the task,
/// so a restart after a panic (H0-5) does not replay old updates.
fn spawn_link_poller(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    settings: Arc<SettingsStore>,
    caps: Capabilities,
    clock: Arc<dyn Clock>,
) {
    if !caps.has("messenger") {
        return;
    }
    let offset = Arc::new(AtomicI64::new(0));
    supervise_on(tasks, "bale-link-poller", move || {
        let (pool, settings, caps, clock, offset) = (
            pool.clone(),
            settings.clone(),
            caps.clone(),
            clock.clone(),
            offset.clone(),
        );
        async move {
            let mut tick = tokio::time::interval(LINK_POLL_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                match notify::has_live_code(&pool, clock.as_ref()).await {
                    Ok(false) => continue,
                    Ok(true) => {}
                    Err(e) => {
                        tracing::warn!(error = %e, "link code check failed");
                        continue;
                    }
                }
                let mut at = offset.load(Ordering::SeqCst);
                let polled = notify::poll_links(&settings, &caps, clock.clone(), &mut at).await;
                offset.store(at, Ordering::SeqCst);
                if let Err(e) = polled {
                    tracing::warn!(error = %e, "bale link poll failed; will retry");
                }
            }
        }
    });
}

const RETENTION_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Runs the retention sweep at start-up and then daily (H0-4). Errors are
/// logged and retried at the next tick; a panic restarts it (H0-5).
fn spawn_retention_sweep(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    modules: Arc<ModuleRegistry>,
    clock: Arc<dyn Clock>,
) {
    supervise_on(tasks, "retention-sweep", move || {
        let (pool, modules, clock) = (pool.clone(), modules.clone(), clock.clone());
        async move {
            let mut tick = tokio::time::interval(RETENTION_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                let defs = modules.retained_entities();
                match karb_core::retention::sweep(&pool, &defs, clock.clone()).await {
                    Ok(r) => tracing::info!(
                        purged = r.purged,
                        agent_messages = r.agent_messages,
                        changesets = r.changesets,
                        outbox_bodies = r.outbox_bodies,
                        visit_sessions = r.visit_sessions,
                        end_user_accounts = r.end_users.accounts,
                        end_user_sessions = r.end_users.sessions,
                        end_user_codes = r.end_users.codes,
                        chat_link_codes = r.chat_links.codes,
                        chat_links = r.chat_links.links,
                        "retention sweep"
                    ),
                    Err(e) => tracing::warn!(error = %e, "retention sweep failed; will retry"),
                }
            }
        }
    });
}

const ANALYTICS_EVERY: Duration = Duration::from_secs(60);

/// Flushes the page-view buffer to the database every 60 s; a failed flush
/// keeps its counts for the next tick, a panic restarts the task (H0-5).
fn spawn_analytics_flush(state: AppState) {
    let tasks = state.tasks.clone();
    supervise_on(&tasks, "analytics-flush", move || {
        let state = state.clone();
        async move {
            let mut tick = tokio::time::interval(ANALYTICS_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                if let Err(e) = state.analytics.flush(&state.pool).await {
                    tracing::warn!(error = %e, "analytics flush failed; will retry");
                }
            }
        }
    });
}

const HOLD_EXPIRY_EVERY: Duration = Duration::from_secs(60);

/// Releases wallet holds older than 15 minutes, every minute (C1). Errors
/// are logged and retried at the next tick; a panic restarts it (H0-5).
fn spawn_hold_expiry(tasks: &Arc<TaskBoard>, pool: SqlitePool, clock: Arc<dyn Clock>) {
    supervise_on(tasks, "wallet-hold-expiry", move || {
        let (pool, clock) = (pool.clone(), clock.clone());
        async move {
            let mut tick = tokio::time::interval(HOLD_EXPIRY_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                match wallet::release_expired(&pool, clock.clone()).await {
                    Ok(0) => {}
                    Ok(n) => tracing::info!(released = n, "expired wallet holds released"),
                    Err(e) => tracing::warn!(error = %e, "wallet hold expiry failed; will retry"),
                }
            }
        }
    });
}

/// The engine's config lives in `<data_dir>/engine/` (per site).
const ENGINE_DIR: &str = "engine";
const ENGINE_TICK_EVERY: Duration = Duration::from_secs(60);
/// The engine's one worker in this process.
const ENGINE_WORKER: &str = "server";
/// The `[[ai]]` host whose balance the runway check reads.
const AVALAI_HOST: &str = "api.avalai.ir";

/// The engine's stores, built once at boot: the `engine.*` commands and the
/// runner share them (and so share one spend lock).
struct EngineBoot {
    approvals: ApprovalStore,
    control: Control,
    budgets: BudgetGuard,
    sink: Arc<dyn AlertSink>,
    /// The site's engine config, when present and valid: only then does
    /// the engine tick run.
    loaded: Option<(EngineConfig, ConfigHash)>,
}

/// Creates the engine's tables and stores. A missing or broken engine
/// config is logged and leaves the engine off; it never stops the server.
async fn engine_boot(
    data_dir: &Path,
    pool: &SqlitePool,
    clock: &Arc<dyn Clock>,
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
    };
    let budgets = loaded
        .as_ref()
        .map(|(cfg, _)| cfg.budgets.clone())
        .unwrap_or_default();
    let sink: Arc<dyn AlertSink> = Arc::new(LogAlertSink);
    Ok(EngineBoot {
        approvals: ApprovalStore::new(pool.clone(), clock.clone(), budgets.max_pending_approvals),
        control: Control::new(pool.clone(), clock.clone()),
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
    /// `None` when no `[[ai]]` entry is AvalAI.
    credit: Option<CreditWatch>,
}

/// Pins the loaded config and builds the runner, the scheduler and the
/// balance watcher. The gateway uses fresh providers built from `[[ai]]`
/// (core does not hand back the ones in `caps`), each behind `Guarded`.
async fn engine_tick(
    state: &AppState,
    engine: &EngineBoot,
    cfg: EngineConfig,
    hash: ConfigHash,
) -> anyhow::Result<EngineTick> {
    let (pool, clock) = (&state.pool, &state.clock);
    let configs = ConfigStore::new(pool.clone(), clock.clone());
    configs.pin(&hash, &cfg).await?;
    let jitter: Jitter = Arc::new(engine_backoff);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    let mut avalai = None;
    for a in &state.config.ai {
        let p = Arc::new(OpenAiCompat::new(
            a.id.clone(),
            a.api_base.clone(),
            a.token.clone(),
            a.model.clone(),
            Duration::from_secs(a.timeout_secs),
        )?);
        if avalai.is_none() && a.api_base.host_str() == Some(AVALAI_HOST) {
            avalai = Some(p.clone());
        }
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
    let rate = ExchangeRate::default();
    let cost = ProviderCost::new(&cfg.budgets, rate.clone())?;
    let credit = match avalai {
        Some(p) => Some(CreditWatch::new(
            pool.clone(),
            clock.clone(),
            Arc::new(AvalaiCreditSource(p)),
            engine.sink.clone(),
            cfg.budgets.runway_alert_days,
            rate,
        )),
        None => {
            tracing::info!("no AvalAI [[ai]] provider; balance runway check off");
            None
        }
    };
    let runs = RunStore::new(pool.clone(), clock.clone());
    let runner = Runner::new(EngineDeps {
        runs: runs.clone(),
        journal: Journal::new(pool.clone(), clock.clone()),
        approvals: engine.approvals.clone(),
        budgets: engine.budgets.clone(),
        control: engine.control.clone(),
        gateway: Arc::new(gateway),
        commands: state.commands.clone(),
        configs,
        // Phase A has no owner identity: the system actor holds no
        // permissions, so every agent tool call is refused (fail closed).
        // A later phase supplies the real owner.
        owner: Actor::system(),
        clock: clock.clone(),
        ids: state.ids.clone(),
        sink: engine.sink.clone(),
        pool: pool.clone(),
        cost: Arc::new(cost),
    });
    let scheduler = Scheduler::new(runs, Arc::new(engine.approvals.clone()), clock.clone());
    Ok(EngineTick {
        runner,
        scheduler,
        credit,
    })
}

/// Every minute, one pass: work due runs, then wake and resume runs, then
/// (once a day) check the balance runway. The passes run one after another,
/// so `work_once` never overlaps itself. Errors are logged and retried at
/// the next tick; a panic restarts it (H0-5). Not started without a valid
/// engine config.
async fn spawn_engine(state: &AppState, engine: EngineBoot) {
    let Some((cfg, hash)) = engine.loaded.clone() else {
        return;
    };
    let tick = match engine_tick(state, &engine, cfg, hash).await {
        Ok(tick) => Arc::new(tick),
        Err(e) => {
            tracing::error!(error = %e, "agent engine not started");
            return;
        }
    };
    supervise_on(&state.tasks, "engine-tick", move || {
        let tick = tick.clone();
        async move {
            let mut every = tokio::time::interval(ENGINE_TICK_EVERY);
            every.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                every.tick().await;
                if let Err(e) = tick.runner.work_once(ENGINE_WORKER).await {
                    tracing::warn!(error = %e, "engine runner failed; will retry");
                }
                if let Err(e) = tick.scheduler.tick().await {
                    tracing::warn!(error = %e, "engine scheduler failed; will retry");
                }
                if let Some(credit) = &tick.credit
                    && let Err(e) = credit.check_due().await
                {
                    tracing::warn!(error = %e, "balance runway check failed");
                }
            }
        }
    });
}

/// The test seam: the module list and capabilities are injected.
pub async fn build_app_with(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<(Router, AppState)> {
    // The control room's signing key is read once, before anything starts:
    // a missing or bad key refuses to start.
    let fleet_transport: Option<Arc<dyn crate::fleet::Transport>> = match &config.control_room {
        Some(cr) => {
            let key = crate::fleet::load_signing_key(&cr.signing_key_file)?;
            Some(Arc::new(crate::fleet::HttpTransport::new(key)?))
        }
        None => None,
    };
    let (state, engine) = build_parts(config, modules, caps.clone()).await?;
    if let (Some(cr), Some(transport)) = (&state.config.control_room, fleet_transport) {
        crate::fleet::spawn_poller(
            &state.tasks,
            cr,
            transport,
            Arc::new(karb_module_fleet::SqliteFleetStore::new(state.pool.clone())),
            state.clock.clone(),
        );
    }
    crate::pay::spawn_reconciler(state.clone());
    spawn_reloader(
        &state.tasks,
        state.live.clone(),
        state.settings.clone(),
        &state.bus,
    );
    crate::health::spawn_audit_verifier(state.clone());
    spawn_analytics_flush(state.clone());
    crate::bazdid::spawn(state.clone());
    crate::health::spawn_write_probe(state.clone());
    spawn_outbox_worker(
        &state.tasks,
        state.pool.clone(),
        caps.clone(),
        state.clock.clone(),
    );
    spawn_retention_sweep(
        &state.tasks,
        state.pool.clone(),
        state.modules.clone(),
        state.clock.clone(),
    );
    spawn_hold_expiry(&state.tasks, state.pool.clone(), state.clock.clone());
    spawn_engine(&state, engine).await;
    crate::storage::spawn_sweep(&state);
    spawn_link_poller(
        &state.tasks,
        state.pool.clone(),
        state.settings.clone(),
        caps,
        state.clock.clone(),
    );
    let app = Router::new()
        .merge(api::api_router())
        .merge(admin::admin_router())
        .merge(health::health_router())
        .merge(crate::pay::callback_routes())
        .merge(api::bazdid::public_routes())
        .merge(crate::storage::public_routes())
        .merge(crate::plans::public_routes())
        .merge(crate::end_users::routes())
        .merge(public::public_router())
        .with_state(state.clone());
    Ok((app, state))
}

/// The site's state with no background tasks and no router: what one-shot
/// CLI commands (e.g. `pack apply`) run commands against.
pub async fn build_state(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<AppState> {
    Ok(build_parts(config, modules, caps).await?.0)
}

/// [`build_state`] plus the engine's stores, for the background tick.
async fn build_parts(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<(AppState, EngineBoot)> {
    let pool = db::open(&config.data_dir).await?;
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<ThemeSettings>();
    registry.register::<ChromeSettings>();
    registry.register::<Brain>();
    registry.register::<NotifySettings>();
    let bus = Bus::new();
    let policy: Arc<dyn Policy> = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let ids: Arc<dyn IdGen> = Arc::new(UuidV7);
    let modules = ModuleRegistry::build(
        modules,
        pool.clone(),
        &mut registry,
        &mut commands,
        &caps,
        clock.clone(),
        ids.clone(),
        bus.clone(),
    )
    .await?;
    let registry = Arc::new(registry);
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        registry.clone(),
        bus.clone(),
    ));
    commands.register(UpdateSettings::new((*settings).clone()));
    commands.register(LinkCode::new(pool.clone()));
    commands.register(karb_core::outbox::Retry::new(pool.clone()));
    // Verified payments credit the wallet primitive (C1).
    let payments = Payments::new(
        pool.clone(),
        caps.payments(),
        config.base_url.join("pay/callback")?,
    );
    payments.set_wallet(Arc::new(crate::pay::CoreWallet));
    commands.register(TopupRequest::new(payments.clone()));
    commands.register(karb_core::plans::SavePlan::new(pool.clone()));
    commands.register(karb_core::plans::RefundPurchase::new(pool.clone()));
    let changesets =
        Changesets::new(pool.clone(), modules.entity("page")).with_settings((*settings).clone());
    changesets.register_commands(&mut commands);
    let engine = engine_boot(&config.data_dir, &pool, &clock).await?;
    register_engine_commands(
        &mut commands,
        engine.approvals.clone(),
        engine.control.clone(),
        engine.budgets.clone(),
    );
    let commands = Arc::new(commands);
    // `changeset.approve` runs ops through the registry it lives in.
    changesets.bind(&commands);
    let entities = EntityStore::new(pool.clone(), bus.clone());
    let live = Live::load(&settings).await?;
    let renderer = Arc::new(Renderer::new(Some(config.data_dir.join("themes/active"))));
    let agent = AgentDeps::new(
        pool.clone(),
        caps.ai(),
        commands.clone(),
        changesets.clone(),
        settings.clone(),
        entities.clone(),
        modules.entity("page"),
    )
    .with_config_prices(config.wallet.as_ref().and_then(|w| w.prices.clone()));
    let files = Arc::new(crate::storage::build(&config, pool.clone())?);
    let end_users = Arc::new(crate::end_users::EndUsers::new(
        config.end_users.clone(),
        caps.sms(),
    ));
    // Plans know the buyer through end-user sign-in when it is configured.
    let plans = Arc::new(crate::plans::PlansState::default());
    if end_users.enabled() {
        plans.set_subjects(Arc::new(crate::end_users::MemberSubjects {
            pool: pool.clone(),
            clock: clock.clone(),
        }));
    }
    let state = AppState {
        files,
        pool,
        settings,
        registry,
        bus,
        bazdid: Arc::new(crate::bazdid::Bazdid::new(
            config.base_url.host_str().unwrap_or_default(),
            config.tz(),
        )),
        config: Arc::new(config),
        live,
        renderer,
        commands,
        policy,
        clock,
        ids,
        passwords: PasswordGate::standard(),
        modules: Arc::new(modules),
        entities,
        changesets,
        agent,
        intake_limiter: Arc::new(RateLimiter::intake()),
        login_by_ip: Arc::new(RateLimiter::login_by_ip()),
        login_by_user: Arc::new(RateLimiter::login_by_user()),
        bot_limits: Arc::default(),
        audit: Arc::default(),
        analytics: Arc::default(),
        payments,
        plans,
        readiness: Arc::default(),
        tasks: Arc::default(),
        end_users,
    };
    Ok((state, engine))
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::config::BaleConfig;

    fn config(bale: Option<BaleConfig>) -> Config {
        Config {
            bale,
            ..Config::minimal("/tmp/unused")
        }
    }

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

    #[test]
    fn warns_on_loopback_without_trust_proxy() {
        let mut c = config(None);
        assert!(proxy_warning(&c).is_some());
        c.trust_proxy = true;
        assert!(proxy_warning(&c).is_none());
        c.trust_proxy = false;
        c.bind = "0.0.0.0:8081".parse().unwrap();
        assert!(proxy_warning(&c).is_none());
        c.bind = "[::1]:8081".parse().unwrap();
        assert!(proxy_warning(&c).is_some());
    }

    #[test]
    fn sms_config_gives_the_sms_capability() {
        use karb_core::config::SmsConfig;
        let dir = tempfile::tempdir().unwrap();
        let key_file = dir.path().join("kv.key");
        std::fs::write(&key_file, "SECRETKEY\n").unwrap();
        let mut c = config(None);
        assert!(!capabilities(&c).unwrap().has("sms"));
        c.sms = vec![SmsConfig {
            provider: "kavenegar".into(),
            key_file: key_file.clone(),
            api_base: None,
            sender: None,
            timeout_secs: 10,
        }];
        let caps = capabilities(&c).unwrap();
        assert!(caps.has("sms"));
        assert!(!format!("{caps:?}").contains("SECRET"));
        c.sms[0].key_file = dir.path().join("missing");
        let e = capabilities(&c).unwrap_err();
        assert!(format!("{e:#}").contains("key_file"));
    }

    #[test]
    fn bale_config_gives_the_messenger_capability() {
        assert!(!capabilities(&config(None)).unwrap().has("messenger"));
        let caps = capabilities(&config(Some(BaleConfig {
            token: "1:SECRET".into(),
            api_base: "https://tapi.bale.ai/".parse().unwrap(),
        })))
        .unwrap();
        assert!(caps.has("messenger"));
        assert!(!format!("{caps:?}").contains("SECRET"));
    }

    #[test]
    fn zibal_config_gives_the_payments_capability() {
        assert!(!capabilities(&config(None)).unwrap().has("payments"));
        let mut c = config(None);
        c.zibal = Some(karb_core::config::ZibalConfig {
            merchant: "m-SECRET".into(),
            api_base: None,
            timeout_secs: 5,
        });
        let caps = capabilities(&c).unwrap();
        assert!(caps.has("payments"));
        assert_eq!(caps.payments().unwrap().id(), "zibal");
        assert!(!format!("{caps:?}").contains("SECRET"));
    }
}
