//! Modules: a module declares itself once (manifest + entities + settings +
//! commands); the registry turns that into tables, guarded commands and
//! settings groups, and tracks per-site enablement.

use crate::address::{Address, Declared};
use crate::auth::{Actor, ActorKind};
use crate::clock::Clock;
use crate::command::{Autonomy, Caller, Command, CommandError, Commands, ErasedCommand};
use crate::ctx::Ctx;
use crate::entity::{Entity, EntityDef, EntityStore, crud_commands};
use crate::eventlog::{self, NewEvent};
use crate::events::Bus;
use crate::ids::IdGen;
use crate::inbox_item::{InboxItem, InboxSource};
use crate::jobs::JobDecl;
use crate::module_db::Db;
use crate::public_page::{PublicPage, RESERVED, Sitemap, slug_ok};
use crate::settings::{Registry, SettingsGroup};
use crate::subscription::SubscriptionDecl;
use anyhow::{Context, bail, ensure};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::mem::take;
use std::sync::{Arc, RwLock};

/// Every compiled module's public prefix and app mount, enabled or not: no
/// owner's page may take one (ADR 0026, 0027).
static PUBLIC_PREFIXES: RwLock<BTreeSet<String>> = RwLock::new(BTreeSet::new());

pub fn is_public_prefix(slug: &str) -> bool {
    PUBLIC_PREFIXES.read().expect("prefix lock").contains(slug)
}

/// Tables owned by the kernel; an entity may never map onto them.
const RESERVED_TABLES: &[&str] = &[
    "users",
    "roles",
    "user_roles",
    "sessions",
    "setup_link",
    "settings",
    "revisions",
    "audit",
    "event_log",
    "record_shape",
    "site_modules",
    "site_entitlement",
    "changeset",
    "document",
    "document_version",
    "document_pin",
    "agent_message",
    "subscription_bookmark",
    "_sqlx_migrations",
];

pub use crate::capability::Capabilities;
use crate::manifest::is_identifier;
pub use crate::manifest::{AppMount, Manifest};

/// `<id>_` for every module in `modules`: the table namespaces they own
/// (ADR 0022), which no kernel migration may create a table under.
pub fn table_prefixes(modules: &[Box<dyn Module>]) -> anyhow::Result<Vec<String>> {
    modules
        .iter()
        .map(|m| {
            let manifest: Manifest = toml::from_str(m.manifest())?;
            Ok(format!("{}_", manifest.id))
        })
        .collect()
}

/// Every table the kernel's migrations create; no entity may map onto one.
fn kernel_tables() -> HashSet<String> {
    crate::db::MIGRATOR
        .iter()
        .flat_map(|m| crate::reserved::tables_created_by(m.sql.as_str()))
        .map(|t| t.to_ascii_lowercase())
        .collect()
}

pub trait Module: Send + Sync {
    /// `include_str!("../module.toml")`.
    fn manifest(&self) -> &'static str;
    /// Declare entities, settings and commands.
    fn register(&self, m: &mut ModuleBuilder);
}

struct SettingsDecl {
    info: Value,
    register: fn(&mut Registry),
}

type DbCommand = Box<dyn FnOnce(Db) -> Box<dyn ErasedCommand> + Send>;
type DbWaits = Box<dyn FnOnce(Db) -> crate::owner_work::Waits + Send>;
type DbReadiness = Box<dyn FnOnce(Db) -> Arc<dyn crate::owner_work::Readiness> + Send>;

pub struct ModuleBuilder {
    module: String,
    addresses: Vec<Declared>,
    entities: Vec<EntityDef>,
    settings: Vec<SettingsDecl>,
    commands: Vec<Box<dyn ErasedCommand>>,
    store_commands: Vec<StoreCommands>,
    setup: Vec<crate::side_table::Setup>,
    db_commands: Vec<DbCommand>,
    waiting: Vec<DbWaits>,
    readiness: Vec<DbReadiness>,
    pages: Vec<PublicPage>,
    templates: Vec<(&'static str, &'static str)>,
    sitemaps: Vec<Sitemap>,
    mounts: Vec<AppMount>,
    jobs: Vec<JobDecl>,
    subscriptions: Vec<SubscriptionDecl>,
    blocks: Vec<crate::site::ModuleBlock>,
    sources: Vec<crate::site::source::SourceDecl>,
    named_reads: Vec<crate::named_read::NamedRead>,
    once: Vec<[&'static str; 2]>,
}

/// Builds commands once the entity store exists (they need to write entities).
pub type StoreCommands = fn(&EntityStore, &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>>;

impl ModuleBuilder {
    pub fn entity<E: Entity>(&mut self) {
        self.entities.push(EntityDef::of::<E>(&self.module));
    }

    pub fn settings<G: SettingsGroup>(&mut self) {
        self.settings.push(SettingsDecl {
            info: json!({
                "group": G::GROUP,
                "label": G::LABEL,
                "schema": serde_json::to_value(schemars::schema_for!(G)).expect("schema serializes"),
            }),
            register: |r| r.register::<G>(),
        });
    }

    /// at most once: between a module's claim and its finish the server calls the provider one time
    /// and never repeats it. A send cut short or without a clear answer is told as unclear.
    /// Both are its own job-only commands; what they say is in `server/send_once.rs`.
    pub fn sends_once(&mut self, claim: &'static str, finish: &'static str) {
        self.once.push([claim, finish]);
    }

    /// Commands that read and write this module's entities through the store.
    pub fn store_commands(&mut self, f: StoreCommands) {
        self.store_commands.push(f);
    }

    pub fn command<C: Command + 'static>(&mut self, cmd: C) {
        self.commands.push(Box::new(cmd));
    }

    /// A command that reads and writes through the module's [`Db`] handle,
    /// built once at boot: `m.command_with(|db| Convert { db })`.
    pub fn command_with<C, F>(&mut self, build: F)
    where
        C: Command + 'static,
        F: FnOnce(Db) -> C + Send + 'static,
    {
        self.db_commands.push(Box::new(move |db| {
            Box::new(build(db)) as Box<dyn ErasedCommand>
        }));
    }

    /// What waits for a person here, through one door: the decisions the
    /// inbox lists and the counts the owner's brief reads
    /// ([`crate::owner_work::Waits`]), built once at boot with the module's
    /// [`Db`]: `m.waiting(|db| Waits::counts(Tasks { db }))`. Decisions read
    /// nothing while the module is off; counts are said once per module.
    pub fn waiting<F>(&mut self, build: F)
    where
        F: FnOnce(Db) -> crate::owner_work::Waits + Send + 'static,
    {
        self.waiting.push(Box::new(build));
    }

    /// What the module still lacks before its public pages open, built once at
    /// boot with the module's [`Db`]: `m.readiness(|db| Shop { db })`. Asked
    /// while the module is off too, since a sale comes first; said once.
    pub fn readiness<F, R>(&mut self, build: F)
    where
        F: FnOnce(Db) -> R + Send + 'static,
        R: crate::owner_work::Readiness + 'static,
    {
        self.readiness.push(Box::new(move |db| Arc::new(build(db))));
    }

    /// What another module may read of this one, by name.
    pub fn named_read(&mut self, read: crate::named_read::NamedRead) {
        self.named_reads.push(read);
    }

    /// Idempotent DDL for the module's own side tables (e.g. an FTS5 index
    /// and the triggers that keep it in step with an entity table), or a
    /// [`SideTable`](crate::side_table::SideTable) declared, run at
    /// every boot after the module's entity tables exist. Every object must
    /// be named `<module>_...` and created `IF NOT EXISTS`; see
    /// [`crate::reserved::check_module_ddl`]. A violation stops the boot.
    pub fn setup(&mut self, setup: impl Into<crate::side_table::Setup>) {
        self.setup.push(setup.into());
    }

    /// A page on the public site (ADR 0026); checked at boot.
    pub fn public_page(&mut self, page: PublicPage) {
        self.pages.push(page);
    }

    /// An address the module answers ([`crate::address`]).
    pub fn address<A: Address>(&mut self, address: A) {
        self.addresses.push(Declared::of(Arc::new(address)));
    }

    /// A place for a built browser app (ADR 0027); checked at boot.
    pub fn app_mount(&mut self, mount: AppMount) {
        self.mounts.push(mount);
    }

    /// A job: a command run on a schedule, as the system actor.
    pub fn job(&mut self, job: JobDecl) {
        self.jobs.push(job);
    }

    /// A subscription: a command run when an event is committed, now or
    /// after a delay, as a job holding the declared permissions.
    pub fn on(&mut self, subscription: SubscriptionDecl) {
        self.subscriptions.push(subscription);
    }

    /// `(name, source)`; every name starts `<module id>/`.
    pub fn templates(&mut self, templates: &[(&'static str, &'static str)]) {
        self.templates.extend_from_slice(templates);
    }

    /// Wording for the module's public pages, `key → [fa, ar, en]`, keys
    /// `<module id>.<name>`; read by the theme's `t()`.
    pub fn wording(&mut self, entries: crate::wording::Entries) {
        crate::wording::register(entries);
    }

    /// Addresses for the sitemap while the module is enabled.
    pub fn sitemap(&mut self, f: Sitemap) {
        self.sitemaps.push(f);
    }

    /// A page section the owner can place on any page; checked at boot. The
    /// type starts with `<module id>_` and its templates come from `templates`.
    pub fn block(&mut self, b: crate::site::ModuleBlock) {
        self.blocks.push(b);
    }

    /// A public read a page block may show; checked at boot (name
    /// `<module id>.<name>`, a record that holds no personal data).
    pub fn source(&mut self, s: crate::site::source::SourceDecl) {
        self.sources.push(s);
    }
}

/// The boot checks on a module's public pages and app mounts (ADR 0026, 0027).
fn check_pages(b: &ModuleBuilder, claimed: &mut HashMap<&str, String>) -> anyhow::Result<()> {
    let id = &b.module;
    for (name, _) in &b.templates {
        let mine = name.starts_with(&format!("{id}/"));
        ensure!(mine, "module {id}: template {name} not under {id}/");
    }
    for p in &b.pages {
        let (path, template) = (p.path, p.template);
        let prefix = path.trim_start_matches('/').split('/').next().unwrap_or("");
        let ok = path.starts_with('/') && slug_ok(prefix) && !RESERVED.contains(&prefix);
        ensure!(ok, "module {id}: page {path}: reserved or bad address");
        if let Some(other) = claimed.insert(prefix, id.clone()).filter(|o| o != id) {
            bail!("module {id}: /{prefix} is already claimed by module {other}");
        }
        let has = b.templates.iter().any(|(n, _)| *n == template);
        ensure!(has, "module {id}: page {path} has no template {template}");
        crate::site::action::check_page_intake(id, path, p.intake, &b.entities)?;
    }
    for &AppMount { prefix } in &b.mounts {
        let ok = slug_ok(prefix) && !RESERVED.contains(&prefix);
        ensure!(ok, "module {id}: app /{prefix}: reserved or bad address");
        // Unlike pages, a mount shares its segment with nothing.
        if let Some(other) = claimed.insert(prefix, id.clone()) {
            bail!("module {id}: /{prefix} is already claimed by module {other}");
        }
    }
    Ok(())
}

/// Points every `x-ref` field at its target table and records, on each
/// target, who points at it. An unknown target type or a field name that
/// is not an identifier stops the boot.
fn resolve_refs(builders: &mut [&mut ModuleBuilder]) -> anyhow::Result<()> {
    let tables: HashMap<String, String> = builders
        .iter()
        .flat_map(|b| b.entities.iter())
        .map(|d| (d.type_.clone(), d.table.clone()))
        .collect();
    let mut backrefs: Vec<(String, crate::entity::Backref)> = Vec::new();
    for b in builders.iter_mut() {
        for def in &mut b.entities {
            for r in &mut def.refs {
                if !is_identifier(&r.field) {
                    bail!(
                        "entity {}.{}: x-ref field {:?} must match ^[a-z][a-z0-9_]*$",
                        def.module,
                        def.type_,
                        r.field
                    );
                }
                let Some(table) = tables.get(&r.target) else {
                    bail!(
                        "entity {}.{}: field {} refers to unknown entity type {:?}",
                        def.module,
                        def.type_,
                        r.field,
                        r.target
                    );
                };
                r.target_table = table.clone();
                backrefs.push((
                    r.target.clone(),
                    crate::entity::Backref {
                        type_: def.type_.clone(),
                        table: def.table.clone(),
                        field: r.field.clone(),
                    },
                ));
            }
        }
    }
    for (target, backref) in backrefs {
        for b in builders.iter_mut() {
            for def in &mut b.entities {
                if def.type_ == target {
                    def.referenced_by.push(backref.clone());
                }
            }
        }
    }
    Ok(())
}

/// What the gate says of one feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entitled {
    /// Not sold on this site: the switch alone decides.
    Free,
    Yes,
    /// Locked. `unit` is its price-list unit; `expired` says it was held before.
    No {
        unit: String,
        expired: bool,
    },
}

/// The entitlement port, asked by feature key ([`crate::entitlement`]). A
/// module (`module:<id>`) that is not entitled is a module that is off, so
/// every surface that asks the switch is covered. A finer feature is asked
/// by the command that creates the work, never by the one that approves it.
#[async_trait]
pub trait Entitlements: Send + Sync {
    /// Whether the site was ever given `feature`: a row of it exists, ended
    /// and revoked ones included.
    fn ever_held(&self, _feature: &str) -> bool {
        false
    }

    fn entitled(&self, feature: &str) -> Entitled;
    /// When a feature's period ran out, by the clock; `None` for one never
    /// given, still running, or taken back by the operator.
    fn ended_at(&self, _feature: &str) -> Option<String> {
        None
    }
    /// The end of the period of `feature` the site holds now; `None` when it
    /// holds none, or the hold has no end.
    fn paid_until(&self, _feature: &str) -> Option<String> {
        None
    }
    /// `(unit, end)` of a held feature whose next period may be paid now.
    fn renewal(&self, _feature: &str) -> Option<(String, String)> {
        None
    }
    /// Reads what [`Entitlements::entitled`] answers from.
    async fn refresh(&self) -> anyhow::Result<()> {
        Ok(())
    }
}

/// No gate: every feature is free.
struct Ungated;

#[async_trait]
impl Entitlements for Ungated {
    fn entitled(&self, _feature: &str) -> Entitled {
        Entitled::Free
    }
}

/// Checks every [`Entity::PUBLIC`] rule and writes it as SQL. Runs after
/// [`resolve_refs`]: a rule may lead through a reference to another type's.
///
/// [`Entity::PUBLIC`]: crate::entity::Entity::PUBLIC
fn resolve_public(builders: &mut [&mut ModuleBuilder]) -> anyhow::Result<()> {
    let defs: HashMap<String, &EntityDef> = builders
        .iter()
        .flat_map(|b| b.entities.iter())
        .map(|d| (d.type_.clone(), d))
        .collect();
    let mut sql: HashMap<String, String> = HashMap::new();
    for def in defs.values() {
        if def.public.is_some() {
            let condition = public_sql(def, "{row}", &defs, &mut Vec::new())
                .with_context(|| format!("entity {}.{}: public rule", def.module, def.type_))?;
            sql.insert(def.type_.clone(), condition);
        }
    }
    for b in builders.iter_mut() {
        for def in &mut b.entities {
            def.public_sql = sql.remove(&def.type_);
        }
    }
    Ok(())
}

/// The condition for the row `row` of `def`. `path` holds the types already
/// passed through, to refuse a rule that leads back to itself.
fn public_sql(
    def: &EntityDef,
    row: &str,
    defs: &HashMap<String, &EntityDef>,
    path: &mut Vec<String>,
) -> anyhow::Result<String> {
    let Some(rule) = def.public else {
        bail!("type {:?} declares none", def.type_);
    };
    ensure!(
        !def.is_intake() && def.retention_days.is_none(),
        "type {:?} holds personal data",
        def.type_
    );
    ensure!(
        !path.contains(&def.type_),
        "type {:?} leads back to itself",
        def.type_
    );
    let properties = &def.schema["properties"];
    ensure!(!rule.fields.is_empty(), "no public field is named");
    for field in rule.fields {
        ensure!(properties.get(field).is_some(), "{field:?} is not a field");
    }
    // `flag` and each reference field are plain identifiers, checked here
    // and in `resolve_refs`; the tables are built from identifiers too.
    let flag = match rule.flag {
        None => "1".to_owned(),
        Some(flag) => {
            ensure!(
                is_identifier(flag) && properties[flag]["type"] == "boolean",
                "{flag:?} is not a true/false field"
            );
            format!("json_type({row}.data, '$.\"{flag}\"') IS 'true'")
        }
    };
    let mut sql = format!("CASE WHEN json_valid({row}.data) THEN {flag}");
    path.push(def.type_.clone());
    for field in rule.through {
        let Some(reference) = def.refs.iter().find(|r| r.field == *field) else {
            bail!("{field:?} is not a reference field");
        };
        let target = defs
            .get(&reference.target)
            .context("reference to an unknown type")?;
        let alias = format!("public_{}", path.len());
        let inner = public_sql(target, &alias, defs, path)?;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM {} AS {alias} \
             WHERE {alias}.id = json_extract({row}.data, '$.\"{field}\"') AND {inner})",
            reference.target_table
        ));
    }
    path.pop();
    sql.push_str(" ELSE 0 END");
    Ok(sql)
}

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
    pages: Vec<PublicPage>,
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

/// The feature key of a whole module.
pub(crate) fn module_feature(id: &str) -> String {
    format!("module:{id}")
}

/// The feature keys of `modules`: what a gate over them can be asked, and so
/// what may be sold. A built-in part is not among them.
pub fn module_features(modules: &[Box<dyn Module>]) -> anyhow::Result<BTreeSet<String>> {
    let mut keys = BTreeSet::new();
    for m in modules {
        let manifest: Manifest = toml::from_str(m.manifest())?;
        keys.insert(module_feature(&manifest.id));
    }
    Ok(keys)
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
                pages: Vec::new(),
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
            };
            module.register(&mut builder);
            check_pages(&builder, &mut claimed)?;
            let pages = builder.pages.iter().map(|p| p.path);
            for path in pages.chain(builder.addresses.iter().map(|a| a.path)) {
                ensure!(routes.insert(path), "{path} is declared twice");
            }
            for a in &builder.addresses {
                ensure!(a.who.names_a_right(), "{} names no right", a.path);
            }
            for b in &builder.blocks {
                let (templates, sources) = (&builder.templates, &builder.sources);
                crate::site::blocks::check_module_block(&manifest.id, b, templates, sources)?;
            }
            for def in &builder.entities {
                crate::definition::ensure_schema(&manifest.id, &def.type_, &def.schema)?;
            }
            for setup in &builder.setup {
                crate::reserved::check_module_ddl(&manifest.id, &setup.sql())
                    .map_err(|e| anyhow::anyhow!(e))?;
                if let crate::side_table::Setup::Table(table) = setup {
                    table.attach(&mut builder.entities)?;
                }
            }
            if !builder.settings.is_empty() {
                bail!(
                    "module {} declares a settings group: module settings are not supported \
                     until the settings API enforces module enablement",
                    manifest.id
                );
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

        PUBLIC_PREFIXES
            .write()
            .expect("prefix lock")
            .extend(claimed.into_keys().map(str::to_owned));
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
        let switches = cache.clone();
        let brought = collected.iter_mut().map(|c| {
            let b = &mut c.builder;
            (&c.manifest, take(&mut b.named_reads), take(&mut b.entities))
        });
        let reads = crate::named_read::Reads::new(brought, move |id| on(&switches, id))?;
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
        for c in collected {
            let Collected {
                built_in,
                manifest,
                builder,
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
            let entities = reads.records(&manifest.id);
            for def in &entities {
                store.ensure_table(def).await?;
                let crud = crud_commands(def.clone(), store.clone());
                ready.extend(crud.into_iter().map(guarded));
            }
            for setup in &builder.setup {
                sqlx::raw_sql(sqlx::AssertSqlSafe(setup.sql().into_owned()))
                    .execute(&pool)
                    .await
                    .with_context(|| format!("module {} setup DDL", manifest.id))?;
            }
            let db = Db::new(
                pool.clone(),
                store.clone(),
                manifest.id.clone(),
                entities.clone(),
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
            let own = ready.len();
            let with_db = builder.db_commands.into_iter();
            ready.extend(with_db.map(|build| guarded(build(db.clone()))));
            for f in &builder.store_commands {
                ready.extend(f(&store, &entities).into_iter().map(guarded));
            }
            ready.extend(builder.commands.into_iter().map(guarded));
            for name in builder.once.iter().flatten() {
                let mut mine = ready[own..].iter().filter(|c| c.name() == *name);
                let locked = mine.any(|c| c.callers() == Caller::JOBS);
                ensure!(locked, "{}: {name}: not a job's command", manifest.id);
            }
            let mut settings = Vec::new();
            for s in builder.settings {
                (s.register)(settings_registry);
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
            infos.push(ModuleInfo {
                manifest,
                built_in,
                entities,
                settings,
                addresses: builder.addresses,
                pages: builder.pages,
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
        // Every table exists now: a retention condition must compile against them.
        for def in infos.iter().flat_map(|m| m.entities.iter()) {
            if def.retention_where.is_none() {
                continue;
            }
            if def.retention_days.is_none() {
                bail!(
                    "entity {}.{}: RETENTION_WHERE needs RETENTION_DAYS",
                    def.module,
                    def.type_
                );
            }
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
        for command in ready {
            commands.register_erased(command);
        }
        commands.register(SetEnabled {
            registry: registry.clone(),
        });

        Ok(registry)
    }

    /// The host's own parts, then the modules.
    fn parts(&self) -> std::slice::Iter<'_, ModuleInfo> {
        self.inner.modules.iter()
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

    pub fn is_enabled(&self, id: &str) -> bool {
        on(&self.inner.cache, id)
    }

    /// Whether `id` is off because the site is not entitled to it. An
    /// owner's own switch is not this.
    fn locked(&self, id: &str) -> bool {
        !self.is_enabled(id)
            && matches!(
                self.inner.gate.entitled(&module_feature(id)),
                Entitled::No { .. }
            )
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
        let m = self.parts();
        m.flat_map(|m| m.pages.iter().map(|p| (m.manifest.id.clone(), *p)))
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
        self.inner.owner.check_rights(exists)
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
