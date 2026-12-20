use crate::supervise::{TaskBoard, supervise_on};
use crate::{
    admin, api,
    forms::RateLimiter,
    health,
    live::{Live, spawn_reloader},
    public,
    render::Renderer,
};
use anyhow::Context;
use axum::Router;
use karb_core::{
    agent::{AgentDeps, Brain},
    auth::{Actor, PasswordGate},
    changeset::Changesets,
    clock::{Clock, SystemClock},
    command::{CommandError, Commands},
    config::Config,
    ctx::Ctx,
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
use karb_engine::register_engine_commands;
use karb_provider_bale::Bale;
use karb_provider_kavenegar::Kavenegar;
use karb_provider_mellipayamak::MelliPayamak;
use karb_provider_openai_compat::OpenAiCompat;
use karb_provider_smsgate::{Limits, SmsGate};
use karb_provider_zarinpal::Zarinpal;
use karb_provider_zibal::Zibal;
use sqlx::SqlitePool;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use tokio::time::MissedTickBehavior;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    /// `query_only` connections for module page views (ADR 0026).
    pub read_pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub registry: Arc<Registry>,
    pub bus: Bus,
    pub config: Arc<Config>,
    pub live: Arc<Live>,
    pub renderer: Arc<Renderer>,
    pub commands: Arc<Commands>,
    /// Durable background work declared by modules (#628).
    pub jobs: Arc<karb_core::jobs::Jobs>,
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
    /// Per-IP limit for booking holds and code confirms (separate budget).
    pub booking_limiter: Arc<RateLimiter>,
    /// Booking codes by SMS: the site-wide hourly cap and wrong codes per
    /// address (the per-phone limit is `end_users.codes_by_phone`).
    pub booking_limits: Arc<crate::booking::BookingLimits>,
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
    /// Dashboard sign-in by phone code: senders and throttles (#192).
    pub phone_codes: Arc<crate::phone_codes::PhoneCodes>,
}

pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (caps, gates) = capabilities_and_gates(&config)?;
    let (app, state) = build_app_with(config, modules, caps).await?;
    fleet_only_on_control_room(&state).await?;
    crate::sms_alarm::spawn(&state, gates);
    Ok((app, state))
}

/// The control room's `fleet` module is on only where `[control_room]` is
/// configured (#366): on any other site it is switched off at boot, as the
/// system actor (so the event log shows it). A business's owner never needs
/// it, and its screens would only show internals. The control room keeps
/// whatever its owner set.
async fn fleet_only_on_control_room(state: &AppState) -> anyhow::Result<()> {
    let fleet = crate::pack::FLEET_MODULE;
    if state.config.control_room.is_some() || !state.modules.is_enabled(fleet) {
        return Ok(());
    }
    let mut actor = Actor::system();
    actor.perms = vec!["modules:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let input = serde_json::json!({"module": fleet, "enabled": false});
    state
        .commands
        .run(&ctx, "modules.set_enabled", input)
        .await
        .map_err(|e| anyhow::anyhow!("switching the {fleet} module off: {e}"))?;
    tracing::info!("{fleet} module switched off: this site has no [control_room]");
    Ok(())
}

/// Providers from the site config: Bale when `[bale]` is present, each
/// `[[sms]]` and then each `[[ai]]` in file order (failover order), then
/// Zibal when `[zibal]` is.
pub fn capabilities(config: &Config) -> anyhow::Result<Capabilities> {
    Ok(capabilities_and_gates(config)?.0)
}

/// [`capabilities`], plus a handle on each smsgate provider for the
/// silent-gateway alarm (`sms_alarm`).
pub fn capabilities_and_gates(
    config: &Config,
) -> anyhow::Result<(Capabilities, Vec<Arc<SmsGate>>)> {
    let mut caps = Capabilities::default();
    let mut gates = Vec::new();
    if let Some(b) = &config.bale {
        caps = caps.with_messenger(Arc::new(Bale::new(b.token.clone(), b.api_base.clone())?));
    }
    for s in &config.sms {
        // The secret lives in a file, never in the config; errors name the path only.
        let key = std::fs::read_to_string(&s.key_file).map_err(|e| {
            anyhow::anyhow!(
                "reading [[sms]] key_file {}: {}",
                s.key_file.display(),
                e.kind()
            )
        })?;
        let timeout = Duration::from_secs(s.timeout_secs);
        if s.provider == "smsgate" {
            let d = Limits::default();
            let gate = Arc::new(SmsGate::new(
                s.api_base
                    .clone()
                    .context("[[sms]] smsgate needs api_base")?,
                s.user.clone().context("[[sms]] smsgate needs user")?,
                key,
                Limits {
                    timeout,
                    daily_cap: s.daily_cap.unwrap_or(d.daily_cap),
                    cooldown: s.cooldown_secs.map_or(d.cooldown, Duration::from_secs),
                },
            )?);
            gates.push(gate.clone());
            caps = caps.with_sms(gate);
            continue;
        }
        if s.provider == "mellipayamak" {
            caps = caps.with_sms(Arc::new(MelliPayamak::new(
                s.user.clone().context("[[sms]] mellipayamak needs user")?,
                key,
                s.sender
                    .clone()
                    .context("[[sms]] mellipayamak needs sender (a private line)")?,
                s.api_base
                    .clone()
                    .unwrap_or_else(MelliPayamak::default_api_base),
                Some(timeout),
            )?));
            continue;
        }
        let mut kv = Kavenegar::new(
            key,
            s.api_base
                .clone()
                .unwrap_or_else(Kavenegar::default_api_base),
            s.sender.clone(),
            Some(timeout),
        )?;
        if let Some(t) = &s.template {
            kv = kv.with_template(t.clone());
        }
        caps = caps.with_sms(Arc::new(kv));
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
    anyhow::ensure!(
        config.zibal.is_none() || config.zarinpal.is_none(),
        "[zibal] and [zarinpal] are both set: a site has one payment provider"
    );
    if let Some(z) = &config.zarinpal {
        caps = caps.with_payments(Arc::new(Zarinpal::new(
            z.merchant.clone(),
            z.api_base
                .clone()
                .unwrap_or_else(karb_provider_zarinpal::default_api_base),
            Duration::from_secs(z.timeout_secs),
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
    Ok((caps, gates))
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

/// Delivers due outbox rows every 5 s. Not started when the site can send
/// on no outbox channel, Bale or SMS (rows wait); errors are logged, panics
/// restart it (H0-5). An SMS-only site needs it too: owner alerts go out by
/// SMS since #209.
fn spawn_outbox_worker(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    caps: Capabilities,
    clock: Arc<dyn Clock>,
) {
    if !caps.has("messenger") && !caps.has("sms") {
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
                        user_codes = r.user_codes,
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

/// The wait after a failed `next_wait`.
const JOBS_FALLBACK_WAIT: Duration = Duration::from_secs(60);

/// The one dispatcher for module jobs (#628): run what is due, sleep until
/// the next job is due (a minute if that cannot be read), repeat. A failed
/// pass is logged and retried; a panic restarts the task.
fn spawn_jobs(state: &AppState) {
    let jobs = state.jobs.clone();
    supervise_on(&state.tasks, "jobs", move || {
        let jobs = jobs.clone();
        async move {
            loop {
                if let Err(e) = jobs.run_due().await {
                    tracing::warn!(error = %e, "jobs pass failed; will retry");
                }
                let wait = jobs.next_wait().await.unwrap_or(JOBS_FALLBACK_WAIT);
                tokio::time::sleep(wait).await;
            }
        }
    });
}

const APPOINTMENTS_DUE_EVERY: Duration = Duration::from_secs(5 * 60);

/// Runs `appointment.run_due` every 5 minutes as the system: lapsed holds
/// expire and day-before reminders are queued (the outbox sends them). A
/// build or site without the appointments module skips quietly; a failure
/// is retried next tick, a panic restarts the task.
fn spawn_appointments_due(state: &AppState) {
    let (commands, clock, ids) = (
        state.commands.clone(),
        state.clock.clone(),
        state.ids.clone(),
    );
    supervise_on(&state.tasks, "appointments-due", move || {
        let (commands, clock, ids) = (commands.clone(), clock.clone(), ids.clone());
        async move {
            let mut tick = tokio::time::interval(APPOINTMENTS_DUE_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                let ctx = Ctx {
                    lang: None,
                    actor: Actor {
                        perms: vec!["appointment:system".into()],
                        ..Actor::system()
                    },
                    clock: clock.clone(),
                    ids: ids.clone(),
                    cause: None,
                };
                match commands
                    .run(&ctx, "appointment.run_due", serde_json::json!({}))
                    .await
                {
                    Ok(out) => {
                        let n = |k: &str| out[k].as_u64().unwrap_or(0);
                        if n("expired") + n("reminded") > 0 {
                            tracing::info!(
                                expired = n("expired"),
                                reminded = n("reminded"),
                                "appointments due run"
                            );
                        }
                    }
                    Err(
                        CommandError::NotFound(_)
                        | CommandError::ModuleDisabled
                        | CommandError::ModuleUnknown,
                    ) => {}
                    Err(e) => tracing::warn!(error = %e, "appointments due run failed; will retry"),
                }
            }
        }
    });
}

const CRM_PULSE_EVERY: Duration = Duration::from_secs(10 * 60);

/// Runs `crm.pulse.run` every 10 minutes as the system: due follow-ups and
/// referral asks are drafted and stale opportunities flagged (the command itself checks that
/// the owner switched the pulse on). A build or site without the CRM module
/// skips quietly; a failure is retried next tick, a panic restarts the task.
/// The log line carries counts only, never names, numbers or bodies.
fn spawn_crm_pulse(state: &AppState) {
    let (commands, clock, ids) = (
        state.commands.clone(),
        state.clock.clone(),
        state.ids.clone(),
    );
    supervise_on(&state.tasks, "crm-pulse", move || {
        let (commands, clock, ids) = (commands.clone(), clock.clone(), ids.clone());
        async move {
            let mut tick = tokio::time::interval(CRM_PULSE_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                let ctx = Ctx {
                    lang: None,
                    actor: Actor {
                        perms: vec!["crm:system".into()],
                        ..Actor::system()
                    },
                    clock: clock.clone(),
                    ids: ids.clone(),
                    cause: None,
                };
                match commands
                    .run(&ctx, "crm.pulse.run", serde_json::json!({}))
                    .await
                {
                    Ok(out) => {
                        let n = |k: &str| out[k].as_u64().unwrap_or(0);
                        let total = n("drafted")
                            + n("referrals_drafted")
                            + n("stale_marked")
                            + n("stale_cleared");
                        if total > 0 {
                            tracing::info!(
                                drafted = n("drafted"),
                                referrals_drafted = n("referrals_drafted"),
                                stale_marked = n("stale_marked"),
                                stale_cleared = n("stale_cleared"),
                                "crm pulse run"
                            );
                        }
                    }
                    Err(
                        CommandError::NotFound(_)
                        | CommandError::ModuleDisabled
                        | CommandError::ModuleUnknown,
                    ) => {}
                    Err(e) => tracing::warn!(error = %e, "crm pulse run failed; will retry"),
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
            &state,
            cr,
            transport,
            Arc::new(karb_module_fleet::SqliteFleetStore::new(state.pool.clone())),
            caps.sms(),
        );
    }
    crate::pay::spawn_reconciler(state.clone());
    spawn_reloader(
        &state.tasks,
        state.live.clone(),
        state.settings.clone(),
        &state.bus,
        crate::live::POLL,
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
    spawn_appointments_due(&state);
    spawn_crm_pulse(&state);
    spawn_jobs(&state);
    crate::engine::spawn_engine(&state, engine).await;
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
        .merge(crate::module_pages::routes(&state))
        .merge(crate::app_mounts::routes(&state))
        .merge(public::public_router())
        .fallback(public::fallback)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::seo::inject_head,
        ))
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
) -> anyhow::Result<(AppState, crate::engine::EngineBoot)> {
    let pool = db::open(&config.data_dir).await?;
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<ThemeSettings>();
    registry.register::<karb_core::settings::languages::Languages>();
    registry.register::<ChromeSettings>();
    registry.register::<Brain>();
    registry.register::<NotifySettings>();
    if config.control_room.is_some() {
        registry.register::<crate::fleet::ControlRoomSettings>();
    }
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
    commands.register(karb_core::jobs::Pause::new(pool.clone()));
    commands.register(karb_core::jobs::List::new(pool.clone()));
    // Verified payments credit the wallet primitive (C1).
    let payments = Payments::new(
        pool.clone(),
        caps.payments(),
        config.base_url.join("pay/callback")?,
    );
    payments.set_wallet(Arc::new(crate::pay::CoreWallet));
    commands.register(TopupRequest::new(payments.clone()));
    commands.register(karb_core::translation::SetTranslation::new(pool.clone()));
    commands.register(karb_core::translation::DeleteTranslation::new(pool.clone()));
    commands.register(karb_core::plans::SavePlan::new(pool.clone()));
    commands.register(karb_core::plans::RefundPurchase::new(pool.clone()));
    let entities = EntityStore::new(pool.clone(), bus.clone());
    let changesets = Changesets::new(entities.clone(), modules.entity("page"))
        .with_settings((*settings).clone());
    changesets.register_commands(&mut commands);
    let engine = crate::engine::engine_boot(&config.data_dir, &pool, &clock, &ids).await?;
    register_engine_commands(
        &mut commands,
        engine.approvals.clone(),
        engine.control.clone(),
        engine.budgets.clone(),
    );
    let commands = Arc::new(commands);
    // A broken job declaration stops the boot with its message.
    let jobs = Arc::new(
        karb_core::jobs::Jobs::boot(
            pool.clone(),
            clock.clone(),
            ids.clone(),
            commands.clone(),
            modules.jobs(),
        )
        .await?,
    );
    // `changeset.approve` runs ops through the registry it lives in.
    changesets.bind(&commands);
    // An approved engine command runs through the registry too.
    engine.bind(&commands);
    let live = Live::load(&settings).await?;
    let renderer = Arc::new(Renderer::with_modules(
        Some(config.data_dir.join("themes/active")),
        &modules.templates(),
    ));
    let read_pool = crate::module_pages::read_pool(&config.data_dir).await?;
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
    let phone_codes = Arc::new(crate::phone_codes::PhoneCodes::new(
        caps.sms(),
        caps.messenger(),
        config.auth.sign_in_codes_per_day,
        config.control_room.is_some(),
    ));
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
    // Members keep files only where there is an app for them to do it from
    // (and, per request, while it may be served: `member_storage_open`).
    let mounts = modules.app_mounts();
    if end_users.enabled() && mounts.iter().any(|(id, _)| config.apps.contains_key(id)) {
        files.set_subjects(Arc::new(crate::end_users::MemberSubjects {
            pool: pool.clone(),
            clock: clock.clone(),
        }));
    }
    let booking_limits = Arc::new(crate::booking::BookingLimits::new(
        config.appointments.codes_per_hour,
    ));
    let state = AppState {
        files,
        pool,
        read_pool,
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
        jobs,
        policy,
        clock,
        ids,
        passwords: PasswordGate::standard(),
        modules: Arc::new(modules),
        entities,
        changesets,
        agent,
        intake_limiter: Arc::new(RateLimiter::intake()),
        booking_limiter: Arc::new(RateLimiter::booking()),
        booking_limits,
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
        phone_codes,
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
            user: None,
            daily_cap: None,
            cooldown_secs: None,
            template: Some("houshkar".into()),
            timeout_secs: 10,
        }];
        let caps = capabilities(&c).unwrap();
        assert!(caps.has("sms"));
        assert!(!format!("{caps:?}").contains("SECRET"));
        c.sms[0].key_file = dir.path().join("missing");
        let e = capabilities(&c).unwrap_err();
        assert!(format!("{e:#}").contains("key_file"));

        // smsgate first, kavenegar second: one gate handle for the alarm
        let gate_key = dir.path().join("sg.key");
        std::fs::write(&gate_key, "SECRETPASS\n").unwrap();
        c.sms[0].key_file = key_file;
        let mut gate = c.sms[0].clone();
        gate.provider = "smsgate".into();
        gate.key_file = gate_key;
        gate.api_base = Some("http://192.0.2.1:8080".parse().unwrap());
        gate.user = Some("u".into());
        c.sms.insert(0, gate);
        let (caps, gates) = capabilities_and_gates(&c).unwrap();
        assert_eq!(gates.len(), 1);
        assert!(!format!("{caps:?} {:?}", gates[0]).contains("SECRET"));
        assert!(format!("{caps:?}").contains("[\"smsgate\", \"kavenegar\"]"));
    }

    #[test]
    fn mellipayamak_joins_failover_in_config_order() {
        use karb_core::config::SmsConfig;
        let dir = tempfile::tempdir().unwrap();
        let kv = dir.path().join("kv.key");
        let mp = dir.path().join("mp.key");
        std::fs::write(&kv, "SECRETKEY\n").unwrap();
        std::fs::write(&mp, "SECRETPASS\n").unwrap();
        let kavenegar = SmsConfig {
            provider: "kavenegar".into(),
            key_file: kv,
            api_base: None,
            sender: None,
            user: None,
            daily_cap: None,
            cooldown_secs: None,
            template: None,
            timeout_secs: 10,
        };
        let mut melli = kavenegar.clone();
        melli.provider = "mellipayamak".into();
        melli.key_file = mp;
        melli.user = Some("u".into());
        melli.sender = Some("5000100".into());
        let mut c = config(None);
        c.sms = vec![kavenegar.clone(), melli.clone()];
        let caps = capabilities(&c).unwrap();
        assert!(!format!("{caps:?}").contains("SECRET"));
        assert!(format!("{caps:?}").contains("[\"kavenegar\", \"mellipayamak\"]"));
        c.sms = vec![melli.clone(), kavenegar];
        let caps = capabilities(&c).unwrap();
        assert!(format!("{caps:?}").contains("[\"mellipayamak\", \"kavenegar\"]"));
        // a private line and a login are both required
        melli.sender = None;
        c.sms = vec![melli.clone()];
        assert!(capabilities(&c).is_err());
        melli.sender = Some("5000100".into());
        melli.user = None;
        c.sms = vec![melli];
        assert!(capabilities(&c).is_err());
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
    fn zarinpal_config_gives_the_payments_capability_and_excludes_zibal() {
        let mut c = config(None);
        c.zarinpal = Some(karb_core::config::ZarinpalConfig {
            merchant: "m-SECRET".into(),
            api_base: None,
            timeout_secs: 5,
        });
        let caps = capabilities(&c).unwrap();
        assert_eq!(caps.payments().unwrap().id(), "zarinpal");
        assert!(!format!("{caps:?}").contains("SECRET"));
        c.zibal = Some(karb_core::config::ZibalConfig {
            merchant: "m".into(),
            api_base: None,
            timeout_secs: 5,
        });
        assert!(capabilities(&c).is_err());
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
