use crate::supervise::{TaskBoard, supervise_on};
use crate::{
    admin, api,
    flash::Flash,
    health,
    limiter::RateLimiter,
    live::{Live, spawn_reloader},
    maintenance::Maintenance,
    public::{self},
    render::Renderer,
};
use anyhow::Context;
use axum::{
    Router,
    extract::{Request, State},
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use karb_core::types::phone::Country;
use karb_core::{
    auth::{Actor, PasswordGate},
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
    module::{Capabilities, Module, ModuleBuilder, ModuleRegistry},
    notify::{self, NotifySettings},
    payment::Payments,
    policy::{Policy, RolePolicy},
    proposal::Proposals,
    settings::{Registry, SettingsStore},
    wallet,
};
use karb_engine::agent::{AgentDeps, Brain};
use karb_engine::register_engine_commands;
use karb_pages::settings::{chrome::ChromeSettings, phone::PhoneSettings, site::SiteSettings};
use karb_provider_bale::Bale;
use karb_provider_ifthenpay::Ifthenpay;
use karb_provider_kavenegar::Kavenegar;
use karb_provider_mellipayamak::MelliPayamak;
use karb_provider_openai_compat::OpenAiCompat;
use karb_provider_smsgate::{Limits, SmsGate};
use karb_provider_stripe::Stripe;
use karb_provider_zarinpal::Zarinpal;
use karb_provider_zibal::Zibal;
use karb_site::SiteModule;
use karb_site::changeset::Changesets;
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
    pub assistant: crate::held::Held,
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
    /// Booking codes by SMS: the site-wide hourly cap and wrong codes per
    /// address (the per-phone limit is `end_users.codes_by_phone`).
    pub booking_limits: Arc<crate::booking::BookingLimits>,
    /// Beacons per client address (a page sends one or two).
    pub beacon_limiter: Arc<RateLimiter>,
    /// Failed sign-ins per client address and per username (#53).
    pub login_by_ip: Arc<RateLimiter>,
    pub login_by_user: Arc<RateLimiter>,
    /// Chat link redeem misses per `external_ref` and per site.
    pub bot_limits: Arc<crate::api::bot::BotLimits>,
    /// The public sample switch as last read ([`crate::sample_site`]).
    pub sample_forms: Arc<karb_public::sample::Switch>,
    /// The last audit-chain verification, for `/readyz` (H0-12).
    pub audit: Arc<std::sync::RwLock<crate::health::AuditStatus>>,
    /// Privacy-preserving page-view counts, buffered in memory (C6).
    pub analytics: Arc<karb_visits::analytics::Analytics>,
    /// Bazdid: daily salt, open visit paths, live map, aggregate buffer.
    pub bazdid: Arc<karb_visits::bazdid::Bazdid>,
    /// Payments through the gateway: wallet top-up (C4), plan purchases (#92).
    pub payments: Payments,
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

impl AppState {
    /// [`AppState::agent_door`], owned, for a module's address.
    pub fn agent_house(&self) -> karb_core::agent_door::AgentHouse {
        karb_core::agent_door::AgentHouse {
            commands: self.commands.clone(),
            modules: self.modules.clone(),
            entities: self.entities.clone(),
            proposals: self.proposals.clone(),
            pool: self.pool.clone(),
        }
    }
}

/// What `karb pack` and `karb home` need of the open site.
impl karb_packs::Host for AppState {
    fn site(&self) -> karb_packs::Site {
        karb_packs::Site {
            pool: self.pool.clone(),
            read_pool: self.read_pool.clone(),
            settings: self.settings.clone(),
            registry: self.registry.clone(),
            modules: self.modules.clone(),
            commands: self.commands.clone(),
            entities: self.entities.clone(),
            storage: self.files.storage.clone(),
            clock: self.clock.clone(),
            ids: self.ids.clone(),
            data_dir: self.config.data_dir.clone(),
            base_url: self.config.base_url.clone(),
            booking_module: crate::booking::MODULE,
            control_room: self.config.control_room.is_some(),
        }
    }

    fn shaped(&self, group: &str, value: serde_json::Value) -> anyhow::Result<serde_json::Value> {
        use karb_core::settings::SettingsGroup;
        fn of<G: SettingsGroup>(value: serde_json::Value) -> anyhow::Result<serde_json::Value> {
            Ok(serde_json::to_value(serde_json::from_value::<G>(value)?)?)
        }
        match group {
            "brain" => of::<karb_engine::agent::Brain>(value),
            "phone" => of::<PhoneSettings>(value),
            _ => anyhow::bail!("no settings group {group} for a pack"),
        }
    }

    async fn ready_languages(&self) -> Vec<karb_core::text::Lang> {
        crate::language::available(self).await.1
    }

    async fn retired(&self, lang: karb_core::text::Lang) -> bool {
        crate::language::retired(self, lang).await
    }
}

impl AppState {
    /// The kernel's door for an agent that acts for a person.
    pub fn agent_door(&self) -> karb_core::agent_door::AgentDoor<'_> {
        karb_core::agent_door::AgentDoor {
            commands: &self.commands,
            modules: &self.modules,
            entities: &self.entities,
            proposals: &self.proposals,
            pool: &self.pool,
        }
    }
}

pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    clear_count_rooms(&config.data_dir);
    let (caps, gates) = capabilities_and_gates(&config)?;
    let (app, state) = build_app_with(config.clone(), modules(&config), caps).await?;
    fleet_only_on_control_room(&state).await?;
    spawn_sms_alarm(&state, gates);
    Ok((app, state))
}

/// The modules of the build, with the control room's parts where the config
/// has `[control_room]`.
pub fn modules(config: &Config) -> Vec<Box<dyn Module>> {
    match &config.control_room {
        Some(_) => modules_checked_in_by(config, karb_modules::Outbound::new()),
        None => karb_modules::all(),
    }
}

/// [`modules`] of a control room whose check-ins are remembered in `outbound`.
pub fn modules_checked_in_by(
    config: &Config,
    outbound: Arc<karb_modules::Outbound>,
) -> Vec<Box<dyn Module>> {
    let mut room = room(&config.data_dir);
    room.outbound = outbound;
    if let Some(cr) = &config.control_room {
        room.polled = cr.hosts.iter().map(|h| h.id.clone()).collect();
        room.hosts = cr.hosts.clone();
        room.poll_secs = cr.poll_secs;
        room.transport = transport(cr).ok();
        room.stale_after_secs = cr.stale_after_secs;
        let signer = crate::fleet::FileSigner::new(cr.signing_key_file.clone());
        room.signer = Arc::new(signer);
    }
    karb_modules::all_with(Some(room))
}

/// The modules with the control room's parts, whatever the config says: what
/// lists names and shapes asks for all of them.
pub fn modules_of_a_room(data_dir: &std::path::Path) -> Vec<Box<dyn Module>> {
    karb_modules::all_with(Some(room(data_dir)))
}

/// The signed calls to the hosts, by the control room's key.
fn transport(
    cr: &karb_core::config::ControlRoomConfig,
) -> anyhow::Result<Arc<dyn crate::fleet::Transport>> {
    let key = crate::fleet::load_signing_key(&cr.signing_key_file)?;
    Ok(Arc::new(crate::fleet::HttpTransport::new(key)?))
}

/// [`modules_of_a_room`] that polls `hosts` through `transport`.
pub fn modules_with_transport(
    data_dir: &std::path::Path,
    transport: Arc<dyn crate::fleet::Transport>,
    hosts: Vec<karb_core::config::FleetHost>,
) -> Vec<Box<dyn Module>> {
    let mut room = room(data_dir);
    room.transport = Some(transport);
    room.hosts = hosts;
    karb_modules::all_with(Some(room))
}

/// [`modules_of_a_room`] whose check of the demos asks `probe`.
pub fn modules_with_probe(
    data_dir: &std::path::Path,
    probe: Arc<dyn crate::fleet::DemoProbe>,
) -> Vec<Box<dyn Module>> {
    let mut room = room(data_dir);
    room.probe = probe;
    karb_modules::all_with(Some(room))
}

/// The room's parts with no config behind them: it polls no host and signs
/// nothing.
fn room(data_dir: &std::path::Path) -> karb_modules::Room {
    use crate::sample_site::{INTAKE_DISCARDED, LINE_AR, LINE_EN, LINE_FA, LINE_PT};
    karb_modules::Room {
        names: Arc::new(karb_provider_fleet_http::Dns),
        data_dir: data_dir.to_owned(),
        probe: Arc::new(karb_provider_fleet_http::Probe::default()),
        sample: karb_modules::Sample {
            lines: &[LINE_FA, LINE_AR, LINE_EN, LINE_PT],
            intake_discarded: INTAKE_DISCARDED,
        },
        transport: None,
        poll_secs: 300,
        hosts: Vec::new(),
        sender: || crate::brand::current().local_name("fa").to_string(),
        polled: Vec::new(),
        stale_after_secs: 0,
        sms_ready: Default::default(),
        outbound: karb_modules::Outbound::new(),
        signer: Arc::new(karb_modules::NoSigner),
    }
}

/// The control room's `fleet` module is on only where `[control_room]` is
/// configured (#366): on any other site it is switched off at boot, as the
/// system actor (so the event log shows it). A business's owner never needs
/// it, and its screens would only show internals. The control room keeps
/// whatever its owner set.
async fn fleet_only_on_control_room(state: &AppState) -> anyhow::Result<()> {
    let fleet = crate::pack::FLEET_MODULE;
    if state.config.control_room.is_some() {
        // Not switched on by itself: an owner's switch stays.
        if !state.modules.is_enabled(fleet) {
            tracing::error!(
                "[control_room] is set and the {fleet} module is off: no host's report is kept"
            );
        }
        return Ok(());
    }
    if !state.modules.is_enabled(fleet) {
        return Ok(());
    }
    let mut actor = Actor::job(&[]);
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
    let ctx = system_ctx(state);
    let n = karb_core::document::backfill(&state.pool, &ctx).await?;
    if n > 0 {
        tracing::info!(versions = n, "starting document versions written");
    }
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
    // A provider may carry the brand's name: the brand is read first.
    crate::brand::install_for(config)?;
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
        caps = caps.with_ai(Arc::new(
            OpenAiCompat::new(
                a.id.clone(),
                a.api_base.clone(),
                a.token.clone(),
                a.model.clone(),
                Duration::from_secs(a.timeout_secs),
            )?
            .local(a.local),
        ));
    }
    let payment_blocks = [
        config.zibal.is_some(),
        config.zarinpal.is_some(),
        config.ifthenpay.is_some(),
        config.stripe.is_some(),
    ];
    anyhow::ensure!(
        payment_blocks.iter().filter(|set| **set).count() <= 1,
        "more than one payment block is set ([zibal], [zarinpal], [ifthenpay], [stripe]): a site has one payment provider"
    );
    // A block that already exists is never refused for its lane (a running site must start again
    // at its next upgrade); it is only said once.
    if config.lane == karb_core::config::Lane::Foreign
        && (config.zibal.is_some() || config.zarinpal.is_some())
    {
        tracing::warn!("a home-market payment gateway block is set on a foreign-lane site");
    }
    if let Some(i) = &config.ifthenpay {
        let key =
            |f: &Option<std::path::PathBuf>, setting: &str| -> anyhow::Result<Option<String>> {
                f.as_ref().map(|p| read_secret(p, setting)).transpose()
            };
        caps = caps.with_payments(Arc::new(Ifthenpay::new(
            karb_provider_ifthenpay::Keys {
                mbway: key(&i.mbway_key_file, "[ifthenpay] mbway_key_file")?,
                multibanco: key(&i.multibanco_key_file, "[ifthenpay] multibanco_key_file")?,
                backoffice: key(&i.backoffice_key_file, "[ifthenpay] backoffice_key_file")?,
                callback: key(&i.callback_key_file, "[ifthenpay] callback_key_file")?,
            },
            i.api_base
                .clone()
                .unwrap_or_else(karb_provider_ifthenpay::default_api_base),
            i.refund_base
                .clone()
                .unwrap_or_else(karb_provider_ifthenpay::default_refund_base),
            Duration::from_secs(i.timeout_secs),
        )?));
    }
    if let Some(st) = &config.stripe {
        caps = caps.with_payments(Arc::new(Stripe::new(
            karb_provider_stripe::Config {
                secret_key: read_secret(&st.secret_key_file, "[stripe] secret_key_file")?,
                webhook_secret: st
                    .webhook_secret_file
                    .as_ref()
                    .map(|p| read_secret(p, "[stripe] webhook_secret_file"))
                    .transpose()?,
                api_version: st.api_version.clone(),
                allow_live: st.allow_live,
            },
            st.api_base
                .clone()
                .unwrap_or_else(karb_provider_stripe::default_api_base),
            Duration::from_secs(st.timeout_secs),
        )?));
    }
    if let Some(z) = &config.zarinpal {
        caps = caps.with_payments(Arc::new(
            Zarinpal::new(
                z.merchant.clone(),
                z.api_base
                    .clone()
                    .unwrap_or_else(karb_provider_zarinpal::default_api_base),
                Duration::from_secs(z.timeout_secs),
            )?
            .named(crate::brand::current().payment_name()),
        ));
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

/// A secret from its key file, once at start. An error names the setting and the path, never the
/// content; an empty file is refused.
fn read_secret(path: &std::path::Path, setting: &str) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("reading {setting} {}: {e}", path.display()))?;
    let secret = text.trim().to_owned();
    anyhow::ensure!(!secret.is_empty(), "{setting} {} is empty", path.display());
    Ok(secret)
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

/// Delivers due outbox rows every 5 s, in the network lane. Declared only
/// when the site can send on an outbox channel, Bale or SMS (rows wait
/// otherwise). An SMS-only site needs it too: owner alerts go out by SMS
/// since #209.
const OUTBOX_JOB: JobDecl = JobDecl {
    name: "outbox.send",
    command: "outbox.send",
    every: Duration::from_secs(5),
    perms: &["outbox:system"],
    lane: Lane::Network,
};

/// Asks every minute what became of the text messages a provider took (each
/// message on its own, slower turn). Declared only with a provider that can
/// tell. In the `heavy` lane: a phone that does not answer must not hold up
/// the outbox.
const DELIVERY_JOB: JobDecl = JobDecl {
    name: "outbox.delivery",
    command: "outbox.delivery",
    every: Duration::from_secs(60),
    perms: &["outbox:system"],
    lane: Lane::Heavy,
};

/// Settles or expires payment intents open for more than 15 minutes, every
/// minute. Declared only with a payment provider. Its lane is `heavy`, not
/// `network`: a lane runs one job at a time, and a gateway that hangs must
/// not hold up the outbox (it had a loop of its own before #702).
const PAYMENT_JOB: JobDecl = JobDecl {
    name: "payment.reconcile",
    command: "payment.reconcile",
    every: Duration::from_secs(60),
    perms: &["payment:system"],
    lane: Lane::Heavy,
};

/// Releases any wallet hold past its expiry, every hour: the safety net for
/// a hold whose own run-once job used up its attempts (the 60 s loop before
/// #702 retried forever). Declared on every site.
const HOLD_SWEEP_JOB: JobDecl = JobDecl {
    name: "wallet.hold.sweep",
    command: "wallet.hold.sweep",
    every: Duration::from_secs(3600),
    perms: &["wallet:system"],
    lane: Lane::Default,
};

/// Ended entitlements switch their module off, and the ones ending soon are
/// announced, once a day. Declared on every site.
const ENTITLEMENT_JOB: JobDecl = JobDecl {
    name: "entitlement.expire",
    command: entitlement::EXPIRE_COMMAND,
    every: Duration::from_secs(24 * 3600),
    perms: &[entitlement::SYSTEM_PERMISSION],
    lane: Lane::Default,
};

/// The kernel's own every-N jobs, under the module name `kernel`: the
/// proposal sweep, the inbox notice and the hold sweep on every site, and
/// the jobs for this site's providers.
fn kernel_jobs(caps: &Capabilities) -> Vec<(String, JobDecl)> {
    let mut jobs = vec![
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "proposal.sweep",
                command: "proposal.sweep",
                every: Duration::from_secs(600),
                perms: &["proposal:system"],
                lane: Lane::Default,
            },
        ),
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "inbox.notice",
                command: "inbox.notice",
                every: Duration::from_secs(1800),
                perms: &["inbox:system"],
                lane: Lane::Default,
            },
        ),
        (KERNEL.to_owned(), HOLD_SWEEP_JOB),
        (KERNEL.to_owned(), ENTITLEMENT_JOB),
        // The owner's morning brief (`crate::brief`): off until switched on.
        (KERNEL.to_owned(), crate::brief::JOB),
        // The inbox cards of the follow-up rules (`crate::proactive`): each
        // off until switched on.
        (KERNEL.to_owned(), karb_engine::proactive::JOB),
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "subscription.scan",
                command: "subscription.scan",
                every: Duration::from_secs(10),
                perms: &["subscription:system"],
                lane: Lane::Default,
            },
        ),
    ];
    if caps.has("messenger") || caps.has("sms") {
        jobs.push((KERNEL.to_owned(), OUTBOX_JOB));
    }
    if caps.sms().reporting().next().is_some() {
        jobs.push((KERNEL.to_owned(), DELIVERY_JOB));
    }
    if caps.payments().is_some() {
        jobs.push((KERNEL.to_owned(), PAYMENT_JOB));
    }
    jobs
}

/// The module name kernel jobs are listed under.
const KERNEL: &str = "kernel";

/// Makes the modules' once-only sends, one at a time.
fn spawn_once_sends(state: &AppState, caps: Capabilities) {
    // Asked first: the pairs' rights come from the list of every command.
    if !caps.has("messenger") {
        return;
    }
    let sends = Arc::new(crate::send_once::sends(state));
    if sends.is_empty() {
        return;
    }
    let state_ = state.clone();
    supervise_on(&state.tasks, "once-delivery", move || {
        let (state, caps, sends) = (state_.clone(), caps.clone(), sends.clone());
        async move {
            loop {
                state.maintenance.open().await;
                match crate::send_once::deliver_once(&state, &caps, &sends).await {
                    Ok(true) => continue,
                    Ok(false) => {}
                    // Logged where it failed, with the module's command.
                    Err(_) => {}
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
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
    maintenance: Maintenance,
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
        let maintenance = maintenance.clone();
        let ctx = Ctx {
            lang: None,
            actor: Actor::job(&[]),
            clock,
            ids: Arc::new(UuidV7),
            cause: None,
        };
        async move {
            let mut tick = tokio::time::interval(LINK_POLL_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                maintenance.open().await;
                match notify::has_live_code(&pool, ctx.clock.now()).await {
                    Ok(false) => continue,
                    Ok(true) => {}
                    Err(e) => {
                        tracing::warn!(error = %e, "link code check failed");
                        continue;
                    }
                }
                let mut at = offset.load(Ordering::SeqCst);
                let polled = notify::poll_links(&settings, &caps, &ctx, &mut at).await;
                offset.store(at, Ordering::SeqCst);
                if let Err(e) = polled {
                    tracing::warn!(error = %format_args!("{e:#}"), "bale link poll failed; will retry");
                }
            }
        }
    });
}

const RETENTION_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

const LIMITS_FORGET_EVERY: Duration = Duration::from_secs(60);

/// Drops what the modules' limits counted once its window is over, so that no
/// key waits for another call to leave the memory.
fn spawn_limits_keeping(
    tasks: &Arc<TaskBoard>,
    modules: Arc<ModuleRegistry>,
    clock: Arc<dyn Clock>,
) {
    supervise_on(tasks, "limits-keeping", move || {
        let (modules, clock) = (modules.clone(), clock.clone());
        async move {
            let mut tick = tokio::time::interval(LIMITS_FORGET_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                for (_, address) in modules.addresses() {
                    address.limits().forget(clock.now());
                }
            }
        }
    });
}

/// Runs the retention sweep at start-up and then daily (H0-4). Errors are
/// logged and retried at the next tick; a panic restarts it (H0-5).
fn spawn_retention_sweep(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    modules: Arc<ModuleRegistry>,
    clock: Arc<dyn Clock>,
    assistant: karb_engine::Assistant,
    maintenance: Maintenance,
) {
    supervise_on(tasks, "retention-sweep", move || {
        let (pool, modules, clock) = (pool.clone(), modules.clone(), clock.clone());
        let assistant = assistant.clone();
        let maintenance = maintenance.clone();
        async move {
            let mut tick = tokio::time::interval(RETENTION_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                maintenance.open().await;
                // Before the kernel's sweep, whose checkpoint then drops the
                // text this one clears from the write-ahead log too.
                sweep_engine_records(&assistant).await;
                let defs = modules.retained_entities();
                match karb_core::retention::sweep(&pool, &defs, clock.clone()).await {
                    Ok(r) => {
                        if !r.failed.is_empty() {
                            tracing::warn!(types = ?r.failed, "retention sweep: nothing of these went");
                        }
                        tracing::info!(
                            purged = r.purged,
                            left_out = r.left_out,
                            agent_messages = r.agent_messages,
                            changesets = r.changesets,
                            outbox_bodies = r.outbox_bodies,
                            outbox_recipients = r.outbox_recipients,
                            visit_sessions = r.visit_sessions,
                            end_user_accounts = r.end_users.accounts,
                            end_user_sessions = r.end_users.sessions,
                            end_user_codes = r.end_users.codes,
                            customer_records = r.customer_records,
                            customer_records_unowned = r.customer_unowned,
                            chat_link_codes = r.chat_links.codes,
                            chat_links = r.chat_links.links,
                            user_codes = r.user_codes,
                            run_once_jobs = r.run_once_jobs,
                            "retention sweep"
                        )
                    }
                    Err(e) => tracing::warn!(error = %e, "retention sweep failed; will retry"),
                }
            }
        }
    });
}

/// The engine's part of the retention sweep (#834): cut-off chat turns are
/// ended and the records of old finished runs removed. Logs counts only.
pub async fn sweep_engine_records(assistant: &karb_engine::Assistant) {
    match assistant.sweep().await {
        Ok(s) => tracing::info!(
            runs = s.runs,
            steps = s.steps,
            approvals = s.approvals,
            chats_finished = s.chats_finished,
            chats_failed = s.chats_failed,
            unreadable = s.unreadable,
            failed = s.failed(),
            "engine retention sweep"
        ),
        Err(e) => tracing::warn!(error = %e, "engine retention sweep failed; will retry"),
    }
}

const ANALYTICS_EVERY: Duration = Duration::from_secs(60);

/// Writes the visitor counts to the database every 60 s, each buffer in a
/// task of its own.
fn spawn_visit_flushes(state: &AppState) {
    spawn_every(state, "analytics-flush", ANALYTICS_EVERY, |s| async move {
        s.analytics.flush(&s.pool).await.map(drop)
    });
    spawn_every(state, "bazdid-flush", ANALYTICS_EVERY, |s| async move {
        s.bazdid.flush(&s.pool, s.clock.now()).await
    });
}

/// Watches the phone gateways ([`crate::sms_alarm`]). Nothing runs without
/// one.
fn spawn_sms_alarm(state: &AppState, gates: Vec<Arc<SmsGate>>) {
    if gates.is_empty() {
        return;
    }
    let gates = Arc::new(gates);
    spawn_every(state, "sms-alarm", Duration::from_secs(30), move |s| {
        let gates = gates.clone();
        async move {
            crate::sms_alarm::look(&s.pool, &system_ctx(&s), &gates).await;
            Ok(())
        }
    });
}

/// Runs `work` every `every`, not while the site is closed for an upgrade.
/// A failed run is logged and tried again at the next tick, a panic restarts
/// the task (H0-5).
fn spawn_every<F, Fut>(state: &AppState, name: &'static str, every: Duration, work: F)
where
    F: Fn(AppState) -> Fut + Clone + Send + 'static,
    Fut: Future<Output = anyhow::Result<()>> + Send + 'static,
{
    let site = state.clone();
    supervise_on(&state.tasks, name, move || {
        let (state, work) = (site.clone(), work.clone());
        async move {
            let mut tick = tokio::time::interval(every);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                state.maintenance.open().await;
                if let Err(e) = work(state.clone()).await {
                    tracing::warn!(error = %e, task = name, "background work failed; will retry");
                }
            }
        }
    });
}

/// The context of work the server does by itself.
fn system_ctx(state: &AppState) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::job(&[]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// Wallet holds taken before each hold had its own expiry job (#702): the
/// expired ones are released now and the others get their job. Runs before
/// the lanes start; a second boot finds nothing to do. A failure is logged
/// and does not stop the boot: the next start tries again.
async fn adopt_open_holds(state: &AppState) {
    match wallet::release_expired(&state.pool, state.clock.clone()).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(released = n, "expired wallet holds released"),
        Err(e) => tracing::warn!(error = %e, "releasing expired wallet holds failed"),
    }
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&[]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("wallet.hold_expired".to_owned()),
    };
    match wallet::schedule_open_holds(&state.pool, &ctx).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(scheduled = n, "open wallet holds given their expiry job"),
        Err(e) => tracing::warn!(error = %e, "scheduling open wallet holds failed"),
    }
}

/// The wait after a failed pass or a failed `next_wait`: 5 s in the network
/// lane, as the outbox's every-5-seconds job, a minute in the others.
fn jobs_fallback_wait(lane: karb_core::jobs::Lane) -> Duration {
    match lane {
        karb_core::jobs::Lane::Network => Duration::from_secs(5),
        _ => Duration::from_secs(60),
    }
}

/// One dispatcher per lane for module jobs (#628, #702): each runs what is
/// due in its lane, sleeps until the next job of that lane is due, and
/// repeats, so a slow job holds up only its own lane. A failed pass is
/// logged; after it, or when the next due time cannot be read, the task waits
/// [`jobs_fallback_wait`]. The slow lane also runs when `wake` is told. A
/// panic restarts the task.
fn spawn_jobs(state: &AppState, wake: Arc<tokio::sync::Notify>) {
    use karb_core::jobs::Lane;
    for lane in Lane::ALL {
        let jobs = state.jobs.clone();
        let name: &'static str = match lane {
            Lane::Default => "jobs-default",
            Lane::Network => "jobs-network",
            Lane::Heavy => "jobs-heavy",
        };
        let maintenance = state.maintenance.clone();
        // One waiter: a lane that is never told waits for its time alone.
        let wake = match lane {
            Lane::Heavy => wake.clone(),
            _ => Default::default(),
        };
        supervise_on(&state.tasks, name, move || {
            let (jobs, maintenance) = (jobs.clone(), maintenance.clone());
            let wake = wake.clone();
            async move {
                loop {
                    // Jobs that fall due while the site is closed run after.
                    maintenance.open().await;
                    // After a failed pass, back off: an overdue row would
                    // otherwise make `next_wait_in` answer one second, every
                    // second.
                    let wait = match jobs.run_due_in(lane).await {
                        Ok(_) => jobs
                            .next_wait_in(lane)
                            .await
                            .unwrap_or(jobs_fallback_wait(lane)),
                        Err(e) => {
                            tracing::warn!(error = %e, lane = lane.as_str(), "jobs pass failed; will retry");
                            jobs_fallback_wait(lane)
                        }
                    };
                    tokio::select! {
                        () = tokio::time::sleep(wait) => {}
                        () = wake.notified() => {}
                    }
                }
            }
        });
    }
}

/// The test seam: the module list and capabilities are injected.
pub async fn build_app_with(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<(Router, AppState)> {
    // The control room's signing key is read once, before anything starts:
    // a missing or bad key refuses to start.
    if let Some(cr) = &config.control_room {
        transport(cr)?;
    }
    let (state, engine) = build_parts(config, modules, caps.clone()).await?;
    backfill_documents(&state).await?;
    // Wakes the slow lane before its next due time: a job was just written.
    let wake: Arc<tokio::sync::Notify> = Default::default();
    if state.config.control_room.is_some() {
        crate::fleet::spawn_poller(&state, wake.clone());
    }
    spawn_reloader(
        &state.tasks,
        state.live.clone(),
        state.settings.clone(),
        &state.bus,
        crate::live::POLL,
    );
    crate::health::spawn_audit_verifier(state.clone());
    spawn_visit_flushes(&state);
    crate::health::spawn_write_probe(state.clone());
    spawn_limits_keeping(&state.tasks, state.modules.clone(), state.clock.clone());
    spawn_retention_sweep(
        &state.tasks,
        state.pool.clone(),
        state.modules.clone(),
        state.clock.clone(),
        state.assistant.assistant.clone(),
        state.maintenance.clone(),
    );
    // Only the server's start writes the job rows; one-shot commands do not.
    state.jobs.sync().await?;
    adopt_open_holds(&state).await;
    spawn_jobs(&state, wake);
    crate::engine::spawn_engine(&state, engine).await;
    crate::storage::spawn_sweep(&state);
    spawn_once_sends(&state, caps.clone());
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
        .merge(api::visits::public_routes())
        .merge(crate::storage::public_routes())
        .merge(crate::end_users::routes())
        .merge(crate::app_mounts::routes(&state))
        .merge(public::public_router());
    let app = crate::addresses::mount(&state, app)?
        .fallback(public::fallback)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            owner_head,
        ))
        .with_state(state.clone());
    // Notes a first opening of a sent offer's page (`crate::proactive`).
    let app = app.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        crate::offer_seen::offer_seen,
    ));
    // A link's `?from=` rides the page's own links and forms.
    let app = app.layer(axum::middleware::from_fn_with_state(
        karb_core::came_from::word as karb_visits::carried::Knows,
        karb_visits::carried::keep,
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
    // Around all of it: a write is not left half done with its caller.
    let app = app.layer(axum::middleware::from_fn(crate::to_the_end::run));
    // Last, so around everything: a panic anywhere in it, a write included, is answered.
    let app = app.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        crate::faults::answer,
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

/// The folders of `karb retention-count` in the data folder start with this.
const COUNT_ROOM: &str = ".retention-count";
/// Every running count holds this file shared, so that a start of the site can
/// tell a folder in use from one a killed count left.
const COUNT_LOCK: &str = ".retention-count.lock";

/// A folder of its own for one count, closed to others, and the hold on it
/// that lasts as long as the returned file.
pub fn count_room(
    data_dir: &std::path::Path,
) -> anyhow::Result<(std::fs::File, std::path::PathBuf)> {
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data_dir.join(COUNT_LOCK))?;
    lock.lock_shared()?;
    let mut new = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut new, 0o700);
    // It fails on a folder that is there: none is ever shared or taken over.
    let now = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    let run = format!("{}-{now}", std::process::id());
    let room = data_dir.join(format!("{COUNT_ROOM}-{run}"));
    new.create(&room)?;
    Ok((lock, room))
}

/// Removes the copies of people's data that killed counts left, unless a count
/// is running: then they wait for the next start.
fn clear_count_rooms(data_dir: &std::path::Path) {
    let Ok(lock) = std::fs::File::open(data_dir.join(COUNT_LOCK)) else {
        return;
    };
    if lock.try_lock().is_err() {
        tracing::warn!("a retention count is running: its folders are left");
        return;
    }
    let Ok(entries) = std::fs::read_dir(data_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(COUNT_ROOM)
            && name != COUNT_LOCK
            && let Err(e) = std::fs::remove_dir_all(entry.path())
        {
            tracing::warn!(folder = %name, error = %e, "a copy left by a retention count stays");
        }
    }
}

#[cfg(unix)]
fn same_user_as_the_database(data_dir: &std::path::Path) -> anyhow::Result<()> {
    use std::os::unix::fs::MetadataExt;
    // Who we are, as Linux says it; elsewhere nothing is asked.
    let (Ok(me), Ok(db)) = (
        std::fs::metadata("/proc/self"),
        std::fs::metadata(data_dir.join(karb_core::db::DB_FILE)),
    ) else {
        return Ok(());
    };
    anyhow::ensure!(
        me.uid() == db.uid(),
        "run this as the user that owns the database (user id {}), not as user id {}",
        db.uid(),
        me.uid()
    );
    Ok(())
}

#[cfg(not(unix))]
fn same_user_as_the_database(_: &std::path::Path) -> anyhow::Result<()> {
    Ok(())
}

/// `karb retention-count`: what the next clean-up of old data would remove.
/// It is that clean-up, run on a copy of the database which is then thrown
/// away; the site's database is only read. Files are not looked at.
pub async fn count_due(config: Config) -> anyhow::Result<String> {
    // Before anything is opened: even reading may leave a file beside the
    // database, and one of another user the site could not open.
    same_user_as_the_database(&config.data_dir)?;
    let live = karb_core::db::open_read_only(&config.data_dir).await?;
    let (_held, room) = count_room(&config.data_dir)?;
    let told = count_on_a_copy(config, &live, &room).await;
    // The copy holds people's data: saying that it is still there matters more
    // than the numbers.
    std::fs::remove_dir_all(&room)
        .with_context(|| format!("the copy is still in {}: remove it", room.display()))?;
    told
}

async fn count_on_a_copy(
    mut config: Config,
    live: &SqlitePool,
    room: &std::path::Path,
) -> anyhow::Result<String> {
    // It can't note the backup's time in a database it may only read, and the
    // warning about that says nothing to whoever counts.
    use tracing::instrument::WithSubscriber;
    let copy = karb_core::backup::backup_into(live, room, chrono::Utc::now())
        .with_subscriber(tracing::subscriber::NoSubscriber::default())
        .await?;
    std::fs::rename(copy, room.join(karb_core::db::DB_FILE))?;
    config.data_dir = room.to_owned();
    let state = build_state(config.clone(), modules(&config), Capabilities::default()).await?;
    let now = state.clock.now();
    let runs = karb_engine::retention::sweep_records(&state.pool, now).await?;
    let defs = state.modules.retained_entities();
    let r = karb_core::retention::sweep(&state.pool, &defs, state.clock.clone()).await?;
    state.pool.close().await;
    let lines = [
        ("records past their time", r.purged),
        (
            "rows that can't be read (they stay)",
            r.left_out + runs.unreadable,
        ),
        ("old versions of pages", r.document_versions),
        ("provider events", r.inbound.rows),
        ("provider events' bodies emptied", r.inbound.bodies),
        ("assistant messages", r.agent_messages),
        ("bot turns", r.bot_turns),
        ("AI call records", r.ai_invocations),
        ("changesets", r.changesets),
        ("sent message texts emptied", r.outbox_bodies),
        ("sent message numbers emptied", r.outbox_recipients),
        ("visit sessions", r.visit_sessions),
        ("records of erased accounts", r.customer_records),
        ("unused visitor accounts", r.end_users.accounts),
        ("visitor sessions", r.end_users.sessions),
        ("visitor codes", r.end_users.codes),
        ("chat link codes", r.chat_links.codes),
        ("ended chat links", r.chat_links.links),
        ("sign-in codes", r.user_codes),
        ("finished one-time jobs", r.run_once_jobs),
        ("finished assistant runs", runs.runs),
    ];
    let mut told = String::from("What the next clean-up would remove (nothing was removed):\n");
    for (what, n) in lines {
        told += &format!("{n:>9}  {what}\n");
    }
    if !r.failed.is_empty() {
        told += &format!("Nothing of these could go: {}\n", r.failed.join(", "));
    }
    Ok(told)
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

/// A built-in part that is its commands alone: its manifest, what registers
/// them, and the database they work on.
struct Part<F>(&'static str, F, SqlitePool);

impl<F: Fn(&mut ModuleBuilder, &SqlitePool) + Send + Sync> Module for Part<F> {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.1)(m, &self.2);
    }
}

/// [`build_state`] plus the engine's stores, for the background tick.
async fn build_parts(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<(AppState, crate::engine::EngineBoot)> {
    // Before anything shows a name: a brand folder that cannot be read stops
    // the start here.
    crate::brand::install_for(&config)?;
    // The page blocks every site has, before any page or module block is read.
    karb_modules::install_catalogue();
    let pool = db::open(&config.data_dir).await?;
    let files = Arc::new(crate::storage::build(&config, pool.clone())?);
    let shelf = karb_files::SiteShelf {
        storage: files.storage.clone(),
        cap: config.storage.site_cap_bytes,
    };
    let caps = caps
        .with_abroad(config.country != Country::Ir)
        .with_files(Arc::new(shelf));
    karb_core::settings::store_country(&pool, config.country, caps.sms().configured()).await?;
    karb_core::settings::store_zone(&pool, config.tz()).await?;
    report_currency(karb_core::settings::store_currency(&pool, config.currency).await?);
    let mut registry = Registry::new();
    registry.country = config.country;
    registry.keep_place::<SiteSettings>();
    registry.keep_place::<karb_pages::settings::theme::ThemeGroup>();
    registry.register::<karb_core::settings::languages::Languages>();
    registry.keep_place::<ChromeSettings>();
    registry.keep_place::<PhoneSettings>();
    registry.keep_place::<karb_pages::settings::header::HeaderSettings>();
    registry.register::<karb_pages::settings::layout::LayoutSettings>();
    registry.register::<Brain>();
    registry.register::<karb_core::capability::AiSettings>();
    registry.register::<NotifySettings>();
    registry.register::<karb_engine::proactive::ProactiveSettings>();
    registry.register::<crate::sample_site::PublicSample>();
    registry.register::<crate::brief::BriefSettings>();
    let bus = Bus::new();
    let policy: Arc<dyn Policy> = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let ids: Arc<dyn IdGen> = Arc::new(UuidV7);
    // The kernel's own public source; checked with the modules' at boot.
    karb_core::site::source::register("site", karb_site::posts_source::decl(crate::render::HOST))?;
    // Provider events: the route stores them, a run-once job processes them (F2b, F2c).
    let inbound = Arc::new(crate::hooks::Inbound::new());
    // The server's own parts: always on, with no switch and no price. A caller
    // may still name one among its modules, as before; it is taken once.
    let events = crate::inbound_work::Process {
        pool: pool.clone(),
        hooks: inbound.clone(),
    };
    let payments = crate::pay::payments(&config, &pool, &caps)?;
    let paid = payments.clone();
    let pay = move |m: &mut ModuleBuilder, db: &SqlitePool| crate::pay::register(m, db, &paid);
    // The languages are read once the settings stand, further down.
    let plans_live = Arc::new(std::sync::OnceLock::new());
    let languages = plans_live.clone();
    let pages = pool.clone();
    let host = karb_plans::pages::Host {
        pool: pool.clone(),
        payments: payments.clone(),
        base_lang: Arc::new(move || languages.get().map(|l: &Arc<crate::live::Live>| l.base())),
        published: Arc::new(move |slug| {
            let pool = pages.clone();
            Box::pin(async move {
                let found = crate::public::published_page(&pool, slug).await;
                found.ok().flatten().is_some()
            })
        }),
        sign_in: config.end_users.is_some(),
        tz: config.tz(),
        clock: clock.clone(),
        ids: ids.clone(),
    };
    let plan_part =
        move |m: &mut ModuleBuilder, _: &SqlitePool| karb_plans::pages::register(m, &host);
    macro_rules! part {
        ($id:literal, $register:expr) => {
            Box::new(Part(
                concat!(
                    "id = '",
                    $id,
                    "'\nlabel = '",
                    $id,
                    "'\nversion = '0.1.0'\nkernel = '>=0.0.1'"
                ),
                $register,
                pool.clone(),
            ))
        };
    }
    let translations = karb_site::translation_view::register;
    // Daftar reads the module list, which is built after the parts.
    let daftar = karb_daftar::Host {
        modules: Arc::default(),
        pool: pool.clone(),
        data_dir: config.data_dir.clone(),
        clock: clock.clone(),
        ids: ids.clone(),
    };
    // The morning brief is read from what is built after the parts.
    let brief_reader = karb_engine::brief_today::Reader::default();
    let desk = karb_engine::desk::Desk::default();
    // The ones that are their commands alone, sorted by path.
    let built_in: Vec<Box<dyn Module>> = vec![
        Box::new(SiteModule),
        Box::new(karb_pages::Pages),
        Box::new(karb_public::Public {
            notes: crate::brand::note,
        }),
        Box::new(events),
        Box::new(karb_notices::Notices),
        Box::new(karb_files::Files {
            storage: files.storage.clone(),
            cap: config.storage.site_cap_bytes,
            links: config.base_url.join("s/")?.to_string(),
        }),
        Box::new(karb_views::Views),
        Box::new(karb_daftar::Daftar::new(daftar.clone())),
        Box::new(karb_assistant::Assistant::new(
            karb_engine::chat::History::new(pool.clone()),
            brief_reader.clone(),
            desk.clone(),
        )),
        part!("colleagues", crate::colleagues::register),
        part!("hooks", crate::hooks::register),
        part!("pay", pay),
        part!("plans", plan_part),
        part!("jobs", crate::supervise::register),
        part!("translations", translations),
    ];
    let part = |m: &str| built_in.iter().any(|b| b.manifest() == m);
    let mut modules = modules;
    modules.retain(|m| !part(m.manifest()));
    // A module the operator sells is on only while the site is entitled.
    let prices = config.wallet.as_ref().and_then(|w| w.prices.clone());
    let sold = karb_core::module::module_features(&modules)?;
    let gate = Arc::new(Gate::new(pool.clone(), clock.clone(), prices, sold));
    gate.close_ended(ids.clone()).await?;
    let modules = ModuleRegistry::build_gated(
        built_in,
        modules,
        pool.clone(),
        &mut registry,
        &mut commands,
        &caps,
        clock.clone(),
        ids.clone(),
        bus.clone(),
        gate.clone(),
    )
    .await?;
    // A sale is judged by what the module says it lacks, so the refusal is
    // bound once the modules exist; nothing is sold before then.
    crate::readiness::refuse_unfillable(&gate, modules.readiness(), config.control_room.is_some());
    // The dashboard's views and reads (stage 6b-1), once every source is in.
    crate::views::install()?;
    // The site's pieces (UI primitives stage 5c), once their table exists.
    karb_site::library::load(&pool).await?;
    let registry = Arc::new(registry);
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        registry.clone(),
        bus.clone(),
    ));
    // The intake starts in the Iranian lane; the site's own configuration says which it is.
    inbound.set_lane(config.lane.into());
    inbound.set_sink(Arc::new(crate::inbound_work::JobSink::new(
        clock.clone(),
        ids.clone(),
    )));
    Gate::register_commands(&gate, &modules, &mut commands);
    settings.register_commands(&mut commands);
    // One gate a site: signing in and adding a colleague share its places.
    let passwords = PasswordGate::standard();
    let staff = karb_core::staff::Staff::new(pool.clone(), passwords.clone());
    karb_core::staff::Staff::register_commands(&Arc::new(staff), &mut commands);
    let entities = EntityStore::new(pool.clone(), bus.clone());
    let changesets = Changesets::new(entities.clone(), modules.entity("page"))
        .with_settings((*settings).clone());
    changesets.register_commands(&mut commands);
    karb_core::document::commands::register(
        &mut commands,
        karb_core::document::commands::Deps {
            pool: pool.clone(),
            policy: policy.clone(),
            entities: entities.clone(),
            page: modules.entity("page"),
            settings: (*settings).clone(),
        },
    );
    let proposals = Proposals::new(pool.clone(), clock.clone());
    proposals.register_commands(&mut commands);
    let engine =
        crate::engine::engine_boot(&config.data_dir, &pool, &clock, &ids, &proposals).await?;
    register_engine_commands(
        &mut commands,
        engine.approvals.clone(),
        engine.control.clone(),
        engine.budgets.clone(),
        engine.workflows.clone(),
    );
    // Two sources of the kernel's own, then whatever modules declare. A
    // duplicate source name stops the boot with the kernel's message.
    let mut sources: Vec<Arc<dyn karb_core::inbox::InboxSource>> =
        vec![Arc::new(proposals.clone()), Arc::new(changesets.clone())];
    sources.extend(modules.inbox_sources());
    let inbox = Arc::new(karb_core::inbox::Inbox::new(sources.clone())?);
    crate::colleagues::ensure_roles(&pool, &modules).await?;
    let _ = brief_reader.set(karb_engine::brief_today::Host {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        proposals: proposals.clone(),
        changesets: changesets.clone(),
        ids: ids.clone(),
        base_url: config.base_url.clone(),
        tz: config.tz(),
        bale: config.bale.is_some(),
        sms: !config.sms.is_empty(),
    });
    // One `register_commands` per area, beside what it registers. A new area
    // adds its call here, sorted by path (tests/registration.rs), so two new
    // areas add lines in two places.
    // registration: start
    crate::brief::register_commands(
        &mut commands,
        &config,
        &pool,
        &caps,
        &clock,
        &settings,
        &modules,
        sources,
    )?;
    let scan_commands = karb_engine::proactive::register(
        &mut commands,
        config.tz(),
        &pool,
        &settings,
        &modules,
        &proposals,
    )
    .await?;
    // registration: end
    let mut declared = modules.subscriptions();
    declared.extend(crate::colleagues::subscriptions());
    let subscriptions = karb_core::subscription::Subscriptions::new(pool.clone(), declared)?;
    subscriptions.register_commands(&mut commands);
    modules.check_waiting_rights(&commands)?;
    modules.check_customers()?;
    for r in modules.screen_reads().screens() {
        let (owner, name, label) = (&r.owner, r.name, r.label);
        let (filters, fields, right) = (r.filters, r.fields, r.right);
        crate::views::install_module_read(owner, name, label, filters, fields, right, &r.parts)?;
    }
    crate::public::asks_are_answered(&modules)?;
    let commands = Arc::new(commands);
    subscriptions.check(&commands)?;
    // A broken job declaration stops the boot with its message. This only
    // checks: `build_app_with` writes the rows.
    let jobs = Arc::new(karb_core::jobs::Jobs::new(
        pool.clone(),
        clock.clone(),
        ids.clone(),
        commands.clone(),
        kernel_jobs(&caps)
            .into_iter()
            .chain(modules.jobs())
            .collect(),
    )?);
    // `changeset.approve` runs ops through the registry it lives in.
    changesets.bind(&commands);
    // An approved proposal runs its command through the registry too.
    proposals.bind(&commands);
    let _ = scan_commands.set(Arc::downgrade(&commands));
    let live = Live::load(&settings).await?;
    let _ = plans_live.set(live.clone());
    let mut renderer = Renderer::with_modules(
        Some(config.data_dir.join("themes/active")),
        &modules.templates(),
    );
    // Read once, at start.
    let sample = crate::sample_site::is_sample(&config.data_dir);
    if sample {
        renderer.mark_sample();
    }
    karb_core::hand_over(&pool, config.base_url.as_str(), sample).await?;
    let renderer = Arc::new(renderer);
    let read_pool = crate::module_pages::read_pool(&config.data_dir).await?;
    // The one door for a model call; the engine reaches it through `agent.gate`.
    let gate = karb_core::capability::AiGate::new(pool.clone(), settings.clone(), caps.ai())
        .with_config_prices(config.wallet.as_ref().and_then(|w| w.prices.clone()));
    let agent = AgentDeps::new(
        pool.clone(),
        gate,
        commands.clone(),
        changesets.clone(),
        settings.clone(),
        entities.clone(),
        modules.entity("page"),
    )
    .with_record_proposals(proposals.clone(), modules.agent_proposed());
    // At most this many of the assistant's proposals wait at once: from one
    // person, and on the whole site.
    proposals.limit_each(karb_engine::agent::ASSISTANT_ORIGIN, 20);
    proposals.limit(karb_engine::agent::ASSISTANT_ORIGIN, 60);
    #[cfg(feature = "mcp")]
    proposals.limit("mcp", karb_core::agent_door::MAX_PENDING);
    #[cfg(feature = "mcp")]
    proposals.limit("api", karb_core::agent_door::MAX_PENDING);
    let assistant = crate::engine::assistant(&engine, &pool, &clock, &ids, &agent).await?;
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
    let modules = Arc::new(modules);
    // Held weakly: the list holds the parts, and Daftar is one of them.
    let _ = daftar.modules.set(Arc::downgrade(&modules));
    let _ = desk.set(karb_engine::desk::Host {
        assistant: assistant.clone(),
        commands: commands.clone(),
        pool: pool.clone(),
        clock: clock.clone(),
        site_prefix: config.bot_site_prefix(),
    });
    let state = AppState {
        sample_forms: Default::default(),
        files,
        pool,
        read_pool,
        settings,
        registry,
        bus,
        bazdid: Arc::new(karb_visits::bazdid::Bazdid::new(
            config.base_url.host_str().unwrap_or_default(),
            config.tz(),
            crate::api::visits::begins,
        )),
        maintenance: Maintenance::new(&config.data_dir),
        config: Arc::new(config),
        live,
        renderer,
        commands,
        jobs,
        policy,
        clock,
        ids,
        passwords,
        modules,
        entities,
        changesets,
        proposals,
        inbox,
        agent,
        assistant: crate::held::Held {
            assistant,
            desk: desk.clone(),
            brief: brief_reader.clone(),
        },
        readers: Arc::default(),
        inbound,
        intake_limiter: Arc::new(RateLimiter::intake()),
        flash: Arc::default(),
        booking_limits,
        beacon_limiter: Arc::new(RateLimiter::new(60, chrono::Duration::minutes(1), 10_000)),
        login_by_ip: Arc::new(RateLimiter::login_by_ip()),
        login_by_user: Arc::new(RateLimiter::login_by_user()),
        bot_limits: Arc::default(),
        audit: Arc::default(),
        analytics: Arc::new(karb_visits::analytics::Analytics::new(
            karb_visits::analytics::MAX_KEYS,
            crate::api::visits::begins,
        )),
        payments,
        readiness: Arc::default(),
        tasks: Arc::default(),
        end_users,
        phone_codes,
    };
    Ok((state, engine))
}

/// The owner's SEO on a public page on its way out: what it is and which page
/// takes it, `karb_public` says.
async fn owner_head(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_owned();
    let is_get = req.method() == Method::GET;
    let res = next.run(req).await;
    let kind = res.headers().get(header::CONTENT_TYPE);
    let kind = kind.and_then(|v| v.to_str().ok());
    let marked = res.headers().contains_key("x-robots-tag");
    if !karb_public::takes_head(&path, is_get, res.status().as_u16(), kind, marked) {
        return res;
    }
    let head = async {
        let mut read = state.modules.read("public", &state.read_pool).await?;
        karb_public::page_head(&mut read, &path).await
    };
    let head = match head.await {
        Ok(Some(head)) => head,
        Ok(None) => return res,
        Err(e) => {
            tracing::warn!(error = ?e, "the owner's SEO failed to load");
            return res;
        }
    };
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, 4 * 1024 * 1024).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    let body = match std::str::from_utf8(&bytes) {
        Ok(html) => axum::body::Body::from(head.put_in(html)),
        Err(_) => axum::body::Body::from(bytes),
    };
    Response::from_parts(parts, body)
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
    fn a_failed_network_pass_is_retried_after_five_seconds() {
        use karb_core::jobs::Lane;
        assert_eq!(jobs_fallback_wait(Lane::Network), Duration::from_secs(5));
        for lane in [Lane::Default, Lane::Heavy] {
            assert_eq!(jobs_fallback_wait(lane), Duration::from_secs(60));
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
        // Both can say what became of a message, so the site asks them.
        let asks = |c: &Capabilities| kernel_jobs(c).iter().any(|(_, j)| *j == DELIVERY_JOB);
        assert!(asks(&caps));
        let fake = Arc::new(karb_core::capability::FakeSms::default());
        assert!(!asks(&Capabilities::default().with_sms(fake)));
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
