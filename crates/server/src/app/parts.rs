//! Building the state and the engine's stores: one start-up path.

use super::*;

/// [`build_state`] plus the engine's stores, for the background tick.
pub(super) async fn build_parts(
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
    let caps = caps.with_abroad(config.country != Country::Ir);
    karb_core::settings::store_country(&pool, config.country, caps.sms().configured()).await?;
    karb_core::settings::store_zone(&pool, config.tz()).await?;
    report_currency(karb_core::settings::store_currency(&pool, config.currency).await?);
    let mut registry = Registry::new();
    registry.country = config.country;
    registry.register::<SiteSettings>();
    registry.register::<ThemeSettings>();
    registry.register::<karb_core::settings::languages::Languages>();
    registry.register::<ChromeSettings>();
    registry.register::<crate::phone_ui::PhoneSettings>();
    registry.register::<crate::header_ui::HeaderSettings>();
    registry.register::<karb_core::settings::layout::LayoutSettings>();
    registry.register::<Brain>();
    registry.register::<karb_core::capability::AiSettings>();
    registry.register::<NotifySettings>();
    registry.register::<crate::proactive::ProactiveSettings>();
    registry.register::<crate::sample_site::PublicSample>();
    registry.register::<crate::brief::BriefSettings>();
    #[cfg(feature = "work")]
    registry.register::<crate::work_rules::TaskRules>();
    if config.control_room.is_some() {
        registry.register::<crate::fleet::ControlRoomSettings>();
    }
    let bus = Bus::new();
    let policy: Arc<dyn Policy> = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let ids: Arc<dyn IdGen> = Arc::new(UuidV7);
    // The kernel's own public source; checked with the modules' at boot.
    karb_core::site::source::register("site", crate::posts_source::decl())?;
    // A module the operator sells is on only while the site is entitled.
    let prices = config.wallet.as_ref().and_then(|w| w.prices.clone());
    let sold = karb_core::module::module_features(&modules)?;
    let gate = Arc::new(Gate::new(pool.clone(), clock.clone(), prices, sold));
    gate.close_ended(ids.clone()).await?;
    crate::readiness::refuse_unfillable(&gate, pool.clone(), config.control_room.is_some());
    let modules = ModuleRegistry::build_gated(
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
    commands.register(entitlement::Purchase {
        registry: modules.clone(),
        gate: gate.clone(),
    });
    commands.register(entitlement::Grant {
        registry: modules.clone(),
        gate: gate.clone(),
    });
    commands.register(entitlement::Expire {
        registry: modules.clone(),
        gate,
    });
    // The dashboard's views and reads (stage 6b-1), once every source is in.
    crate::views::install()?;
    // The site's pieces (UI primitives stage 5c), once their table exists.
    karb_core::site::library::load(&pool).await?;
    let registry = Arc::new(registry);
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        registry.clone(),
        bus.clone(),
    ));
    commands.register(UpdateSettings::new((*settings).clone()));
    // Provider events: the route stores them, a run-once job processes them (F2b, F2c).
    let inbound = Arc::new(crate::hooks::Inbound::new());
    // The intake starts in the Iranian lane; the site's own configuration says which it is.
    inbound.set_lane(config.lane.into());
    inbound.set_sink(Arc::new(crate::inbound_work::JobSink::new(
        clock.clone(),
        ids.clone(),
    )));
    commands.register(crate::inbound_work::Process::new(
        pool.clone(),
        inbound.clone(),
    ));
    commands.register(LinkCode::new(pool.clone()));
    commands.register(karb_core::outbox::Retry::new(pool.clone()));
    commands.register(karb_core::jobs::Pause::new(pool.clone()));
    commands.register(karb_core::jobs::List::new(pool.clone()));
    commands.register(karb_core::jobs::Stop::new(pool.clone()));
    // Verified payments credit the wallet primitive (C1).
    let payments = Payments::new(
        pool.clone(),
        caps.payments(),
        config.base_url.join("pay/callback")?,
    );
    payments.set_wallet(Arc::new(crate::pay::CoreWallet));
    commands.register(TopupRequest::new(payments.clone()));
    // The kernel's own jobs' commands (#702): always registered, declared as
    // jobs only for the providers this site has (`kernel_jobs`).
    // Behind the morning brief's rule that one past its day never leaves.
    commands.register(crate::brief::SendOutbox {
        deliver: outbox::SendDue::new(pool.clone(), caps.clone(), OUTBOX_BATCH),
        pool: pool.clone(),
        tz: config.tz(),
    });
    commands.register(outbox::AskDue::new(pool.clone(), caps.clone()));
    commands.register(karb_core::payment::Reconcile::new(
        payments.clone(),
        chrono::Duration::minutes(crate::pay::STALE_AFTER_MINUTES),
    ));
    commands.register(wallet::ExpireHold::new(pool.clone()));
    commands.register(wallet::SweepHolds::new(pool.clone()));
    commands.register(karb_core::translation::SetTranslation::new(pool.clone()));
    commands.register(karb_core::translation::DeleteTranslation::new(pool.clone()));
    commands.register(karb_core::plans::SavePlan::new(pool.clone()));
    commands.register(karb_core::plans::RefundPurchase::new(pool.clone()));
    #[cfg(feature = "content")]
    crate::content_plan::register(
        &mut commands,
        crate::content_plan::Parts {
            pool: pool.clone(),
            modules: Arc::new(modules.clone()),
            tz: config.tz(),
            bot: config.bale.is_some(),
        },
    );
    let staff = karb_core::staff::Staff::new(pool.clone(), PasswordGate::standard());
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
    // The notice counts nothing while a sent morning brief's window is open.
    let notice = crate::brief::notice_inbox(
        sources.clone(),
        settings.clone(),
        pool.clone(),
        clock.clone(),
    )?;
    karb_core::inbox::Inbox::register_commands(&notice, pool.clone(), &mut commands);
    #[cfg(feature = "work")]
    let task_commands = Arc::new(std::sync::OnceLock::new());
    #[cfg(feature = "work")]
    commands.register(crate::work_rules::RunRules {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        commands: task_commands.clone(),
        tz: config.tz(),
    });
    commands.register(crate::brief::SendBrief {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        sources,
        base_url: config.base_url.clone(),
        tz: config.tz(),
        bale: caps.has("messenger"),
        sms: caps.has("sms"),
    });
    // Its own table: the cases that had a card.
    sqlx::raw_sql(crate::proactive::SETUP)
        .execute(&pool)
        .await?;
    proposals.limit(crate::proactive::ORIGIN, crate::proactive::MAX_PENDING);
    let scan_commands = Arc::new(std::sync::OnceLock::new());
    commands.register(crate::proactive::Scan {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        proposals: proposals.clone(),
        commands: scan_commands.clone(),
        tz: config.tz(),
    });
    crate::colleagues::ensure_roles(&pool).await?;
    commands.register(crate::colleagues::EndTurns);
    let mut declared = modules.subscriptions();
    declared.extend(crate::colleagues::subscriptions());
    let subscriptions = karb_core::subscription::Subscriptions::new(pool.clone(), declared)?;
    subscriptions.register_commands(&mut commands);
    let commands = Arc::new(commands);
    subscriptions.check(&commands)?;
    #[cfg(feature = "work")]
    let _ = task_commands.set(Arc::downgrade(&commands));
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
    let mut renderer = Renderer::with_modules(
        Some(config.data_dir.join("themes/active")),
        &modules.templates(),
    );
    // Read once, at start.
    if crate::sample_site::is_sample(&config.data_dir) {
        renderer.mark_sample();
    }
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
    proposals.limit_each(karb_core::agent::ASSISTANT_ORIGIN, 20);
    proposals.limit(karb_core::agent::ASSISTANT_ORIGIN, 60);
    #[cfg(feature = "mcp")]
    proposals.limit(crate::api::mcp::ORIGIN, crate::api::mcp::MAX_PENDING);
    #[cfg(feature = "mcp")]
    proposals.limit(crate::api::keyed::ORIGIN, crate::api::mcp::MAX_PENDING);
    let assistant = crate::engine::assistant(&engine, &pool, &clock, &ids, &agent).await?;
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
        sample_forms: Default::default(),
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
        maintenance: Maintenance::new(&config.data_dir),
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
        proposals,
        inbox,
        agent,
        assistant,
        readers: Arc::default(),
        inbound,
        intake_limiter: Arc::new(RateLimiter::intake()),
        flash: Arc::default(),
        buyer_limits: Arc::new(BuyerLimits::new()),
        booking_limiter: Arc::new(RateLimiter::booking()),
        booking_limits,
        login_by_ip: Arc::new(RateLimiter::login_by_ip()),
        login_by_user: Arc::new(RateLimiter::login_by_user()),
        bot_limits: Arc::default(),
        #[cfg(feature = "mcp")]
        mcp_limits: Arc::new(crate::api::mcp::limiter()),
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
