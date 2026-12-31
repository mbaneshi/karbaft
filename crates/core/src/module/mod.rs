//! Modules: a module declares itself once (manifest + entities + settings +
//! commands); the registry turns that into tables, guarded commands and
//! settings groups, and tracks per-site enablement.

use crate::address::{Address, Declared, Who};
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

mod registry;
pub use crate::capability::Capabilities;
use crate::manifest::is_identifier;
pub use crate::manifest::{AppMount, Manifest};
pub use registry::ModuleRegistry;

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
    group: &'static str,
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
    templates: Vec<(&'static str, &'static str)>,
    sitemaps: Vec<Sitemap>,
    mounts: Vec<AppMount>,
    jobs: Vec<JobDecl>,
    subscriptions: Vec<SubscriptionDecl>,
    blocks: Vec<crate::site::ModuleBlock>,
    sources: Vec<crate::site::source::SourceDecl>,
    named_reads: Vec<crate::named_read::NamedRead>,
    once: Vec<[&'static str; 2]>,
    pub(super) limits: Arc<crate::limits::Limits>,
}

/// Builds commands once the entity store exists (they need to write entities).
pub type StoreCommands = fn(&EntityStore, &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>>;

impl ModuleBuilder {
    pub fn entity<E: Entity>(&mut self) {
        self.entities.push(EntityDef::of::<E>(&self.module));
    }

    pub fn settings<G: SettingsGroup>(&mut self) {
        self.settings.push(SettingsDecl {
            group: G::GROUP,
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

    /// Declares a limit of this module ([`crate::limits::Limits::declare`]).
    pub fn limit(&mut self, name: &'static str, number: u32, window: std::time::Duration) {
        self.limits.declare(name, number, window);
    }

    /// An address the module answers ([`crate::address`]).
    pub fn address<A: Address>(&mut self, address: A) {
        let address = Declared::of(Arc::new(address));
        self.addresses.push(address.limited_by(self.limits.clone()));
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
    for p in b.addresses.iter().filter_map(|a| a.page) {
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
    for def in builders.iter().flat_map(|b| &b.entities) {
        // Nothing may stand in the way of an account's erasure.
        if def.customer.is_some() && !(def.referenced_by.is_empty() && def.held_by().is_empty()) {
            bail!("{}: a customer's record may not be held", def.type_);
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
