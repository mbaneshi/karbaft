use super::*;
use std::mem::take;
/// `module -> (enabled, reason)`. Never held across an `.await`.
type Cache = Arc<RwLock<HashMap<String, (bool, Option<String>)>>>;

/// Whether the switch of `id` stands on.
fn on(cache: &Cache, id: &str) -> bool {
    let switches = cache.read().expect("module cache lock");
    switches.get(id).is_some_and(|(e, _)| *e)
}

pub(crate) struct ModuleInfo {
    pub(crate) manifest: Manifest,
    /// Given by the host as a built-in part, not as a module.
    built_in: bool,
    pub(crate) entities: Vec<Arc<EntityDef>>,
    settings: Vec<Value>,
    addresses: Vec<Declared>,
    templates: Vec<(&'static str, &'static str)>,
    sitemaps: Vec<Sitemap>,
    mounts: Vec<AppMount>,
    jobs: Vec<JobDecl>,
    subscriptions: Vec<SubscriptionDecl>,
    once: Vec<[&'static str; 2]>,
    inbox: Vec<Arc<dyn InboxSource>>,
}

pub(crate) struct Inner {
    pool: SqlitePool,
    pub(crate) modules: Vec<ModuleInfo>,
    owner: crate::owner_work::Declared,
    pub(crate) reads: Arc<crate::named_read::Reads>,
    cache: Cache,
    caps: Capabilities,
    gate: Arc<dyn Entitlements>,
}

#[derive(Clone)]
pub struct ModuleRegistry {
    pub(crate) inner: Arc<Inner>,
}

/// Rejects a command with `ModuleDisabled` while its module is off.
struct Guarded {
    module: String,
    cache: Cache,
    gate: Arc<dyn Entitlements>,
    inner: Box<dyn ErasedCommand>,
}

impl Guarded {
    /// The operator loading a module's data before the site has unlocked it:
    /// its own import, under the system actor. Nothing is shown until then.
    fn loads_locked(&self, ctx: &Ctx) -> bool {
        ctx.actor.kind == ActorKind::System
            && self.inner.name().strip_suffix(".import") == Some(&self.module)
            && matches!(
                self.gate.entitled(&module_feature(&self.module)),
                Entitled::No { .. }
            )
    }
}

impl Guarded {
    /// A read of the owner's own rows after the module's end: it declares
    /// itself one, the end (not the owner) switched the module off, the site
    /// was once entitled, and a person asks. Not the assistant, a program's
    /// key or a visitor.
    fn reads_after_end(&self, ctx: &Ctx) -> bool {
        let feature = module_feature(&self.module);
        self.inner.reads()
            && !self.inner.callers().contains(&Caller::Visitor)
            && ctx.actor.kind == ActorKind::Human
            // An owner's own switch leaves no reason.
            && self
                .cache
                .read()
                .expect("module cache lock")
                .get(&self.module)
                .and_then(|(_, why)| why.as_deref())
                .is_some_and(|why| why.starts_with("entitlement."))
            && matches!(self.gate.entitled(&feature), Entitled::No { .. })
            && self.gate.ever_held(&feature)
    }

    /// Why a command of a module that is off is refused: a person is told
    /// that the subscription has ended, when that is why.
    fn refusal(&self, ctx: &Ctx) -> CommandError {
        let person = matches!(ctx.actor.kind, ActorKind::Human | ActorKind::Agent);
        match self.gate.entitled(&module_feature(&self.module)) {
            Entitled::No { expired: true, .. } if person => CommandError::SubscriptionEnded,
            _ => CommandError::ModuleDisabled,
        }
    }
}

#[async_trait]
impl ErasedCommand for Guarded {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn description(&self) -> &str {
        self.inner.description()
    }
    fn permission(&self) -> &str {
        self.inner.permission()
    }
    fn autonomy(&self) -> Autonomy {
        self.inner.autonomy()
    }
    fn callers(&self) -> &'static [Caller] {
        self.inner.callers()
    }
    fn generated_intake(&self) -> bool {
        self.inner.generated_intake()
    }
    fn reads(&self) -> bool {
        self.inner.reads()
    }
    fn input_schema(&self) -> Value {
        self.inner.input_schema()
    }
    fn available(&self) -> bool {
        on(&self.cache, &self.module)
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        if !self.available() && !self.loads_locked(ctx) && !self.reads_after_end(ctx) {
            return Err(self.refusal(ctx));
        }
        self.inner.run(ctx, input).await
    }
    async fn dry_run(&self, ctx: &Ctx, input: Value) -> Result<Option<Value>, CommandError> {
        if !self.available() && !self.loads_locked(ctx) {
            return Err(self.refusal(ctx));
        }
        self.inner.dry_run(ctx, input).await
    }
}

/// An inbox source that is silent while its module is off.
struct EnabledOnly {
    module: String,
    cache: Cache,
    inner: Arc<dyn InboxSource>,
}

impl EnabledOnly {
    fn on(&self) -> bool {
        on(&self.cache, &self.module)
    }
}

#[async_trait]
impl InboxSource for EnabledOnly {
    fn name(&self) -> &'static str {
        self.inner.name()
    }
    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        if !self.on() {
            return Ok(Vec::new());
        }
        self.inner.waiting(ctx, limit).await
    }
    async fn count(&self) -> anyhow::Result<u64> {
        if !self.on() {
            return Ok(0);
        }
        self.inner.count().await
    }
}

#[derive(Deserialize, JsonSchema)]
struct SetEnabledInput {
    module: String,
    enabled: bool,
}

struct SetEnabled {
    registry: ModuleRegistry,
}

#[async_trait]
impl Command for SetEnabled {
    const NAME: &'static str = "modules.set_enabled";
    const DESCRIPTION: &'static str = "Enable or disable a module for this site.";
    const PERMISSION: &'static str = "modules:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetEnabledInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SetEnabledInput) -> Result<Value, CommandError> {
        self.registry
            .set_enabled(ctx, &input.module, input.enabled)
            .await
    }
}

/// `(enabled, reason)` as stored; `None`: never decided.
async fn switch_row(
    tx: &mut sqlx::SqliteConnection,
    id: &str,
) -> anyhow::Result<Option<(i64, Option<String>)>> {
    let sql = "SELECT enabled, reason FROM site_modules WHERE module = ?";
    let row = sqlx::query_as(sql).bind(id).fetch_optional(tx).await?;
    Ok(row)
}

/// Writes one module's switch over what stood there, with its event.
async fn write_switch(
    tx: &mut sqlx::SqliteConnection,
    ctx: &Ctx,
    command: Option<&str>,
    id: &str,
    row: Option<(i64, Option<String>)>,
    state: &(bool, Option<String>),
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO site_modules (module, enabled, reason, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(module) DO UPDATE SET enabled = ?2, reason = ?3, updated_at = ?4",
    )
    .bind(id)
    .bind(i64::from(state.0))
    .bind(&state.1)
    .bind(crate::clock::to_db(ctx.clock.now()))
    .execute(&mut *tx)
    .await?;
    eventlog::append(
        tx,
        ctx,
        command,
        NewEvent {
            entity_type: "module",
            entity_id: id,
            event: if state.0 { "enabled" } else { "disabled" },
            before: row.map(|(e, r)| json!({"enabled": e != 0, "reason": r})),
            after: Some(json!({"enabled": state.0, "reason": state.1})),
            changed: None,
        },
    )
    .await?;
    Ok(())
}

/// Decides one module's switch and writes it, with its event, when it
/// changed: at boot, and whenever an entitlement changes. `turn_on` also
/// undoes an owner's disable (they have just bought the module).
async fn settle(
    tx: &mut sqlx::SqliteConnection,
    ctx: &Ctx,
    command: Option<&str>,
    manifest: &Manifest,
    caps: &Capabilities,
    entitled: &Entitled,
    turn_on: bool,
) -> anyhow::Result<(bool, Option<String>)> {
    let id = &manifest.id;
    let row = switch_row(tx, id).await?;
    let automatic = |r: &str| r.starts_with("capability.missing:") || r.starts_with("entitlement.");
    let missing = manifest.requires.iter().find(|r| !caps.has(r));
    let state = match (row.clone(), missing) {
        // an owner's disable is kept as is, so it outlives a capability blip
        (Some((0, None)), Some(_)) => (false, None),
        // otherwise a missing capability wins, whatever the row says
        (_, Some(cap)) => (false, Some(format!("capability.missing:{cap}"))),
        (None, None) => (true, None),
        // capability or entitlement back: undo only an automatic disable
        (Some((0, Some(reason))), None) if automatic(&reason) => (true, None),
        (Some((0, _)), None) if turn_on => (true, None),
        (Some((e, reason)), None) => (e != 0, reason),
    };
    let state = match entitled {
        Entitled::No { expired, .. } if state.0 => {
            let why = if *expired { "expired" } else { "missing" };
            let feature = module_feature(id);
            (false, Some(format!("entitlement.{why}:{feature}")))
        }
        _ => state,
    };
    if row.as_ref() == Some(&(i64::from(state.0), state.1.clone())) {
        return Ok(state);
    }
    write_switch(tx, ctx, command, id, row, &state).await?;
    Ok(state)
}

impl ModuleRegistry {
    /// `built_in` are the host's own parts: no key, no entitlement and no
    /// missing capability switches one off, and it has no stored row. Only
    /// the host says so, by the list it puts a part in; a manifest cannot.
    /// `clock` and `id_gen` stamp the event-log rows that boot reconciliation
    /// writes (as the system actor).
    #[allow(clippy::too_many_arguments)]
    pub async fn build(
        built_in: Vec<Box<dyn Module>>,
        modules: Vec<Box<dyn Module>>,
        pool: SqlitePool,
        settings_registry: &mut Registry,
        commands: &mut Commands,
        caps: &Capabilities,
        clock: Arc<dyn Clock>,
        id_gen: Arc<dyn IdGen>,
        bus: Bus,
    ) -> anyhow::Result<ModuleRegistry> {
        Self::build_gated(
            built_in,
            modules,
            pool,
            settings_registry,
            commands,
            caps,
            clock,
            id_gen,
            bus,
            Arc::new(Ungated),
        )
        .await
    }

    /// [`ModuleRegistry::build`] behind an entitlement gate.
    #[allow(clippy::too_many_arguments)]
    pub async fn build_gated(
        built_in: Vec<Box<dyn Module>>,
        modules: Vec<Box<dyn Module>>,
        pool: SqlitePool,
        settings_registry: &mut Registry,
        commands: &mut Commands,
        caps: &Capabilities,
        clock: Arc<dyn Clock>,
        id_gen: Arc<dyn IdGen>,
        bus: Bus,
        gate: Arc<dyn Entitlements>,
    ) -> anyhow::Result<ModuleRegistry> {
        // Phase 1: parse and validate everything before touching the db.
        struct Collected {
            built_in: bool,
            manifest: Manifest,
            builder: ModuleBuilder,
        }
        let mut collected: Vec<Collected> = Vec::new();
        let mut ids = HashSet::new();
        let mut claimed = HashMap::new();
        let mut routes = HashSet::new();
        let parts = built_in.iter().map(|m| (true, m));
        let parts = parts.chain(modules.iter().map(|m| (false, m)));
        for (index, (built_in, module)) in parts.enumerate() {
            let raw = module.manifest();
            let manifest: Manifest = toml::from_str(raw).with_context(|| {
                let id_line = raw
                    .lines()
                    .map(str::trim)
                    .find(|l| l.starts_with("id"))
                    .unwrap_or("no id line");
                format!("parsing manifest of module #{index} ({id_line})")
            })?;
            if !is_identifier(&manifest.id) {
                bail!(
                    "invalid module id {:?}: must match ^[a-z][a-z0-9_]*$",
                    manifest.id
                );
            }
            // `lib_` is the prefix of a site's pieces (UI primitives stage 5c).
            if manifest.id == "lib" {
                bail!("module id lib is reserved for a site's pieces");
            }
            if !ids.insert(manifest.id.clone()) {
                bail!("duplicate module id: {}", manifest.id);
            }
            let mut builder = ModuleBuilder {
                module: manifest.id.clone(),
                entities: Vec::new(),
                settings: Vec::new(),
                commands: Vec::new(),
                store_commands: Vec::new(),
                setup: Vec::new(),
                db_commands: Vec::new(),
                waiting: Vec::new(),
                readiness: Vec::new(),
                addresses: Vec::new(),
                templates: Vec::new(),
                sitemaps: Vec::new(),
                mounts: Vec::new(),
                jobs: Vec::new(),
                subscriptions: Vec::new(),
                blocks: Vec::new(),
                sources: Vec::new(),
                named_reads: Vec::new(),
                once: Vec::new(),
                limits: Arc::default(),
            };
            module.register(&mut builder);
            check_pages(&builder, &mut claimed)?;
            for a in &builder.addresses {
                let (path, key) = (a.path, (a.method, a.path));
                ensure!(routes.insert(key), "{path} is declared twice");
                ensure!(a.who.names_a_right(), "{path} names no right");
                let stands = a.page_stands();
                ensure!(
                    stands.is_ok(),
                    "{path}: {}",
                    stands.err().unwrap_or_default()
                );
            }
            for b in &builder.blocks {
                let templates = &builder.templates;
                let names: Vec<&str> = builder.sources.iter().map(|s| s.name).collect();
                crate::site::blocks::check_module_block(&manifest.id, b, templates, &names)?;
            }
            for def in &builder.entities {
                crate::definition::ensure_schema(&manifest.id, &def.type_, &def.schema)?;
            }
            for setup in crate::side_table::hand_out(&builder.setup, &mut builder.entities)? {
                crate::reserved::check_module_ddl(&manifest.id, &setup.sql())
                    .map_err(|e| anyhow::anyhow!(e))?;
                if let crate::side_table::Setup::Table(table) = setup {
                    table.attach(&mut builder.entities)?;
                }
            }
            for s in &builder.settings {
                let (id, g) = (manifest.id.as_str(), s.group);
                let ok = crate::site_facts::group_is_of(id, g);
                ensure!(ok, "{id}: settings group {g} is not named for its module");
            }
            for b in take(&mut builder.blocks) {
                crate::site::blocks::register_module_block(&manifest.id, b)?;
            }
            for s in take(&mut builder.sources) {
                crate::site::source::register(&manifest.id, s)?;
            }
            for d in builder.entities.iter().filter(|d| d.is_intake()) {
                crate::site::action::register_intake(&d.type_, &d.label, &d.intake_fields);
            }
            collected.push(Collected {
                built_in,
                manifest,
                builder,
            });
        }
        // Every source of this build reads a record that holds no personal data.
        let owners: Vec<&str> = collected.iter().map(|c| c.manifest.id.as_str()).collect();
        let defs: Vec<&EntityDef> = collected.iter().flat_map(|c| &c.builder.entities).collect();
        crate::site::source::check_records(&owners, &defs)?;
        // Every block is registered now: the page schema lists them all.
        for c in &mut collected {
            for def in c.builder.entities.iter_mut().filter(|d| d.type_ == "page") {
                crate::site::page::refresh_catalogue(&mut def.schema);
            }
        }
        let mut tables: HashMap<String, String> = HashMap::new();
        let mut types: HashMap<String, String> = HashMap::new();
        let kernel = kernel_tables();
        for c in &collected {
            for def in &c.builder.entities {
                // A built-in part (`site`) may have its entity tables
                // pre-created by a migration (for their unique indexes); a
                // module mapping onto a kernel table would silently share it.
                let on_kernel = kernel.contains(&def.table) && !c.built_in;
                if RESERVED_TABLES.contains(&def.table.as_str()) || on_kernel {
                    bail!(
                        "entity {}.{} maps to reserved table name {}",
                        def.module,
                        def.type_,
                        def.table
                    );
                }
                let who = format!("{}.{}", def.module, def.type_);
                if let Some(prev) = tables.insert(def.table.clone(), who.clone()) {
                    bail!("duplicate table name {}: {prev} and {who}", def.table);
                }
                // Commands are named `<type>.create`, so types are global.
                if let Some(prev) = types.insert(def.type_.clone(), who.clone()) {
                    bail!("duplicate entity type {}: {prev} and {who}", def.type_);
                }
            }
        }

        PUBLIC_PREFIXES.write().expect("prefix lock").extend(
            claimed
                .into_keys()
                .filter(|word| {
                    let mut all = collected.iter().map(|c| &c.builder);
                    all.any(|b| {
                        b.mounts.iter().any(|m| m.prefix == *word)
                            || b.addresses.iter().any(|a| a.takes(word))
                    })
                })
                .map(str::to_owned),
        );
        resolve_refs(
            &mut collected
                .iter_mut()
                .map(|c| &mut c.builder)
                .collect::<Vec<_>>(),
        )?;
        resolve_public(
            &mut collected
                .iter_mut()
                .map(|c| &mut c.builder)
                .collect::<Vec<_>>(),
        )?;

        // Phase 2: tables and enablement.
        let store = EntityStore::new(pool.clone(), bus);
        let cache: Cache = Arc::new(RwLock::new(HashMap::new()));
        // Weak: the gate keeps modules' `Db` (its check of a sale), a `Db` keeps
        // this. A gate that is gone is locked.
        let (switches, held) = (cache.clone(), Arc::downgrade(&gate));
        let answers = move |id: &str, shown: bool| {
            let no = |e: Entitled| matches!(e, Entitled::No { .. });
            let locked = || {
                held.upgrade()
                    .is_none_or(|g| no(g.entitled(&module_feature(id))))
            };
            on(&switches, id) || shown && !locked()
        };
        let listed = |c: &Collected| {
            let shown = c.manifest.reads.clone();
            (c.manifest.id.clone(), shown, c.builder.sitemaps.clone())
        };
        let kernel = crate::kernel_reads::KernelReads {
            sitemaps: collected.iter().map(listed).collect(),
            pool: pool.clone(),
            prices: gate.config_prices(),
            clock: clock.clone(),
            sold: collected
                .iter()
                .filter(|c| !c.built_in)
                .map(|c| format!("feature:{}", module_feature(&c.manifest.id)))
                .collect(),
        };
        let brought = collected.iter_mut().map(|c| {
            let b = &mut c.builder;
            let groups = b.settings.iter().map(|s| s.group).collect();
            let own = (
                take(&mut b.entities),
                crate::side_table::tables(&b.setup),
                groups,
            );
            (&c.manifest, take(&mut b.named_reads), own)
        });
        let reads = crate::named_read::Reads::new(brought, Box::new(kernel), answers)?;
        let mut infos: Vec<ModuleInfo> = Vec::new();
        let mut owner = crate::owner_work::Declared::default();
        let mut ready: Vec<Box<dyn ErasedCommand>> = Vec::new();
        let boot = Ctx {
            lang: None,
            actor: Actor::system(),
            clock: clock.clone(),
            ids: id_gen,
            cause: None,
        };
        crate::entitlement::settle_marks(&pool).await?;
        gate.refresh().await?;
        // First, for the modules' setup writes records and their triggers name this table.
        crate::shape_stamp::ensure(&pool, std::iter::empty()).await?;
        for c in collected {
            let Collected {
                built_in,
                manifest,
                mut builder,
            } = c;
            // Nothing stands before a built-in part's command or inbox.
            let guarded = |inner: Box<dyn ErasedCommand>| -> Box<dyn ErasedCommand> {
                if built_in {
                    return inner;
                }
                Box::new(Guarded {
                    module: manifest.id.clone(),
                    cache: cache.clone(),
                    gate: gate.clone(),
                    inner,
                })
            };
            let mine = reads.own(&manifest.id);
            let first = ready.len();
            for def in &mine.0 {
                store.ensure_table(def).await?;
                let crud = crud_commands(def.clone(), store.clone());
                ready.extend(crud.into_iter().map(guarded));
            }
            for setup in &builder.setup {
                let said = || format!("module {} setup DDL", manifest.id);
                setup.apply(&pool).await.with_context(said)?;
            }
            let db = Db::new(
                pool.clone(),
                store.clone(),
                manifest.id.clone(),
                mine.clone(),
                caps.clone(),
                reads.clone(),
            );
            let mut inbox: Vec<Arc<dyn InboxSource>> = Vec::new();
            for build in builder.waiting {
                let (decisions, said) = build(db.clone()).into_parts();
                match decisions {
                    Some(inner) if built_in => inbox.push(inner),
                    Some(inner) => inbox.push(Arc::new(EnabledOnly {
                        module: manifest.id.clone(),
                        cache: cache.clone(),
                        inner,
                    })),
                    None => {}
                }
                if let Some(said) = said {
                    owner.add_counts(&manifest.id, said)?;
                }
            }
            for build in builder.readiness {
                owner.add_readiness(&manifest.id, build(db.clone()))?;
            }
            let with_db = builder.db_commands.into_iter();
            ready.extend(with_db.map(|build| guarded(build(db.clone()))));
            for f in &builder.store_commands {
                ready.extend(f(&store, &mine.0).into_iter().map(guarded));
            }
            ready.extend(builder.commands.into_iter().map(guarded));
            let types: Vec<&str> = mine.0.iter().map(|e| e.type_.as_str()).collect();
            let rights: Vec<&str> = ready[first..].iter().map(|c| c.permission()).collect();
            crate::ready_roles::check(&manifest.id, &manifest.roles, &types, &rights)?;
            for name in builder.once.iter().flatten() {
                let mut mine = ready[first..].iter().filter(|c| c.name() == *name);
                let locked = mine.any(|c| c.callers() == Caller::JOBS);
                ensure!(locked, "{}: {name}: not a job's command", manifest.id);
            }
            crate::module_db::commanded(&mine, &clock, &ready[first..]);
            let mut settings = Vec::new();
            for s in builder.settings {
                (s.register)(settings_registry);
                let (cache, id) = (cache.clone(), manifest.id.clone());
                settings_registry.owned(move || on(&cache, &id));
                settings.push(s.info);
            }

            let state = if built_in {
                // No row is read or written, not even one an older release left.
                (true, None)
            } else {
                // IMMEDIATE: read, decide and write (with its event) under one lock.
                let mut tx = crate::db::begin_write_in(&pool).await?;
                let entitled = gate.entitled(&module_feature(&manifest.id));
                let state = settle(&mut tx, &boot, None, &manifest, caps, &entitled, false).await?;
                tx.commit().await?;
                state
            };
            cache
                .write()
                .expect("module cache lock")
                .insert(manifest.id.clone(), state);
            for a in &mut builder.addresses {
                a.own = (mine.clone(), Some((reads.clone(), manifest.id.clone())));
                a.db = Some(db.clone().quiet_only());
            }
            infos.push(ModuleInfo {
                manifest,
                built_in,
                entities: mine.0.clone(),
                settings,
                addresses: builder.addresses,
                templates: builder.templates,
                sitemaps: builder.sitemaps,
                mounts: builder.mounts,
                jobs: builder.jobs,
                subscriptions: builder.subscriptions,
                once: builder.once,
                inbox,
            });
        }

        owner.share_readiness(infos.iter().map(|m| (&m.manifest.id, &m.manifest.reads)))?;
        let records = infos.iter().flat_map(|m| m.entities.iter());
        crate::shape_stamp::ensure(&pool, records.clone()).await?;
        // Every table exists now: a retention condition must compile against them.
        for def in records.filter(|d| d.retention_where.is_some()) {
            let (module, kind) = (&def.module, &def.type_);
            ensure!(
                def.retention_days.is_some(),
                "entity {module}.{kind}: RETENTION_WHERE needs RETENTION_DAYS"
            );
            let sql = format!("EXPLAIN {}", crate::retention::candidates_sql(def));
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .bind("")
                .fetch_all(&pool)
                .await
                .with_context(|| {
                    format!(
                        "entity {}.{}: RETENTION_WHERE is not valid SQL",
                        def.module, def.type_
                    )
                })?;
        }

        let registry = ModuleRegistry {
            inner: Arc::new(Inner {
                pool,
                modules: infos,
                owner,
                reads,
                cache,
                caps: caps.clone(),
                gate,
            }),
        };
        // A kept place that stays empty is a group nobody owns and nobody closes.
        if let Some(group) = settings_registry.unfilled() {
            bail!("settings group {group:?}: its place is kept and no part declares it");
        }
        for command in ready {
            commands.register_erased(command);
        }
        commands.register(SetEnabled {
            registry: registry.clone(),
        });

        Ok(registry)
    }

    /// The host's own parts, then the modules.
    pub(crate) fn parts(&self) -> std::slice::Iter<'_, ModuleInfo> {
        self.inner.modules.iter()
    }

    /// The three ready roles with what the modules of this build, switched
    /// on or off, give each.
    pub fn ready_roles(&self) -> std::collections::BTreeMap<&'static str, BTreeSet<String>> {
        crate::ready_roles::all(self.parts().map(|m| &m.manifest.roles))
    }

    /// Whether `id` is a built-in part: always on, and never for a person, a
    /// pack or a price to switch.
    pub fn is_built_in(&self, id: &str) -> bool {
        let mut m = self.parts();
        m.any(|m| m.built_in && m.manifest.id == id)
    }

    /// The module `id`, which has a switch.
    fn switched(&self, id: &str) -> Result<&ModuleInfo, CommandError> {
        let mut m = self.parts();
        m.find(|m| !m.built_in && m.manifest.id == id)
            .ok_or(CommandError::ModuleUnknown)
    }

    /// The named reads declared, for the dashboard and a tool of the host.
    pub fn screen_reads(&self) -> &crate::named_read::Reads {
        &self.inner.reads
    }

    /// The kernel is no module: no switch turns its reads off.
    pub fn is_enabled(&self, id: &str) -> bool {
        id == crate::named_read::KERNEL || on(&self.inner.cache, id)
    }

    /// Whether `id` is off because the site is not entitled to it. An
    /// owner's own switch is not this.
    fn locked(&self, id: &str) -> bool {
        let entitled = self.inner.gate.entitled(&module_feature(id));
        !self.is_enabled(id) && matches!(entitled, Entitled::No { .. })
    }

    /// Whether `id`'s rows are not the owner's to read: it is locked and the
    /// site was never given it. Every owner-facing read of module tables (the
    /// data browser, its query box and export, the site export, the
    /// assistant's views) asks this.
    pub fn withholds_rows(&self, id: &str) -> bool {
        self.locked(id) && !self.inner.gate.ever_held(&module_feature(id))
    }

    /// Whether `id` is locked and its rows are still the owner's: what it was
    /// given, or held at the upgrade, stays open to read.
    pub fn open_to_read(&self, id: &str) -> bool {
        self.locked(id) && self.inner.gate.ever_held(&module_feature(id))
    }

    /// The name prefixes of those modules' tables (ADR 0022).
    pub fn withheld_tables(&self) -> Vec<String> {
        let ids = self.parts().map(|m| &m.manifest.id);
        let ids = ids.filter(|id| self.withholds_rows(id));
        ids.map(|id| format!("{id}_")).collect()
    }

    /// The label of the first locked module whose rows `id`'s pages show.
    pub(crate) fn locked_read(&self, id: &str) -> Option<&str> {
        let reads = &self.parts().find(|m| m.manifest.id == id)?.manifest.reads;
        let read = reads.iter().find(|r| self.locked(r))?;
        let module = self.parts().find(|m| m.manifest.id == *read);
        Some(module.map_or(read.as_str(), |m| m.manifest.label.as_str()))
    }

    /// Whether `id` or anything its pages show is locked: what no menu may
    /// lead to.
    pub fn withheld(&self, id: &str) -> bool {
        self.locked(id) || self.locked_read(id).is_some()
    }

    /// Whether the public may see `id`'s content. Every public read of a
    /// module (page, block, bound data, sitemap) asks this and nothing else.
    pub fn shows(&self, id: &str) -> bool {
        self.is_enabled(id) && self.locked_read(id).is_none()
    }

    pub fn entity(&self, type_: &str) -> Option<Arc<EntityDef>> {
        self.parts()
            .flat_map(|m| m.entities.iter())
            .find(|d| d.type_ == type_)
            .cloned()
    }

    /// Every record type with a field an agent may read (`x-agent`), and so
    /// with the generated `<type>.read` and `<type>.find`.
    pub fn agent_readable(&self) -> Vec<Arc<EntityDef>> {
        self.parts()
            .flat_map(|m| m.entities.iter())
            .filter(|d| !d.agent_fields().is_empty())
            .cloned()
            .collect()
    }

    /// Every record type the assistant may propose changes to
    /// (`Entity::AGENT_PROPOSES`).
    pub fn agent_proposed(&self) -> Vec<Arc<EntityDef>> {
        self.parts()
            .flat_map(|m| m.entities.iter())
            .filter(|d| d.agent_proposes)
            .cloned()
            .collect()
    }

    /// Every entity with a retention rule, enabled or not: a disabled
    /// module's personal data still ages out (H0-4).
    pub fn retained_entities(&self) -> Vec<Arc<EntityDef>> {
        self.parts()
            .flat_map(|m| m.entities.iter())
            .filter(|d| d.retention_days.is_some())
            .cloned()
            .collect()
    }

    /// `<type>:intake` for every intake entity of an enabled module: the
    /// permissions an anonymous visitor gets.
    pub fn intake_perms(&self) -> Vec<String> {
        let cache = self.inner.cache.read().expect("module cache lock");
        self.parts()
            .filter(|m| cache.get(&m.manifest.id).is_some_and(|(e, _)| *e))
            .flat_map(|m| m.entities.iter())
            .filter(|d| d.is_intake())
            .map(|d| format!("{}:intake", d.type_))
            .collect()
    }

    /// Every module's public pages as `(module, page)`, enabled or not: the
    /// server mounts them all and answers not-found while one is off.
    pub fn public_pages(&self) -> Vec<(String, PublicPage)> {
        let all = self.addresses().into_iter();
        all.filter_map(|(m, a)| a.page.map(|p| (m.to_owned(), p)))
            .collect()
    }

    /// Every module's addresses as `(module, address)`, enabled or not.
    pub fn addresses(&self) -> Vec<(&str, &Declared)> {
        let m = self.inner.modules.iter();
        m.flat_map(|m| m.addresses.iter().map(|a| (m.manifest.id.as_str(), a)))
            .collect()
    }

    /// Every module's app mounts as `(module, mount)`, enabled or not, like
    /// [`Self::public_pages`].
    pub fn app_mounts(&self) -> Vec<(String, AppMount)> {
        let m = self.parts();
        m.flat_map(|m| m.mounts.iter().map(|a| (m.manifest.id.clone(), *a)))
            .collect()
    }

    /// Every module's jobs as `(module, job)`, enabled or not, like
    /// [`Self::public_pages`].
    pub fn jobs(&self) -> Vec<(String, JobDecl)> {
        let m = self.parts();
        m.flat_map(|m| m.jobs.iter().map(|j| (m.manifest.id.clone(), *j)))
            .collect()
    }

    /// Every module's `[claim, finish]` pairs ([`ModuleBuilder::sends_once`]).
    pub fn sends_once(&self) -> Vec<[&'static str; 2]> {
        self.parts().flat_map(|m| m.once.iter().copied()).collect()
    }

    /// Every module's subscriptions as `(module, subscription)`, like
    /// [`Self::jobs`].
    pub fn subscriptions(&self) -> Vec<(String, SubscriptionDecl)> {
        let m = self.parts();
        m.flat_map(|m| m.subscriptions.iter().map(|s| (m.manifest.id.clone(), *s)))
            .collect()
    }

    /// Every module's inbox sources. Each returns nothing while its module
    /// is off, checked at every read: the inbox is built once at boot.
    pub fn inbox_sources(&self) -> Vec<Arc<dyn InboxSource>> {
        let m = self.parts();
        m.flat_map(|m| m.inbox.iter().cloned()).collect()
    }

    /// Refuses a waiting count whose right does not exist. A host calls this
    /// at start, after its last command is registered. A right exists when a
    /// command asks for it, or when it reads a kind of record some module
    /// declares.
    pub fn check_waiting_rights(&self, commands: &Commands) -> anyhow::Result<()> {
        let modules = self.parts();
        let records: Vec<String> = modules
            .flat_map(|m| m.entities.iter().map(|d| format!("{}:read", d.type_)))
            .collect();
        let exists = |right: &str| commands.asks(right) || records.iter().any(|r| r == right);
        let checked = self.inner.reads.checked(exists)?;
        self.inner.owner.check_rights(checked)
    }

    /// Every module's counts of waiting work, `(module id, counts)`, in module
    /// order, switched on or off: the caller asks only the ones it needs.
    pub fn waiting_counts(&self) -> Vec<(String, Arc<dyn crate::owner_work::WaitingCounts>)> {
        self.inner.owner.counts()
    }

    /// Every module that can say what it lacks, as [`Self::waiting_counts`].
    pub fn readiness(&self) -> Vec<(String, Arc<dyn crate::owner_work::Readiness>)> {
        self.inner.owner.readiness()
    }

    /// Every module's templates, `(name, source)`.
    pub fn templates(&self) -> Vec<(&'static str, &'static str)> {
        let m = self.parts();
        m.flat_map(|m| m.templates.iter().copied()).collect()
    }

    /// The sitemap functions of the modules the public may see.
    pub fn sitemaps(&self) -> Vec<Sitemap> {
        let on = self.parts().filter(|m| self.shows(&m.manifest.id));
        on.flat_map(|m| m.sitemaps.iter().copied()).collect()
    }

    /// `[{id, version, label, enabled, reason, entities, settings}]`, and
    /// `waits_for` on an enabled module whose pages show a locked one. A
    /// built-in part is here only for its records, so one without is not.
    pub fn list(&self) -> Value {
        // Read before the cache is locked: `locked_read` locks it itself.
        let waits: Vec<Option<&str>> = self
            .parts()
            .map(|m| self.locked_read(&m.manifest.id))
            .collect();
        let cache = self.inner.cache.read().expect("module cache lock");
        Value::Array(
            self.parts()
                .zip(waits)
                .filter(|(m, _)| !m.built_in || !m.entities.is_empty())
                .map(|(m, waits)| {
                    let (enabled, reason) =
                        cache.get(&m.manifest.id).cloned().unwrap_or((false, None));
                    let mut entry = json!({
                        "id": m.manifest.id,
                        "version": m.manifest.version,
                        "label": m.manifest.label,
                        "enabled": enabled,
                        "reason": reason,
                        "entities": m.entities.iter().map(|d| {
                            let mut e = d.definition().to_json();
                            e["label_plural"] = json!(d.label_plural);
                            e["title_field"] = json!(d.title_field);
                            e["agent_proposes"] = json!(d.agent_proposes);
                            e
                        }).collect::<Vec<_>>(),
                        "settings": m.settings,
                    });
                    if let Some(label) = waits.filter(|_| enabled) {
                        entry["waits_for"] = json!(label);
                    }
                    let feature = module_feature(&m.manifest.id);
                    if let Entitled::No { unit, .. } = self.inner.gate.entitled(&feature)
                        && !m.built_in
                    {
                        let mut locked = json!({
                            "feature": feature,
                            "unit": unit,
                            "trial_available": false,
                        });
                        if let Some(at) = self.inner.gate.ended_at(&feature) {
                            locked["ended_at"] = json!(at);
                        }
                        if self.inner.gate.ever_held(&feature) {
                            locked["readable"] = json!(true);
                        }
                        entry["locked"] = locked;
                    }
                    if let Some(until) = self.inner.gate.paid_until(&feature) {
                        entry["paid_until"] = json!(until);
                    }
                    if let Some((unit, expires)) = self.inner.gate.renewal(&feature) {
                        entry["renewable"] =
                            json!({"feature": feature, "unit": unit, "expires_at": expires});
                    }
                    entry
                })
                .collect(),
        )
    }

    async fn set_enabled(
        &self,
        ctx: &Ctx,
        module: &str,
        enabled: bool,
    ) -> Result<Value, CommandError> {
        let info = self.switched(module)?;
        if enabled
            && let Some(cap) = info
                .manifest
                .requires
                .iter()
                .find(|r| !self.inner.caps.has(r))
        {
            return Err(CommandError::CapabilityMissing(cap.clone()));
        }
        if enabled {
            self.inner.gate.refresh().await?;
            let feature = module_feature(module);
            if matches!(self.inner.gate.entitled(&feature), Entitled::No { .. }) {
                return Err(CommandError::EntitlementMissing(feature));
            }
        }
        let mut tx = crate::db::begin_write_in(&self.inner.pool)
            .await
            .map_err(anyhow::Error::from)?;
        let row = switch_row(&mut tx, module).await?;
        let state = (enabled, None);
        let command = Some("modules.set_enabled");
        write_switch(&mut tx, ctx, command, module, row, &state).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.remember(module, state);
        Ok(json!({"module": module, "enabled": enabled}))
    }

    /// The modules that have a switch.
    pub(crate) fn ids(&self) -> impl Iterator<Item = &str> {
        let m = self.parts().filter(|m| !m.built_in);
        m.map(|m| m.manifest.id.as_str())
    }

    pub(crate) fn label(&self, module: &str) -> Option<&str> {
        let mut m = self.parts();
        m.find(|m| m.manifest.id == module)
            .map(|m| m.manifest.label.as_str())
    }

    /// The capability `module` needs and this site lacks.
    pub(crate) fn missing_capability(&self, module: &str) -> Option<&str> {
        let m = self.parts().find(|m| m.manifest.id == module)?;
        let mut needs = m.manifest.requires.iter();
        needs.find(|r| !self.inner.caps.has(r)).map(String::as_str)
    }

    /// [`settle`] on the caller's transaction; after its commit, pass the
    /// state to [`ModuleRegistry::remember`].
    pub(crate) async fn settle_tx(
        &self,
        tx: &mut sqlx::SqliteConnection,
        ctx: &Ctx,
        command: &str,
        module: &str,
        entitled: &Entitled,
        turn_on: bool,
    ) -> Result<(bool, Option<String>), CommandError> {
        let m = &self.switched(module)?.manifest;
        let caps = &self.inner.caps;
        Ok(settle(tx, ctx, Some(command), m, caps, entitled, turn_on).await?)
    }

    pub(crate) fn remember(&self, module: &str, state: (bool, Option<String>)) {
        let mut cache = self.inner.cache.write().expect("module cache lock");
        cache.insert(module.to_owned(), state);
    }
}
