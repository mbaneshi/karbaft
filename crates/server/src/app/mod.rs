use crate::supervise::{TaskBoard, supervise_on};
use crate::{
    admin, api,
    flash::Flash,
    forms::{BuyerLimits, RateLimiter},
    health,
    live::{Live, spawn_reloader},
    maintenance::Maintenance,
    public,
    render::Renderer,
};
use anyhow::Context;
use axum::Router;
use karb_core::types::phone::Country;
use karb_core::{
    agent::{AgentDeps, Brain},
    auth::{Actor, PasswordGate},
    changeset::Changesets,
    clock::{Clock, SystemClock},
    command::Commands,
    config::Config,
    ctx::Ctx,
    db,
    entitlement::{self, Gate},
    entity::EntityStore,
    events::Bus,
    ids::{IdGen, UuidV7},
    jobs::{JobDecl, Lane},
    module::{Capabilities, Module, ModuleRegistry},
    notify::{self, LinkCode, NotifySettings},
    outbox,
    payment::{Payments, TopupRequest},
    policy::{Policy, RolePolicy},
    proposal::Proposals,
    settings::{Registry, SettingsStore, commands::UpdateSettings, site::SiteSettings},
    site::{ChromeSettings, SiteModule, theme::ThemeSettings},
    wallet,
};
use karb_engine::register_engine_commands;
use karb_provider_bale::Bale;
use karb_provider_ifthenpay::Ifthenpay;
use karb_provider_kavenegar::Kavenegar;
use karb_provider_mellipayamak::MelliPayamak;
use karb_provider_openai_compat::OpenAiCompat;
use karb_provider_smsgate::{Limits, SmsGate};
use karb_provider_stripe::Stripe;
use karb_provider_zarinpal::Zarinpal;
use karb_provider_zibal::Zibal;
use sqlx::SqlitePool;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use tokio::time::MissedTickBehavior;

mod capabilities;
mod jobs;
mod parts;

pub use self::capabilities::*;
pub use self::jobs::*;
pub use self::parts::*;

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
    /// The switch that closes the site during an upgrade ([`crate::maintenance`]).
    pub maintenance: Maintenance,
    pub modules: Arc<ModuleRegistry>,
    pub entities: EntityStore,
    /// Queued agent writes awaiting a person's approval.
    pub changesets: Changesets,
    pub proposals: Proposals,
    /// Everything waiting for a person: proposals, changesets and module sources.
    pub inbox: Arc<karb_core::inbox::Inbox>,
    /// The chat agent's dependencies (its ai sender may have no provider).
    pub agent: AgentDeps,
    /// The same chat as runs of the engine, used while the site's switch is
    /// on (issue #834).
    pub assistant: karb_engine::Assistant,
    /// Starts the child that reads an attached document
    /// (`karb_docs::sandbox`). Unset until the first one, then this program;
    /// a test, which is not `karb`, sets it first.
    pub readers: Arc<std::sync::OnceLock<&'static karb_docs::sandbox::Sandbox>>,
    /// Providers that push events to this site: limits, counters and the sink (F2b).
    pub inbound: Arc<crate::hooks::Inbound>,
    /// Per-IP limit for public form submissions.
    pub intake_limiter: Arc<RateLimiter>,
    /// Refused sends waiting for their redirect to be read ([`Flash`]).
    pub flash: Arc<Flash>,
    /// The store's order, request and payment-note sends ([`BuyerLimits`]).
    pub buyer_limits: Arc<BuyerLimits>,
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
    /// Calls per access key at the MCP door (#459).
    #[cfg(feature = "mcp")]
    pub mcp_limits: Arc<RateLimiter>,
    /// The public sample switch as last read ([`crate::sample_site`]).
    pub sample_forms: Arc<std::sync::Mutex<Option<bool>>>,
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

/// Stage 7 (#725): pages and the theme saved before versions existed get
/// one starting version each, before any lane or job can write. Idempotent:
/// a later boot finds nothing to do. Runs as the system actor.
async fn backfill_documents(state: &AppState) -> anyhow::Result<()> {
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let n = karb_core::document::backfill(&state.pool, &ctx).await?;
    if n > 0 {
        tracing::info!(versions = n, "starting document versions written");
    }
    Ok(())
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
    backfill_documents(&state).await?;
    if let (Some(cr), Some(transport)) = (&state.config.control_room, fleet_transport) {
        crate::fleet::spawn_poller(
            &state,
            cr,
            transport,
            Arc::new(karb_module_fleet::SqliteFleetStore::new(state.pool.clone())),
            caps.sms(),
        );
        crate::fleet::spawn_demo_checker(&state, Arc::new(crate::fleet::HttpProbe::new()?));
    }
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
    spawn_retention_sweep(
        &state.tasks,
        state.pool.clone(),
        state.modules.clone(),
        state.clock.clone(),
        state.assistant.clone(),
        state.maintenance.clone(),
    );
    // Only the server's start writes the job rows; one-shot commands do not.
    state.jobs.sync().await?;
    adopt_open_holds(&state).await;
    spawn_jobs(&state);
    crate::engine::spawn_engine(&state, engine).await;
    crate::storage::spawn_sweep(&state);
    #[cfg(feature = "content")]
    spawn_content_delivery(&state, caps.clone());
    spawn_link_poller(
        &state.tasks,
        state.pool.clone(),
        state.settings.clone(),
        caps,
        state.clock.clone(),
        state.maintenance.clone(),
    );
    let app = Router::new()
        .merge(api::api_router())
        .merge(admin::admin_router())
        .merge(health::health_router())
        .merge(crate::pay::callback_routes())
        .merge(crate::hooks::routes())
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
    // Notes a first opening of a sent offer's page (`crate::proactive`).
    let app = app.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        crate::proactive::offer_seen,
    ));
    // Passes everything on until the owner or operator closes the forms.
    let app = app.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        crate::sample_site::gate,
    ));
    let app = if state.renderer.is_sample() {
        tracing::info!("sample site: public pages say so and ask not to be indexed");
        app.layer(axum::middleware::map_response(crate::sample_site::noindex))
    } else {
        app
    };
    // Outermost: a closed site answers before anything else reads or writes.
    let app = app.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        crate::maintenance::gate,
    ));
    Ok((app, state))
}

/// The site's state with no background tasks and no router: what one-shot
/// CLI commands (e.g. `pack apply`) run commands against.
pub async fn build_state(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<AppState> {
    let state = build_parts(config, modules, caps).await?.0;
    // A one-shot command may save a page before the server first boots on
    // this version: the starting versions come first.
    backfill_documents(&state).await?;
    Ok(state)
}

/// Says loudly when the config and the stored currency disagree; the site
/// runs on the stored one (ADR 0609, decision 2).
pub fn report_currency(note: karb_core::settings::CurrencyNote) {
    use karb_core::settings::CurrencyNote::*;
    match note {
        Unchanged => {}
        Written(c) => tracing::info!(currency = %c, "the site's currency is fixed"),
        KeptStored {
            stored,
            wanted: Some(w),
        } => tracing::error!(
            stored = %stored,
            config = %w,
            "the config's currency differs from the stored one: running on the stored currency"
        ),
        KeptStored {
            stored,
            wanted: None,
        } => tracing::warn!(
            stored = %stored,
            "the config has no `currency` key: keeping the stored currency; write the key"
        ),
    }
}
