//! Entities: one Rust type declaration becomes a table, validated storage and
//! generated create/update/delete Commands.

mod agent_read;
pub mod commands;
mod only;
pub mod partial;

pub use agent_read::MAX_FIND;
pub use commands::crud_commands;
pub use only::Only;

use crate::auth::ActorKind;
use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::customer::Customer;
use crate::eventlog::{self, NewEvent};
use crate::events::{Bus, Event};
use crate::record_hook::{Before, RecordHook};
use crate::record_type::RecordType;
use crate::record_type::{Commanded, Kin};
use crate::record_type::{known_only, unknown_key};
use crate::shape_change::Change;
use crate::side_declaration::SideTable;
use crate::text::{Lang, search_key};
use crate::types::phone::{Country, local_mobile, normalize_phone};
use crate::validate::{normalize_strings, schema_errors};
use anyhow::{Context as _, anyhow};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::{DeserializeOwned, Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, LazyLock};

/// Which rows of a record type a visitor may see ([`Entity::PUBLIC`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicRule {
    /// A true/false field that must be `true`; `None`: every row is public.
    pub flag: Option<&'static str>,
    /// Reference fields (`x-ref`) whose target row must be public too. An
    /// empty reference hides the row, as a page that joins the two does.
    pub through: &'static [&'static str],
    /// The fields a visitor may see of a public row.
    pub fields: &'static [&'static str],
}

pub trait Entity: Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static {
    /// e.g. "faq_item"; the table is `<module>_<TYPE>`, built by the registry.
    const TYPE: &'static str;
    /// Persian singular.
    const LABEL: &'static str;
    /// Persian plural, used in navigation.
    const LABEL_PLURAL: &'static str;
    /// The field shown in lists and used for `search_key`.
    const TITLE_FIELD: &'static str;
    /// Fields an anonymous visitor may set through `<type>.intake`; a
    /// non-empty list makes this an intake entity (e.g. a lead from a form).
    const INTAKE_FIELDS: &'static [&'static str] = &[];
    /// Fields only the program writes, each with a serde default: the
    /// kernel's create, update and intake refuse another value on the field,
    /// and one not sent stays. A command of the type's module changes them.
    const PROGRAM_FIELDS: &'static [&'static str] = &[];
    /// The assistant may propose creating and updating rows of this type:
    /// each change waits in the inbox with a preview until a person decides.
    /// Off by default; the reviewed list of types that opt in lives in
    /// `crates/server/tests/h0_safety.rs` (`AGENT_PROPOSED_TYPES`).
    const AGENT_PROPOSES: bool = false;
    /// Fields this type had once and drops from a row at its next save. A
    /// field is named here one version after it left the type: until then a
    /// row keeps it, as it keeps any key the type does not have, so that the
    /// version before finds it after a way back. A name here is never used
    /// for a field again.
    ///
    /// Only first-level keys are kept: a new field inside a nested object or a
    /// list is still dropped by the version before, so a new field stands at
    /// the first level (or is a page's block, which has its own way). A
    /// record's field gets no serde alias: the old name would be kept beside
    /// the new one.
    const RETIRED: &'static [&'static str] = &[];
    /// How long rows are kept (personal data); `None` = no retention rule.
    const RETENTION_DAYS: Option<u32> = None;
    /// Narrows the retention rule: an SQL condition the sweep ANDs onto
    /// `t.created_at < ?1`, where `t` is this entity's row and `?1` the
    /// cutoff (now minus `RETENTION_DAYS`, written as `created_at` is).
    /// E.g. keep a contact while it has recent activity (without the `+`,
    /// SQLite passes over the reference's index: every row for every row):
    /// `Some("t.updated_at < ?1 AND NOT EXISTS (SELECT 1 FROM crm_deal d
    /// WHERE json_extract(d.data, '$.contact') = +t.id AND d.updated_at >= ?1)")`.
    /// Needs `RETENTION_DAYS`; checked against the schema at boot.
    const RETENTION_WHERE: Option<&'static str> = None;
    /// Top-level fields whose *values* may be copied into the event log
    /// (K6). Safe by default: an entity that lists nothing logs no values,
    /// only that an event happened. List only non-personal fields; an
    /// entity's revision history shows exactly these fields.
    const AUDIT_VALUES: &'static [&'static str] = &[];
    /// The version of this record's Definition. Raise it only with a
    /// migration of stored rows; the migration hook arrives with the first
    /// record that needs one.
    const VERSION: u32 = 1;
    /// The changes of this record's shape, oldest first
    /// (`docs/architecture/change-of-shape.md`). The struct is the shape this
    /// program writes; the kernel converts what is read and what is given.
    const CHANGES: &'static [Change] = &[];
    /// Every saved change keeps a document version (stage 7, #725): kind
    /// `TYPE`, id the row's id, version the row's version, body the stored
    /// `data`. Written in the save's own transaction; a delete erases the
    /// history with the row.
    const VERSIONED: bool = false;
    /// Which rows a visitor may see. `None`: none of them. Checked at boot;
    /// not for a record that holds personal data (intake or retention).
    const PUBLIC: Option<PublicRule> = None;
    /// The record belongs to a signed-in customer ([`Customer`]).
    const CUSTOMER: Option<Customer> = None;

    /// Runs inside the create transaction, after the event-log append; an
    /// `Err` rolls the whole create back (row, event and the hook's writes).
    /// On its way out for [`Entity::created`]: no new type writes it.
    fn on_created(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// [`Entity::on_created`] with a [`RecordHook`] in place of the
    /// connection, run after it. A type writes one of the two.
    fn created(
        _hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Fills fields the program makes, before a create or an update is
    /// written, so one write, one version and one event hold them;
    /// `hook.before()` is `None` on a create. Changed data is checked again whole. An `Err`
    /// writes nothing. A dry run does not call it.
    fn fill(
        _hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        _data: &mut Value,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Runs inside the update transaction, after the event-log append, with
    /// the new canonical data; an `Err` rolls the whole update back.
    /// On its way out for [`Entity::updated`].
    fn on_updated(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// [`Entity::on_updated`] with a [`RecordHook`]; a type writes one.
    fn updated(
        _hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Runs inside every delete transaction (`<type>.delete`, `<type>.erase`
    /// and the retention purge), after the event-log append: drop the
    /// module's side data about the row here. An `Err` rolls it all back.
    fn on_deleted(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// [`Entity::on_deleted`] with a [`RecordHook`], run after it; a type writes
    /// one (both: the CRM's deal, until its offers are records). It gets the id
    /// of who is erased, never their data. Its own side rows are gone by now.
    fn deleted(
        _hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        _id: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Deleting a row needs `<type>:delete`; `<type>:write` creates and
    /// updates only.
    const DELETE_APART: bool = false;

    /// `(table, column)` of module rows outside the records that keep a row:
    /// while the column holds its id, `<type>.delete` is refused.
    const HELD_BY: &'static [(&'static str, &'static str)] = &[];

    /// Validation beyond the JSON Schema, on the canonical data: returns
    /// `(pointer relative to data, code)` pairs, reported as `/data<pointer>`.
    fn check(_data: &Value) -> Vec<(String, String)> {
        vec![]
    }
}

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

type OnDeleted = for<'a> fn(
    &'a EntityDef,
    &'a mut SqliteConnection,
    &'a Ctx,
    &'a str,
    &'a str,
) -> BoxFuture<'a, anyhow::Result<()>>;

type Fill = for<'a> fn(
    &'a EntityDef,
    &'a mut SqliteConnection,
    &'a Ctx,
    &'a str,
    Option<&'a Before<'a>>,
    &'a mut Value,
) -> BoxFuture<'a, anyhow::Result<()>>;

type OnCreated = for<'a> fn(
    &'a EntityDef,
    &'a mut SqliteConnection,
    &'a Ctx,
    &'a str,
    &'a str,
    &'a Value,
) -> BoxFuture<'a, anyhow::Result<()>>;

type OnUpdated = for<'a> fn(
    &'a EntityDef,
    &'a mut SqliteConnection,
    &'a Ctx,
    &'a str,
    &'a str,
    Option<&'a Before<'a>>,
    &'a Value,
) -> BoxFuture<'a, anyhow::Result<()>>;

fn fill_of<'a, E: Entity>(
    def: &'a EntityDef,
    tx: &'a mut SqliteConnection,
    ctx: &'a Ctx,
    command: &'a str,
    before: Option<&'a Before<'a>>,
    data: &'a mut Value,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async move {
        let mut hook = def.hook(tx, ctx, command);
        hook.before = before;
        E::fill(&mut hook, ctx, data).await
    })
}

fn on_updated_of<'a, E: Entity>(
    def: &'a EntityDef,
    tx: &'a mut SqliteConnection,
    ctx: &'a Ctx,
    command: &'a str,
    id: &'a str,
    before: Option<&'a Before<'a>>,
    data: &'a Value,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async move {
        E::on_updated(tx, ctx, id, data).await?;
        let mut hook = def.hook(tx, ctx, command);
        hook.before = before;
        E::updated(&mut hook, ctx, id, data).await
    })
}

fn on_deleted_of<'a, E: Entity>(
    def: &'a EntityDef,
    tx: &'a mut SqliteConnection,
    ctx: &'a Ctx,
    command: &'a str,
    id: &'a str,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async move {
        E::on_deleted(tx, ctx, id).await?;
        E::deleted(&mut def.hook(tx, ctx, command), ctx, id).await
    })
}

fn on_created_of<'a, E: Entity>(
    def: &'a EntityDef,
    tx: &'a mut SqliteConnection,
    ctx: &'a Ctx,
    command: &'a str,
    id: &'a str,
    data: &'a Value,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async move {
        E::on_created(tx, ctx, id, data).await?;
        E::created(&mut def.hook(tx, ctx, command), ctx, id, data).await
    })
}

pub struct EntityDef {
    pub module: String,
    pub type_: String,
    pub table: String,
    pub label: String,
    pub label_plural: String,
    pub title_field: String,
    pub schema: Value,
    /// See [`Entity::RETIRED`].
    retired: &'static [&'static str],
    /// See [`Entity::VERSION`].
    pub version: u32,
    /// See [`Entity::VERSIONED`].
    pub versioned: bool,
    /// Non-empty for an intake entity (see [`Entity::INTAKE_FIELDS`]).
    pub intake_fields: Vec<String>,
    /// See [`Entity::PROGRAM_FIELDS`].
    program_fields: &'static [&'static str],
    /// See [`Entity::AGENT_PROPOSES`].
    pub agent_proposes: bool,
    /// See [`Entity::DELETE_APART`].
    pub delete_apart: bool,
    pub retention_days: Option<u32>,
    /// See [`Entity::RETENTION_WHERE`].
    pub retention_where: Option<String>,
    /// See [`Entity::AUDIT_VALUES`].
    pub audit_values: Vec<String>,
    /// Top-level properties marked `x-agent: true`, sorted: what an agent
    /// may read through the generated `<type>.read` and `<type>.find`. Set
    /// from the schema only: see [`EntityDef::agent_fields`].
    agent_fields: Vec<String>,
    /// Top-level properties marked `x-money: true`: whole numbers in minor
    /// units, in name order. Their currency is the record's own `currency`
    /// field when the schema has one, else the site's.
    money_fields: Vec<String>,
    /// The schema has a top-level `currency` property of its own.
    own_currency: bool,
    /// See [`Entity::PUBLIC`].
    pub public: Option<PublicRule>,
    /// See [`Entity::CUSTOMER`].
    pub customer: Option<Customer>,
    /// The rule as SQL, `{row}` standing for the row's table or alias. Set
    /// by the registry, which knows the tables `through` leads to.
    pub(crate) public_sql: Option<String>,
    /// Top-level properties with `x-type: phone`, normalized on every write.
    phone_fields: Vec<String>,
    /// Top-level properties with `x-ref: <type>`: each holds the id of a row
    /// of that type. The registry resolves the target tables at boot.
    pub refs: Vec<RefField>,
    /// The fields of other entities (or this one) that point at this type;
    /// filled by the registry. A row they point at cannot be deleted.
    pub referenced_by: Vec<Backref>,
    held_by: &'static [(&'static str, &'static str)],
    pub(crate) changes: &'static [Change],
    validator: jsonschema::Validator,
    /// Round-trips through the Rust type: the canonical form that gets
    /// stored, so keys the type does not declare are dropped.
    canonical: fn(Value) -> Result<Value, serde_json::Error>,
    check: fn(&Value) -> Vec<(String, String)>,
    fill: Fill,
    on_created: OnCreated,
    on_updated: OnUpdated,
    on_deleted: OnDeleted,
    /// `(table, key column)` of the side tables whose rows go with a record.
    pub(crate) side: Vec<(&'static str, &'static str)>,
    /// The side tables its module declared, for its hooks.
    pub(crate) tables: Vec<SideTable>,
    /// Its module's record types and commands, for its hooks.
    pub(crate) kin: Arc<[Kin]>,
    pub(crate) commanded: Arc<Commanded>,
}

/// Module and type names end up in DDL/DML as identifiers, so they are
/// restricted to `^[a-z][a-z0-9_]*$`.
fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('a'..='z'))
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

impl EntityDef {
    pub(crate) fn record_type(&self) -> RecordType<'_> {
        RecordType {
            name: &self.type_,
            table: &self.table,
            schema: &self.schema,
            changes: self.changes,
            owner: self.customer.map(|Customer::GoesWith { field, .. }| field),
        }
    }

    pub(crate) fn hook<'a>(
        &'a self,
        conn: &'a mut SqliteConnection,
        ctx: &'a Ctx,
        command: &'a str,
    ) -> RecordHook<'a> {
        RecordHook {
            conn,
            ctx,
            command,
            before: None,
            kin: &self.kin,
            commanded: &self.commanded,
            module: &self.module,
            tables: &self.tables,
        }
    }

    /// Panics on a chain the kernel cannot hold: a wiring bug. While two
    /// shapes are stored, no key of either may be one that SQL or a rule
    /// reads (the first version of a change).
    fn assert_changes(&self) {
        for key in crate::shape_change::keys(self.changes) {
            let type_ = &self.type_;
            assert!(!self.retired.contains(&key), "{type_}: {key} is retired");
        }
        crate::shape_change::assert_type(&self.type_, self.changes, &self.schema, |key| {
            let condition = self.retention_where.as_deref();
            key == self.title_field
                || self.refs.iter().any(|r| r.field == key)
                || self.phone_fields.iter().any(|f| f == key)
                || self.intake_fields.iter().any(|f| f == key)
                || self.agent_fields.iter().any(|f| f == key)
                || self.money_fields.iter().any(|f| f == key)
                || condition.is_some_and(|c| c.contains(key))
                || self.public.as_ref().is_some_and(|p| {
                    p.flag == Some(key) || p.through.contains(&key) || p.fields.contains(&key)
                })
        });
    }

    /// A stored or given value in the shape this program works in.
    pub(crate) fn opened(&self, data: Value) -> Result<Value, CommandError> {
        opened(&self.type_, self.changes, data)
    }

    /// A stored row in this program's shape, for a type that declares a
    /// change; `None` for every other, which is read as it is, never copied.
    fn converted(&self, row: Option<&Value>) -> Result<Option<Value>, CommandError> {
        match row {
            Some(row) if !self.changes.is_empty() => self.opened(row.clone()).map(Some),
            _ => Ok(None),
        }
    }

    /// No key of a shape this program does not write, and there and back.
    fn may_store(&self, data: &Value) -> Result<(), CommandError> {
        crate::shape_change::storable(self.changes, data).map_err(|(field, why)| {
            let mut errors = FieldErrors::default();
            errors.insert(
                format!("/data/{field}"),
                "shape".to_owned(),
                format!("this cannot be stored in both shapes ({why:?})"),
            );
            CommandError::Invalid(errors)
        })
    }

    /// The stamp of a changed type's row, after the write that dropped it.
    async fn stamp(&self, tx: &mut SqliteConnection, id: &str) -> Result<(), CommandError> {
        if !self.changes.is_empty() {
            let shape = crate::shape_change::written(self.changes);
            crate::shape_stamp::write(tx, &self.type_, id, shape).await?;
        }
        Ok(())
    }

    /// [`Entity::HELD_BY`]: the module tables whose rows hold one of these.
    pub fn held_by(&self) -> &'static [(&'static str, &'static str)] {
        self.held_by
    }

    /// This record type's Definition: the menu keywords of its schema give
    /// its description, icon and group.
    pub fn definition(&self) -> crate::definition::Definition {
        let word = |k: &str| self.schema[k].as_str().map(str::to_owned);
        crate::definition::Definition {
            kind: crate::definition::Kind::Record,
            type_: self.type_.clone(),
            version: self.version,
            label: self.label.clone(),
            hint: String::new(),
            description: word("x-description").unwrap_or_default(),
            icon: word("x-icon"),
            group: word("x-section"),
            region: None,
            schema: self.schema.clone(),
            variants: Vec::new(),
            slots: Vec::new(),
            fixtures: Vec::new(),
            reads: None,
            acts: None,
            accepts: None,
            style: None,
        }
    }

    /// Panics on an invalid module or type name: a wiring bug, caught at startup.
    pub fn of<E: Entity>(module: &str) -> EntityDef {
        assert!(
            is_identifier(module),
            "invalid identifier for module: {module:?}"
        );
        assert!(
            is_identifier(E::TYPE),
            "invalid identifier for type: {:?}",
            E::TYPE
        );
        let schema = serde_json::to_value(schemars::schema_for!(E)).expect("schema serializes");
        let validator = jsonschema::validator_for(&schema).expect("generated schema is valid");
        let phone_fields = fields_of_type(&schema, crate::types::PHONE);
        let agent_fields = agent_fields(&schema);
        let money_fields = money_fields(&schema);
        for field in E::PROGRAM_FIELDS {
            let known = schema["properties"].get(field).is_some();
            assert!(known, "{}: {field}: not a field", E::TYPE);
        }
        let own_currency = schema["properties"].get("currency").is_some();
        let refs = fields_with(&schema, "x-ref")
            .into_iter()
            .map(|(field, target)| RefField {
                field,
                target,
                target_table: String::new(),
            })
            .collect();
        if let Some(Customer::GoesWith { field, .. }) = E::CUSTOMER {
            // Named in the index's SQL.
            let ok = is_identifier(field);
            assert!(ok, "{}: CUSTOMER field {field:?}", E::TYPE);
        }
        for name in E::RETIRED {
            let used = schema["properties"].get(name).is_some();
            assert!(!used, "{}: {name:?} is retired and a field", E::TYPE);
        }
        let def = EntityDef {
            module: module.to_owned(),
            type_: E::TYPE.to_owned(),
            table: format!("{module}_{}", E::TYPE),
            label: E::LABEL.to_owned(),
            label_plural: E::LABEL_PLURAL.to_owned(),
            title_field: E::TITLE_FIELD.to_owned(),
            schema,
            retired: E::RETIRED,
            version: E::VERSION,
            versioned: E::VERSIONED,
            intake_fields: E::INTAKE_FIELDS.iter().map(|f| (*f).to_owned()).collect(),
            program_fields: E::PROGRAM_FIELDS,
            agent_proposes: E::AGENT_PROPOSES,
            delete_apart: E::DELETE_APART,
            retention_days: E::RETENTION_DAYS,
            retention_where: E::RETENTION_WHERE.map(str::to_owned),
            audit_values: E::AUDIT_VALUES.iter().map(|f| (*f).to_owned()).collect(),
            agent_fields,
            money_fields,
            own_currency,
            public: E::PUBLIC,
            customer: E::CUSTOMER,
            public_sql: None,
            phone_fields,
            refs,
            referenced_by: Vec::new(),
            held_by: E::HELD_BY,
            changes: E::CHANGES,
            validator,
            canonical: |v| serde_json::to_value(serde_json::from_value::<E>(v)?),
            check: E::check,
            fill: fill_of::<E>,
            on_created: on_created_of::<E>,
            on_updated: on_updated_of::<E>,
            on_deleted: on_deleted_of::<E>,
            side: Vec::new(),
            tables: Vec::new(),
            kin: Arc::default(),
            commanded: Arc::default(),
        };
        def.assert_changes();
        def
    }

    /// Replaces each present, non-null phone field with its canonical form,
    /// or records a `phone` error for it.
    fn normalize_phones(
        &self,
        data: &mut Value,
        errors: &mut FieldErrors,
        (country, foreign): (Country, bool),
    ) {
        let Some(obj) = data.as_object_mut() else {
            return;
        };
        for f in &self.phone_fields {
            let Some(v) = obj.get_mut(f) else { continue };
            let Some(s) = v.as_str() else { continue };
            let n = match country {
                Country::Ir => normalize_phone(s, foreign),
                c => local_mobile(s, c),
            };
            match n {
                Some(n) => *v = Value::String(n),
                None => errors.insert(
                    format!("/data/{f}"),
                    crate::types::PHONE.to_owned(),
                    "not a phone number this site accepts".to_owned(),
                ),
            }
        }
    }

    /// The fields an agent may read: the top-level properties the schema
    /// marks `x-agent: true`, in name order.
    pub fn agent_fields(&self) -> &[String] {
        &self.agent_fields
    }

    /// The fields marked `x-money: true`, in name order.
    pub fn money_fields(&self) -> &[String] {
        &self.money_fields
    }

    /// Whether amounts of this type are in the record's own `currency` field
    /// (an order) and not in the site's.
    pub fn has_own_currency(&self) -> bool {
        self.own_currency
    }

    /// The SQL condition true for a public row of this type, `row` being the
    /// table name or the alias the query gives it. `None`: the type has no
    /// rule, so no row is public.
    pub fn public_condition(&self, row: &str) -> Option<String> {
        self.public_sql
            .as_ref()
            .map(|sql| sql.replace("{row}", row))
    }

    pub fn is_intake(&self) -> bool {
        !self.intake_fields.is_empty()
    }

    /// Normalizes strings, validates against the schema and returns the
    /// canonical (typed round-trip) form; errors are keyed by pointer
    /// relative to the command input (`/data/...`).
    pub fn validate(
        &self,
        data: Value,
        lang: Lang,
        phones: (Country, bool),
    ) -> Result<Value, CommandError> {
        let mut data = normalize_strings(data, lang);
        let mut errors = FieldErrors::default();
        self.normalize_phones(&mut data, &mut errors, phones);
        // `insert` keeps the first error per pointer, so a phone error wins.
        for (pointer, code, message) in schema_errors(&self.validator, &data) {
            errors.insert(format!("/data{pointer}"), code, message);
        }
        if !errors.is_empty() {
            return Err(CommandError::Invalid(errors));
        }
        let data = (self.canonical)(data).map_err(|e| {
            errors.insert("/data".to_owned(), "invalid".to_owned(), e.to_string());
            CommandError::Invalid(errors.clone())
        })?;
        for (pointer, code) in (self.check)(&data) {
            let message = format!("failed check {code:?}");
            errors.insert(format!("/data{pointer}"), code, message);
        }
        if !errors.is_empty() {
            return Err(CommandError::Invalid(errors));
        }
        Ok(data)
    }

    /// A stored row as a copy that leaves the database holds it: in the shape
    /// this program writes, without the keys the type does not have. A row of
    /// a change that cannot be read keeps the keys of both shapes, so that the
    /// copy loses neither.
    pub fn known_only(&self, data: &mut Value) {
        match crate::shape_change::read(self.changes, data.clone()) {
            Ok(read) => {
                *data = read;
                known_only(&self.schema, data);
            }
            Err(_) => {
                if let Some(data) = data.as_object_mut() {
                    data.retain(|key, _| !self.unknown(key));
                }
            }
        }
    }

    /// Whether `key` is neither a field of the type nor a key of either shape
    /// of one of its changes: what a save keeps and nothing reads.
    fn unknown(&self, key: &str) -> bool {
        unknown_key(&self.schema, key) && !crate::shape_change::keys(self.changes).any(|k| k == key)
    }

    /// Takes the keys this type does not have off a stored row and off what
    /// is about to replace it, and answers those the new row keeps: from the
    /// stored row only, so nothing unknown comes in, and none that is retired.
    fn set_aside(&self, stored: Option<&mut Value>, input: &mut Value) -> Map<String, Value> {
        let mut kept = Map::new();
        let Some(input) = input.as_object_mut() else {
            return kept;
        };
        input.retain(|key, _| !self.retired.contains(&key.as_str()));
        let Some(stored) = stored.and_then(Value::as_object_mut) else {
            return kept;
        };
        stored.retain(|key, value| {
            if !self.unknown(key) {
                return true;
            }
            input.remove(key);
            if !self.retired.contains(&key.as_str()) {
                kept.insert(key.clone(), value.take());
            }
            false
        });
        kept
    }

    /// `stored` as the type reads it, for a row today's rules refuse: texts
    /// and phones normalized, then through the type, without schema and check.
    /// As stored only when the type cannot read it.
    fn shaped(&self, stored: Value, lang: Lang, phones: (Country, bool)) -> Value {
        let mut data = normalize_strings(stored.clone(), lang);
        self.normalize_phones(&mut data, &mut FieldErrors::default(), phones);
        (self.canonical)(data).unwrap_or(stored)
    }

    fn key_of(&self, data: &Value) -> String {
        search_key(
            data.get(&self.title_field)
                .and_then(Value::as_str)
                .unwrap_or(""),
        )
    }
}

/// One `x-ref` field: `field` holds the id of a `target` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefField {
    pub field: String,
    /// The target entity type.
    pub target: String,
    /// Resolved by the registry at boot.
    pub target_table: String,
}

/// A field elsewhere that points at an entity type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backref {
    /// The referring entity type and its table.
    pub type_: String,
    pub table: String,
    pub field: String,
}

/// The id a reference field holds, if any (`null` or absent = no reference).
fn ref_value<'a>(data: &'a Value, field: &str) -> Option<&'a str> {
    data.get(field).and_then(Value::as_str)
}

/// Every changed, non-null reference must name an existing row (checked in
/// the write transaction, so a concurrent delete cannot slip in between).
async fn check_refs(
    tx: &mut SqliteConnection,
    def: &EntityDef,
    data: &Value,
    before: Option<&Value>,
) -> Result<(), CommandError> {
    let mut errors = FieldErrors::default();
    for r in &def.refs {
        let Some(id) = ref_value(data, &r.field) else {
            continue;
        };
        if before.and_then(|b| ref_value(b, &r.field)) == Some(id) {
            continue;
        }
        let found: Option<i64> = if id.is_empty() {
            None
        } else {
            sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT 1 FROM {} WHERE id = ?",
                r.target_table
            )))
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?
        };
        if found.is_none() {
            errors.insert(
                format!("/data/{}", r.field),
                "ref".to_owned(),
                format!("no {} with id {id:?}", r.target),
            );
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(errors))
    }
}

/// Refuses to delete a row that another row still points at, or that a
/// module's own rows hold ([`Entity::HELD_BY`]).
async fn check_unreferenced(
    tx: &mut SqliteConnection,
    def: &EntityDef,
    id: &str,
) -> Result<(), CommandError> {
    for b in &def.referenced_by {
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {} WHERE json_extract(data, '$.{}') = ?",
            b.table, b.field
        )))
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        if count > 0 {
            return Err(CommandError::EntityReferenced {
                by: b.type_.clone(),
                field: b.field.clone(),
                count,
            });
        }
    }
    for &(table, column) in def.held_by {
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {table} WHERE {column} = ?"
        )))
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        if count > 0 {
            return Err(CommandError::EntityReferenced {
                by: table.to_owned(),
                field: column.to_owned(),
                count,
            });
        }
    }
    Ok(())
}

#[derive(Clone)]
pub struct EntityStore {
    pool: SqlitePool,
    bus: Bus,
}

/// One past state of an entity, read from the event log.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Revision {
    pub at: String,
    /// The actor's `sub`.
    pub actor: String,
    /// `human`, `agent`, `system` or `visitor`; `None` on events logged
    /// without one.
    pub actor_kind: Option<String>,
    /// The person's username: the human who saved, or the one an agent
    /// acted for. `None` when no user matches (system, removed user).
    pub actor_name: Option<String>,
    /// `created`, `updated` or `deleted`.
    pub event: String,
    /// The row's version after this event (a delete keeps the deleted version).
    pub version: i64,
    /// The data after this event; `None` for a delete.
    pub data: Option<Value>,
}

/// [`EntityDef::opened`], for who holds only the chain.
pub(crate) fn opened(type_: &str, changes: &[Change], data: Value) -> Result<Value, CommandError> {
    let read = crate::shape_change::read(changes, data);
    Ok(read.with_context(|| format!("{type_}: a row this program cannot read"))?)
}

/// `Ok(None)`: a shape this program cannot read. The row stays as stored.
fn row_json(
    def: &EntityDef,
    (id, version, data, updated_at): (String, i64, String, String),
) -> anyhow::Result<Option<Value>> {
    let data: Value =
        serde_json::from_str(&data).map_err(|e| anyhow!("stored entity corrupt: {e}"))?;
    let Ok(data) = crate::shape_change::read(def.changes, data) else {
        return Ok(None);
    };
    let row = json!({ "id": id, "version": version, "data": data, "updated_at": updated_at });
    Ok(Some(row))
}

/// The order of an entity list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListOrder {
    /// Newest first by creation (ids are time-ordered).
    #[default]
    Newest,
    /// Least recently changed first.
    UpdatedAsc,
    /// Most recently changed first.
    UpdatedDesc,
}

/// Escapes LIKE wildcards; paired with `ESCAPE '\'`.
fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

impl EntityStore {
    /// `bus` receives `EntityChanged` after each committed write.
    pub fn new(pool: SqlitePool, bus: Bus) -> EntityStore {
        EntityStore { pool, bus }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub fn changed(&self, def: &EntityDef, id: &str, event: &str) {
        self.bus.emit(Event::EntityChanged {
            type_: def.type_.clone(),
            id: id.to_owned(),
            event: event.to_owned(),
        });
    }

    /// Newest first. Versions are counted from the log (create = 1, each
    /// update + 1), matching the optimistic version the row carried.
    pub async fn revisions(&self, def: &EntityDef, id: &str) -> anyhow::Result<Vec<Revision>> {
        let prefix = format!("{}.", def.type_);
        type Row = (
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
        );
        // An agent's sub is `agent:<user sub>`: name the person it acted for.
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT e.at, e.actor, e.actor_kind, u.username, e.event, e.after
             FROM event_log e
             LEFT JOIN users u ON u.id = CASE WHEN e.actor LIKE 'agent:%'
                 THEN substr(e.actor, 7) ELSE e.actor END
             WHERE e.entity_type = ? AND e.entity_id = ? ORDER BY e.seq",
        )
        .bind(&def.type_)
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        let mut version = 0;
        let mut out = Vec::new();
        for (at, actor, actor_kind, actor_name, event, after) in rows {
            let Some(verb) = event.strip_prefix(&prefix) else {
                continue;
            };
            match verb {
                "created" => version = 1,
                "updated" => version += 1,
                "deleted" => {}
                _ => continue,
            }
            let data = after
                .map(|t| serde_json::from_str(&t))
                .transpose()
                .map_err(|e| anyhow!("stored event corrupt: {e}"))?;
            out.push(Revision {
                at,
                actor: actor.unwrap_or_default(),
                actor_kind,
                actor_name,
                event: verb.to_owned(),
                version,
                data,
            });
        }
        out.reverse();
        Ok(out)
    }

    pub async fn ensure_table(&self, def: &EntityDef) -> anyhow::Result<()> {
        let t = &def.table;
        sqlx::query(AssertSqlSafe(format!(
            "CREATE TABLE IF NOT EXISTS {t} (
                id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
                search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
                created_by TEXT, updated_by TEXT)"
        )))
        .execute(&self.pool)
        .await?;
        crate::by_creation::indexes(&self.pool, t).await?;
        // Reference lookups (delete guard, titles, a customer's records) go
        // through an expression index.
        let own = def.customer.map(|Customer::GoesWith { field, .. }| field);
        for f in def.refs.iter().map(|r| r.field.as_str()).chain(own) {
            sqlx::query(AssertSqlSafe(format!(
                "CREATE INDEX IF NOT EXISTS {t}_{f}_ref ON {t} (json_extract(data, '$.{f}'))"
            )))
            .execute(&self.pool)
            .await?;
        }
        Ok(())
    }

    /// `{id: title}` of the rows that `items`' reference fields point at,
    /// for lists to show a name instead of an id. `can_read(type)` says
    /// whether the caller may see that type; unreadable targets, missing
    /// rows and non-string titles are left out.
    pub async fn ref_titles(
        &self,
        def: &EntityDef,
        targets: &(dyn Fn(&str) -> Option<Arc<EntityDef>> + Sync),
        can_read: &(dyn Fn(&str) -> bool + Sync),
        items: &[Value],
    ) -> anyhow::Result<serde_json::Map<String, Value>> {
        let mut out = serde_json::Map::new();
        for r in &def.refs {
            if !can_read(&r.target) {
                continue;
            }
            let Some(target) = targets(&r.target) else {
                continue;
            };
            let mut ids: Vec<&str> = items
                .iter()
                .filter_map(|i| ref_value(&i["data"], &r.field))
                .filter(|id| !id.is_empty() && !out.contains_key(*id))
                .collect();
            ids.sort_unstable();
            ids.dedup();
            if ids.is_empty() {
                continue;
            }
            let marks = vec!["?"; ids.len()].join(",");
            let sql = format!(
                "SELECT id, json_extract(data, '$.{}') FROM {} WHERE id IN ({marks})",
                target.title_field, target.table
            );
            let mut q = sqlx::query_as::<_, (String, Option<String>)>(AssertSqlSafe(sql));
            for id in &ids {
                q = q.bind(*id);
            }
            for (id, title) in q.fetch_all(&self.pool).await? {
                if let Some(t) = title {
                    out.insert(id, Value::String(t));
                }
            }
        }
        Ok(out)
    }

    /// Newest first (ids are time-ordered); `next` is the cursor for the following page.
    pub async fn list(
        &self,
        def: &EntityDef,
        q: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> anyhow::Result<Value> {
        self.list_ordered(def, q, after, limit, ListOrder::Newest)
            .await
    }

    /// Like `list`, in the given order. The cursor is opaque and only valid
    /// for the order that produced it; a malformed cursor starts again at
    /// the first page.
    pub async fn list_ordered(
        &self,
        def: &EntityDef,
        q: Option<&str>,
        after: Option<&str>,
        limit: u32,
        order: ListOrder,
    ) -> anyhow::Result<Value> {
        self.list_only(def, q, None, after, limit, order).await
    }

    /// Like `list_ordered`, narrowed to the rows `only` names (made by the
    /// same `def`), inside the one query, so paging counts only those.
    pub async fn list_only(
        &self,
        def: &EntityDef,
        q: Option<&str>,
        only: Option<&Only>,
        after: Option<&str>,
        limit: u32,
        order: ListOrder,
    ) -> anyhow::Result<Value> {
        let limit = limit.clamp(1, 200);
        let pattern = q
            .map(search_key)
            .filter(|k| !k.is_empty())
            .map(|k| format!("%{}%", like_escape(&k)));
        let (keyset, sort, cursor_at, cursor_id) = match order {
            ListOrder::Newest => ("(?2 IS NULL OR id < ?3)", "id DESC", after, after),
            ListOrder::UpdatedAsc | ListOrder::UpdatedDesc => {
                let (at, id) = after
                    .and_then(|a| a.split_once('|'))
                    .map_or((None, None), |(at, id)| (Some(at), Some(id)));
                if order == ListOrder::UpdatedAsc {
                    (
                        "(?2 IS NULL OR updated_at > ?2 OR (updated_at = ?2 AND id > ?3))",
                        "updated_at ASC, id ASC",
                        at,
                        id,
                    )
                } else {
                    (
                        "(?2 IS NULL OR updated_at < ?2 OR (updated_at = ?2 AND id < ?3))",
                        "updated_at DESC, id DESC",
                        at,
                        id,
                    )
                }
            }
        };
        // ?5 is the field's default, ?6 onwards the values asked for.
        let narrowed = only.map_or_else(String::new, |o| {
            let marks: Vec<String> = (0..o.values.len()).map(|i| format!("?{}", i + 6)).collect();
            format!(
                "AND COALESCE(json_extract(data, '$.\"{}\"'), ?5) IN ({})",
                o.field,
                marks.join(",")
            )
        });
        let sql = format!(
            "SELECT id, version, data, updated_at FROM {} WHERE (?1 IS NULL OR search_key LIKE ?1 ESCAPE '\\')
             {narrowed} AND {keyset} ORDER BY {sort} LIMIT ?4",
            def.table
        );
        let mut query = sqlx::query_as(AssertSqlSafe(sql))
            .bind(pattern)
            .bind(cursor_at)
            .bind(cursor_id)
            .bind(i64::from(limit) + 1);
        if let Some(o) = only {
            for value in std::iter::once(&o.default).chain(&o.values) {
                // SQLite reads a stored true/false as 1/0.
                query = match value {
                    Value::Bool(b) => query.bind(i64::from(*b)),
                    other => query.bind(other.as_str()),
                };
            }
        }
        let mut rows: Vec<(String, i64, String, String)> = query.fetch_all(&self.pool).await?;
        let next = if rows.len() > limit as usize {
            rows.truncate(limit as usize);
            rows.last().map(|r| match order {
                ListOrder::Newest => r.0.clone(),
                _ => format!("{}|{}", r.3, r.0),
            })
        } else {
            None
        };
        let mut unreadable: Vec<String> = Vec::new();
        let items = rows
            .into_iter()
            .filter_map(|row| {
                let id = row.0.clone();
                let read = row_json(def, row).transpose();
                if read.is_none() {
                    unreadable.push(id);
                }
                read
            })
            .map(|row| {
                let mut row = row?;
                known_only(&def.schema, &mut row["data"]);
                Ok(row)
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut list = json!({ "items": items, "next": next });
        // Said, so that a short list is not taken for a whole one.
        if !unreadable.is_empty() {
            list["unreadable"] = unreadable.len().into();
            list["unreadable_ids"] = unreadable.into();
        }
        Ok(list)
    }

    pub async fn get(&self, def: &EntityDef, id: &str) -> anyhow::Result<Option<Value>> {
        let row: Option<(String, i64, String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT id, version, data, updated_at FROM {} WHERE id = ?",
            def.table
        )))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let mut row = row_json(def, row)?
            .ok_or_else(|| anyhow!("{} {id}: a row this program cannot read", def.type_))?;
        known_only(&def.schema, &mut row["data"]);
        Ok(Some(row))
    }

    /// The way out for a row that holds both shapes of a change (a program
    /// from before the change wrote beside what a newer one had stored).
    /// Without `keep`, what each side holds and the row's version; with it,
    /// that side is stored as any update, and the other is gone.
    pub(crate) async fn settle(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        keep: Option<(Side, i64)>,
    ) -> Result<Value, CommandError> {
        let mut tx = self.begin().await?;
        let row: Option<(String, i64)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT data, version FROM {} WHERE id = ?",
            def.table
        )))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        let (data, version) = row.ok_or(CommandError::EntityNotFound)?;
        let data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let Some((older, newer)) = crate::shape_change::sides(def.changes, &data) else {
            let mut errors = FieldErrors::default();
            errors.insert(
                "/id".to_owned(),
                "settled".to_owned(),
                "this row holds one shape".to_owned(),
            );
            return Err(CommandError::Invalid(errors));
        };
        // As this program holds it; `null` for a side it cannot read.
        let read = |side: Value| {
            crate::shape_change::read(def.changes, side).map(|mut side| {
                known_only(&def.schema, &mut side);
                side
            })
        };
        let Some((side, expected)) = keep else {
            let (older, newer) = (read(older).ok(), read(newer).ok());
            return Ok(json!({"older": older, "newer": newer, "version": version}));
        };
        let chosen = match side {
            Side::Older => older,
            Side::Newer => newer,
        };
        let chosen = def.opened(chosen).map(|mut c| {
            known_only(&def.schema, &mut c);
            c
        })?;
        let command = format!("{}.settle", def.type_);
        let how = (true, true, Unreadable::Fails);
        let version =
            write_update(&mut tx, ctx, def, id, chosen, expected, None, &command, how).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.changed(def, id, "updated");
        Ok(json!({"version": version}))
    }

    /// `op` is the command verb recorded in the log (`create` or `intake`).
    pub(crate) async fn create(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        data: Value,
        op: &str,
    ) -> Result<(String, i64), CommandError> {
        let mut tx = self.begin().await?;
        let command = format!("{}.{op}", def.type_);
        // Dropping `tx` on error rolls back the row, the event and the hook's writes.
        let out = create_in(&mut tx, ctx, def, data, &command).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.changed(def, &out.0, "created");
        Ok(out)
    }

    /// Fails on a stored row nobody can read.
    pub async fn update(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        data: Value,
        expected_version: i64,
        ops: Option<&Value>,
    ) -> Result<i64, CommandError> {
        let fails = Unreadable::Fails;
        self.update_or(ctx, def, id, data, expected_version, ops, fails)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn update_or(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        data: Value,
        expected_version: i64,
        ops: Option<&Value>,
        unreadable: Unreadable,
    ) -> Result<i64, CommandError> {
        let mut tx = self.begin().await?;
        let command = format!("{}.update", def.type_);
        let how = (true, false, unreadable);
        let version = write_update(
            &mut tx,
            ctx,
            def,
            id,
            data,
            expected_version,
            ops,
            &command,
            how,
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.changed(def, id, "updated");
        Ok(version)
    }

    /// Removes a row with no version check and no values in the log: the
    /// event is `<type>.<verb>` with neither payload nor field list (H0-4:
    /// `erased` on request, `purged` by the retention sweep). The entity's
    /// `on_deleted` hook runs in the same transaction, so a module's side
    /// data about the row goes with it. Returns whether a row was there.
    pub async fn remove(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        verb: &str,
        command: &str,
    ) -> anyhow::Result<bool> {
        self.remove_if(ctx, def, id, verb, command, ("1", "")).await
    }

    /// [`remove`](Self::remove), only while `when` still holds of the row: SQL
    /// on the row `t` and its `?1`, asked in the write that deletes.
    pub(crate) async fn remove_if(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        verb: &str,
        command: &str,
        when: (&str, &str),
    ) -> anyhow::Result<bool> {
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        let affected = sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM {} AS t WHERE t.id = ?2 AND {}",
            def.table, when.0
        )))
        .bind(when.1)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if affected == 0 {
            return Ok(false);
        }
        forget_record_lang(&mut tx, id).await?;
        if def.versioned {
            crate::document::erase_in(&mut tx, &def.type_, id).await?;
        }
        let event = format!("{}.{verb}", def.type_);
        eventlog::append(
            &mut tx,
            ctx,
            Some(command),
            NewEvent {
                entity_type: &def.type_,
                entity_id: id,
                event: &event,
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        crate::side_rows::drop_of(&mut tx, &def.side, id).await?;
        (def.on_deleted)(def, &mut tx, ctx, command, id).await?;
        tx.commit().await?;
        self.changed(def, id, verb);
        Ok(true)
    }

    pub(crate) async fn delete(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        expected_version: i64,
    ) -> Result<(), CommandError> {
        let mut tx = self.begin().await?;
        let command = format!("{}.delete", def.type_);
        delete_in(&mut tx, ctx, def, id, expected_version, &command).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.changed(def, id, "deleted");
        Ok(())
    }

    /// What `create` would store, without writing: the same validation and
    /// reference check, none of the module's hooks. A value only a unique
    /// index refuses is found by the write itself.
    pub(crate) async fn dry_create(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        data: Value,
    ) -> Result<Value, CommandError> {
        let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
        let fields = guarded_fields(def, "", &data);
        let mut data = checked_new(&mut conn, ctx, def, data).await?.0;
        keep_program_fields(def, &fields, &mut data, None)?;
        Ok(data)
    }

    /// What `update` would replace and store, without writing.
    pub(crate) async fn dry_update(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        data: Value,
        expected_version: i64,
    ) -> Result<(Value, Value), CommandError> {
        let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
        let fields = guarded_fields(def, "", &data);
        let mut checked =
            checked_update(&mut conn, ctx, def, id, data, false, Unreadable::Anew).await?;
        let (read, lang, phones) = (checked.read, checked.lang, checked.phones);
        if let Some(old) = checked.before.clone().filter(|_| !fields.is_empty()) {
            let was = def.validate(old.clone(), lang, phones);
            let was = was.unwrap_or_else(|_| def.shaped(old, lang, phones));
            keep_program_fields(def, &fields, &mut checked.data, read.then_some(&was))?;
        }
        check_version(&mut conn, def, id, expected_version).await?;
        let before = checked.before.ok_or(CommandError::EntityNotFound)?;
        let before = if read { def.opened(before)? } else { before };
        Ok((before, checked.data))
    }

    /// Refuses writing over a row nobody can read when it is some customer's:
    /// whose, nobody knows, and without an owner it would be found neither for
    /// them nor when their account goes. Deleting it stays open.
    pub(crate) async fn owner_known(&self, def: &EntityDef, id: &str) -> Result<(), CommandError> {
        let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
        match stored_text(&mut conn, def, id)
            .await?
            .as_deref()
            .map(as_record)
        {
            Some(None) => Err(CommandError::Invalid(FieldErrors::root(
                "record.owner_unknown",
                "whose record this is can't be read; it can only be deleted".to_owned(),
            ))),
            _ => Ok(()),
        }
    }

    /// What `delete` would remove, without writing.
    pub(crate) async fn dry_delete(
        &self,
        def: &EntityDef,
        id: &str,
        expected_version: i64,
    ) -> Result<Value, CommandError> {
        let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
        // The order of the write: references first, then the version.
        let stored = stored_text(&mut conn, def, id).await?;
        if stored.is_some() {
            check_unreferenced(&mut conn, def, id).await?;
        }
        check_version(&mut conn, def, id, expected_version).await?;
        let stored = stored.ok_or(CommandError::EntityNotFound)?;
        Ok(serde_json::from_slice(&stored).unwrap_or_default())
    }

    /// IMMEDIATE: takes the write lock up front (see SettingsStore::put:
    /// avoids SQLITE_BUSY_SNAPSHOT).
    /// Every write of the entity store (and `Db::write`) begins here, in the
    /// write queue (`db::begin_write`, #608).
    pub async fn begin(&self) -> Result<crate::db::WriteTx, CommandError> {
        crate::db::begin_write(&self.pool).await
    }
}

/// The language a record was saved in when it is not the site's base
/// language (`record_language`, ADR 0028).
async fn record_lang(tx: &mut SqliteConnection, id: &str) -> anyhow::Result<Option<Lang>> {
    let row: Option<String> =
        sqlx::query_scalar("SELECT lang FROM record_language WHERE target_id = ?")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    Ok(row.and_then(|l| serde_json::from_value(Value::String(l)).ok()))
}

async fn forget_record_lang(tx: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    for table in ["record_language", "translation"] {
        sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE target_id = ?"
        )))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

/// What a phone field takes: the site's country, and whether a number from
/// abroad is taken beside an Iranian one.
async fn phones_in(conn: &mut SqliteConnection) -> anyhow::Result<(Country, bool)> {
    Ok((
        crate::settings::country_in(conn).await?,
        crate::settings::foreign_phones_in(conn).await?,
    ))
}

/// `pt` is a language's address: no page is created at it or renamed to it.
/// One stored under it before then stays editable.
fn refuse_language_slug(
    def: &EntityDef,
    data: &Value,
    before: Option<&Value>,
) -> Result<(), CommandError> {
    if def.type_ != "page" || data["slug"] != "pt" || before.is_some_and(|b| b["slug"] == "pt") {
        return Ok(());
    }
    let mut errors = FieldErrors::default();
    errors.insert(
        "/data/slug".to_owned(),
        "slug".to_owned(),
        "this address belongs to a language".to_owned(),
    );
    Err(CommandError::Invalid(errors))
}

/// The place style keys of a page or a saved piece, while this release only
/// reads them ([`crate::stored_shapes::WRITES_PLACE_KEYS`]). `before`: the data
/// whose keys may be carried over.
pub fn refuse_place_keys(
    def_type: &str,
    data: &Value,
    before: &[Value],
) -> Result<(), CommandError> {
    if def_type != "page" && def_type != "composition" {
        return Ok(());
    }
    let mut errors = FieldErrors::default();
    for (pointer, code) in crate::stored_shapes::refuse_place_writes(data, before) {
        errors.insert(
            format!("/data{pointer}"),
            code.to_owned(),
            "span, span_rows and stay are only read in this release: they cannot be added or \
             changed; removing one is accepted"
                .to_owned(),
        );
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(errors))
    }
}

/// The stored versions of the saved piece `data` names. A new version of a
/// piece is a new row, so what it may carry over is what those rows hold.
pub async fn piece_versions(
    tx: &mut SqliteConnection,
    def: &EntityDef,
    data: &Value,
) -> Result<Vec<Value>, CommandError> {
    if def.type_ != "composition" {
        return Ok(vec![]);
    }
    let rows: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT data FROM {} WHERE json_extract(data, '$.type') = ?",
        def.table
    )))
    .bind(data["type"].as_str().unwrap_or(""))
    .fetch_all(&mut *tx)
    .await
    .map_err(anyhow::Error::from)?;
    Ok(rows
        .iter()
        .filter_map(|r| serde_json::from_str(r).ok())
        .collect())
}

/// What a create would store: the data validated in the record's language
/// with its references checked, then that language and the site's base
/// language. The write and its dry run both call this.
async fn checked_new(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    data: Value,
) -> Result<(Value, Lang, Lang), CommandError> {
    let base = crate::settings::base_lang_in(tx).await?;
    let lang = ctx.lang.unwrap_or(base);
    let phones = phones_in(tx).await?;
    let data = def.validate(def.opened(data)?, lang, phones)?;
    def.may_store(&data)?;
    refuse_language_slug(def, &data, None)?;
    let carried = piece_versions(tx, def, &data).await?;
    refuse_place_keys(&def.type_, &data, &carried)?;
    check_refs(tx, def, &data, None).await?;
    Ok((data, lang, base))
}

/// Which of the two a person keeps of a row that holds both shapes.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Side {
    /// What the program from before the change wrote.
    Older,
    /// What a program of the change had stored.
    Newer,
}

/// An update that passed its checks.
struct Checked {
    /// The stored row it replaces, as this build knows it (`None`: no row); an
    /// empty one in place of a row nobody can read.
    before: Option<Value>,
    /// Whether the stored row could be read.
    read: bool,
    data: Value,
    /// Keys of the stored row that stay on it and that nothing reads.
    kept: Map<String, Value>,
    lang: Lang,
    phones: (Country, bool),
}

/// The program fields `sent` names, when `command` is no command of the
/// type's module (its `create`, `update` and `intake` are the kernel's).
fn guarded_fields(def: &EntityDef, command: &str, sent: &Value) -> Vec<(&'static str, bool)> {
    let own = def.commanded.get().is_some_and(|(_, mine)| {
        let kernels = ["create", "update", "intake"]
            .iter()
            .any(|verb| command == format!("{}.{verb}", def.type_));
        !kernels && mine.iter().any(|c| c == command)
    });
    let fields = if own { &[] } else { def.program_fields };
    let named = |f: &&'static str| (*f, sent.get(*f).is_some());
    fields.iter().map(named).collect()
}

/// Refuses a program field sent with another value than the one it has: in
/// `was`, or for a new row its default. One not sent keeps it.
fn keep_program_fields(
    def: &EntityDef,
    fields: &[(&'static str, bool)],
    data: &mut Value,
    was: Option<&Value>,
) -> Result<(), CommandError> {
    let mut errors = FieldErrors::default();
    for &(field, sent) in fields {
        let kept = match was {
            Some(was) => was.get(field).cloned(),
            None => {
                let mut bare = data.clone();
                bare.as_object_mut().map(|o| o.remove(field));
                (def.canonical)(bare)
                    .ok()
                    .and_then(|d| d.get(field).cloned())
            }
        };
        let kept = kept.unwrap_or(Value::Null);
        if sent && data[field] != kept {
            errors.insert(
                format!("/data/{field}"),
                "field.locked".to_owned(),
                "the program fills this field".to_owned(),
            );
        } else if !sent {
            data[field] = kept;
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(errors))
    }
}

/// What an update does with a stored row nobody can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unreadable {
    /// It fails: a module's own write, whoever runs its command, and a change
    /// of a page piece by piece.
    Fails,
    /// A person writes it anew: `<type>.update` alone.
    Anew,
}

/// What an update would store ([`EntityDef::set_aside`] first). The write
/// and its dry run both call this.
async fn checked_update(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    data: Value,
    over_unreadable: bool,
    unreadable: Unreadable,
) -> Result<Checked, CommandError> {
    let lang = record_lang(tx, id)
        .await?
        .or(ctx.lang)
        .unwrap_or(crate::settings::base_lang_in(tx).await?);
    let phones = phones_in(tx).await?;
    let stored = stored_text(tx, def, id).await?;
    let record = stored.as_deref().map(as_record);
    let read = record != Some(None);
    // A row that is no record ([`as_record`]) has nothing to go by. A person may
    // write it anew, whole and judged like a new one; what names it stays.
    // Nobody else: a program would take "I don't know" for "nothing".
    let by_a_person = ctx.actor.kind == ActorKind::Human && unreadable == Unreadable::Anew;
    let two = stored.as_deref().is_some_and(says_two_things);
    // Erasing and settling carry nothing of it on, so two values are no doubt
    // there: whoever asked to be forgotten is.
    if !read && !by_a_person && !(two && over_unreadable) {
        return Err(match two {
            true => two_values(),
            false => corrupt("only a person may write over it"),
        });
    }
    let mut before = record.map(|r| r.unwrap_or_else(|| json!({})));
    let mut data = data;
    let kept = def.set_aside(before.as_mut(), &mut data);
    let data = def.validate(def.opened(data)?, lang, phones)?;
    def.may_store(&data)?;
    // A row this program cannot read is not saved over. Erasing and settling
    // it need no conversion: nothing of the stored values is carried on. Nor
    // has one that is no record any value to carry.
    let was = match def.converted(before.as_ref().filter(|_| read)) {
        Ok(was) => was,
        Err(_) if over_unreadable => None,
        Err(e) => return Err(e),
    };
    let was = was.as_ref().or(before.as_ref());
    refuse_language_slug(def, &data, was)?;
    refuse_place_keys(&def.type_, &data, was.map_or(&[], std::slice::from_ref))?;
    check_refs(tx, def, &data, was).await?;
    Ok(Checked {
        before,
        read,
        data,
        kept,
        lang,
        phones,
    })
}

/// The record in a stored text, if it is one: an object that says of each thing
/// one value. Of a key said twice SQL reads the first and Rust the last, so
/// where the two differ nobody can tell what such a row says; the same said
/// twice is no doubt.
fn as_record(text: &[u8]) -> Option<Value> {
    struct Once;
    impl<'de> Visitor<'de> for Once {
        type Value = Map<String, Value>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a record")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<Self::Value, A::Error> {
            let mut record = Map::new();
            while let Some((name, value)) = fields.next_entry()? {
                let same = record
                    .get(&name)
                    .is_none_or(|before: &Value| *before == value);
                record.insert(name, value);
                if !same {
                    return Err(serde::de::Error::custom("a key said twice"));
                }
            }
            Ok(record)
        }
    }
    let mut text = serde_json::Deserializer::from_slice(text);
    let record = text.deserialize_map(Once).ok()?;
    text.end().ok()?;
    Some(Value::Object(record))
}

/// An object all the same, so it is no record only because of two values.
fn says_two_things(text: &[u8]) -> bool {
    serde_json::from_slice::<Map<String, Value>>(text).is_ok()
}

/// A program was to write over it. A person can put it right in the record's own
/// form, so this is told by a code with words, not as an error of ours.
fn two_values() -> CommandError {
    CommandError::Invalid(FieldErrors::root(
        "record.two_values",
        "the stored record says two things of one field; save it in its own form first".to_owned(),
    ))
}

fn corrupt(why: impl std::fmt::Display) -> CommandError {
    CommandError::Other(anyhow!("stored entity corrupt: {why}"))
}

/// Refuses a version that is not the stored one, as the guarded write does.
async fn check_version(
    tx: &mut SqliteConnection,
    def: &EntityDef,
    id: &str,
    expected_version: i64,
) -> Result<(), CommandError> {
    match conflict_or_missing(tx, def, id).await {
        CommandError::EntityConflict { current } if current == expected_version => Ok(()),
        e => Err(e),
    }
}

/// The create on the caller's transaction (which holds the write lock):
/// validation, reference check, row, event (as `command`), `on_created`.
pub async fn create_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    data: Value,
    command: &str,
) -> Result<(String, i64), CommandError> {
    let fields = guarded_fields(def, command, &data);
    let (mut data, lang, base) = checked_new(tx, ctx, def, data).await?;
    keep_program_fields(def, &fields, &mut data, None)?;
    let mut filled = data.clone();
    (def.fill)(def, tx, ctx, command, None, &mut filled).await?;
    if filled != data {
        data = checked_new(tx, ctx, def, filled).await?.0;
    }
    let text = serde_json::to_string(&data).map_err(|e| anyhow!(e))?;
    let id = ctx.ids.new_id();
    let now = crate::clock::to_db(ctx.clock.now());
    sqlx::query(AssertSqlSafe(format!(
        "INSERT INTO {} (id, data, version, search_key, created_at, updated_at, created_by, updated_by)
         VALUES (?, ?, 1, ?, ?, ?, ?, ?)",
        def.table
    )))
    .bind(&id)
    .bind(&text)
    .bind(def.key_of(&data))
    .bind(&now)
    .bind(&now)
    .bind(&ctx.actor.sub)
    .bind(&ctx.actor.sub)
    .execute(&mut *tx)
    .await
    .map_err(|e| write_error(def, e))?;
    if lang != base {
        sqlx::query("INSERT INTO record_language (target_id, lang) VALUES (?, ?)")
            .bind(&id)
            .bind(lang.as_str())
            .execute(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
    }
    append(
        tx,
        ctx,
        def,
        "created",
        &id,
        None,
        Some(data.clone()),
        command,
    )
    .await?;
    record_version(tx, ctx, def, &id, 1, &data, None).await?;
    (def.on_created)(def, tx, ctx, command, &id, &data).await?;
    def.stamp(tx, &id).await?;
    Ok((id, 1))
}

/// The update on the caller's transaction; `on_updated` runs last. `ops`
/// are the change's operations, kept with a versioned entity's version.
#[allow(clippy::too_many_arguments)]
pub async fn update_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    data: Value,
    expected_version: i64,
    ops: Option<&Value>,
    command: &str,
) -> Result<i64, CommandError> {
    let how = (true, false, Unreadable::Fails);
    write_update(tx, ctx, def, id, data, expected_version, ops, command, how).await
}

/// [`update_in`] for erasing: the row keeps no key that the type does not
/// have, since one that a newer version wrote may name a person, and a
/// versioned row loses the versions stored before.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn forget_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    data: Value,
    expected_version: i64,
    command: &str,
) -> Result<i64, CommandError> {
    write_update(
        tx,
        ctx,
        def,
        id,
        data,
        expected_version,
        None,
        command,
        (false, false, Unreadable::Fails),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn write_update(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    data: Value,
    expected_version: i64,
    ops: Option<&Value>,
    command: &str,
    // Whether unknown keys stay, whether a person is settling the row, and what
    // to do with one nobody can read.
    (keep, settling, unreadable): (bool, bool, Unreadable),
) -> Result<i64, CommandError> {
    // Neither an erase nor a settling carries the stored row's values on.
    let over = !keep || settling;
    let fields = guarded_fields(def, command, &data);
    let Checked {
        before,
        read,
        mut data,
        kept,
        lang,
        phones,
    } = checked_update(tx, ctx, def, id, data, over, unreadable).await?;
    // For the hooks: as it was, shaped as `data` is, so an untouched field is
    // equal. Of a row nobody can read an empty one, never none: that would be
    // a creation, where a rule on what only a program fills lets it be filled.
    // A row erased may be one this program cannot read: then it is as stored.
    let old = def.converted(before.as_ref()).ok().flatten();
    let was = old.or_else(|| before.clone()).map(|old| {
        let shape = move || {
            let valid = def.validate(old.clone(), lang, phones);
            valid.unwrap_or_else(|_| def.shaped(old, lang, phones))
        };
        LazyLock::new(Box::new(shape) as Box<dyn FnOnce() -> Value + Send + '_>)
    });
    let was = was.as_ref().map(|w| w as &Before);
    if let Some(was) = was.filter(|_| !fields.is_empty()) {
        // A row nobody can read had no value to keep: judged as a new one.
        let was: Option<&Value> = if read { Some(was) } else { None };
        keep_program_fields(def, &fields, &mut data, was)?;
    }
    let mut filled = data.clone();
    (def.fill)(def, tx, ctx, command, was, &mut filled).await?;
    if filled != data {
        data = checked_update(tx, ctx, def, id, filled, over, unreadable)
            .await?
            .data;
    }
    // The row and its version hold the kept keys; the event, the hooks and
    // the checks above do not see them.
    let mut whole = data.clone();
    if let Some(whole) = whole.as_object_mut() {
        for (key, value) in kept.into_iter().filter(|_| keep) {
            whole.entry(key).or_insert(value);
        }
    }
    let text = serde_json::to_string(&whole).map_err(|e| anyhow!(e))?;
    let now = crate::clock::to_db(ctx.clock.now());
    let new_version = expected_version + 1;
    let affected = sqlx::query(AssertSqlSafe(format!(
        "UPDATE {} SET data = ?, version = ?, search_key = ?, updated_at = ?, updated_by = ?
         WHERE id = ? AND version = ?",
        def.table
    )))
    .bind(&text)
    .bind(new_version)
    .bind(def.key_of(&data))
    .bind(&now)
    .bind(&ctx.actor.sub)
    .bind(id)
    .bind(expected_version)
    .execute(&mut *tx)
    .await
    .map_err(|e| write_error(def, e))?
    .rows_affected();
    if affected == 0 {
        return Err(conflict_or_missing(tx, def, id).await);
    }
    append(
        tx,
        ctx,
        def,
        "updated",
        id,
        before.filter(|_| read),
        Some(data.clone()),
        command,
    )
    .await?;
    if !keep && def.versioned {
        crate::document::erase_in(tx, &def.type_, id).await?;
    }
    record_version(tx, ctx, def, id, new_version, &whole, ops).await?;
    (def.on_updated)(def, tx, ctx, command, id, was, &data).await?;
    def.stamp(tx, id).await?;
    Ok(new_version)
}

/// The delete on the caller's transaction; refused while referenced;
/// `on_deleted` runs last.
pub async fn delete_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    expected_version: i64,
    command: &str,
) -> Result<(), CommandError> {
    // Deleting is the way out of a row whose text is no JSON: it goes too, and
    // its event says nothing of what it held.
    let stored = stored_text(tx, def, id).await?;
    if stored.is_some() {
        check_unreferenced(tx, def, id).await?;
    }
    let before = stored.and_then(|text| serde_json::from_slice(&text).ok());
    let affected = sqlx::query(AssertSqlSafe(format!(
        "DELETE FROM {} WHERE id = ? AND version = ?",
        def.table
    )))
    .bind(id)
    .bind(expected_version)
    .execute(&mut *tx)
    .await
    .map_err(anyhow::Error::from)?
    .rows_affected();
    if affected == 0 {
        return Err(conflict_or_missing(tx, def, id).await);
    }
    forget_record_lang(tx, id).await?;
    if def.versioned {
        crate::document::erase_in(tx, &def.type_, id).await?;
    }
    append(tx, ctx, def, "deleted", id, before, None, command).await?;
    crate::side_rows::drop_of(tx, &def.side, id).await?;
    (def.on_deleted)(def, tx, ctx, command, id).await?;
    Ok(())
}

/// The document version of a save, for a [`Entity::VERSIONED`] entity:
/// the stored `data` at the row's new version, in the save's transaction.
async fn record_version(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    version: i64,
    data: &Value,
    ops: Option<&Value>,
) -> anyhow::Result<()> {
    if !def.versioned {
        return Ok(());
    }
    let w = crate::document::DocWrite {
        kind: &def.type_,
        id,
        version,
        body: data,
        ops,
    };
    crate::document::record_in(tx, ctx, w).await
}

/// A unique violation on an index named `<table>_<field>_uq` (the convention
/// migrations follow for a unique entity field) becomes a field error
/// `/data/<field>` with code `<field>.taken`; anything else stays internal.
fn write_error(def: &EntityDef, e: sqlx::Error) -> CommandError {
    // A module's trigger names a field that is not edited by hand.
    if let Some(db) = e.as_database_error()
        && let Some(field) = db.message().strip_prefix("field.locked:")
    {
        let mut errors = FieldErrors::default();
        errors.insert(
            format!("/data/{field}"),
            "field.locked".to_owned(),
            format!("{field} is not edited by hand"),
        );
        return CommandError::Invalid(errors);
    }
    if let Some(db) = e.as_database_error()
        && db.is_unique_violation()
        && let Some(index) = db.message().split("index '").nth(1)
        && let Some(index) = index.split('\'').next()
        && let Some(field) = index
            .strip_prefix(&format!("{}_", def.table))
            .and_then(|r| r.strip_suffix("_uq"))
    {
        let mut errors = FieldErrors::default();
        errors.insert(
            format!("/data/{field}"),
            format!("{field}.taken"),
            format!("{field} is already taken"),
        );
        return CommandError::Invalid(errors);
    }
    CommandError::Other(e.into())
}

/// What is stored, as bytes: a row that is no text can then be judged and
/// deleted too, in place of an error of the database's.
async fn stored_text(
    tx: &mut sqlx::SqliteConnection,
    def: &EntityDef,
    id: &str,
) -> Result<Option<Vec<u8>>, CommandError> {
    let text = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT CAST(data AS BLOB) FROM {} WHERE id = ?",
        def.table
    )))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await;
    Ok(text.map_err(anyhow::Error::from)?)
}

/// After a version-guarded write touched no row: the row is gone, or newer.
async fn conflict_or_missing(
    tx: &mut sqlx::SqliteConnection,
    def: &EntityDef,
    id: &str,
) -> CommandError {
    match sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
        "SELECT version FROM {} WHERE id = ?",
        def.table
    )))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(current)) => CommandError::EntityConflict { current },
        Ok(None) => CommandError::EntityNotFound,
        Err(e) => CommandError::Other(e.into()),
    }
}

#[allow(clippy::too_many_arguments)]
async fn append(
    tx: &mut sqlx::SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    verb: &str,
    id: &str,
    before: Option<Value>,
    after: Option<Value>,
    command: &str,
) -> Result<(), CommandError> {
    // The data write above already holds the write lock, so the chain cannot fork.
    // `before` is logged as it was stored; what changed is told between two
    // values of one shape, or a first save would name what nobody changed.
    let was = def.converted(before.as_ref()).ok().flatten();
    let told = was.map(|w| eventlog::safe_payload(&def.audit_values, Some(w), after.clone()).2);
    let (before, after, changed) = eventlog::safe_payload(&def.audit_values, before, after);
    let changed = told.unwrap_or(changed);
    let event = format!("{}.{verb}", def.type_);
    eventlog::append(
        tx,
        ctx,
        Some(command),
        NewEvent {
            entity_type: &def.type_,
            entity_id: id,
            event: &event,
            before,
            after,
            changed,
        },
    )
    .await?;
    Ok(())
}

/// Top-level properties marked `x-agent: true`, in name order. A name that
/// is not a plain identifier is left out: the generated search builds a
/// JSON path from it.
fn money_fields(schema: &Value) -> Vec<String> {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return vec![];
    };
    let mut out: Vec<String> = props
        .iter()
        .filter(|(_, p)| p.get("x-money").and_then(Value::as_bool) == Some(true))
        .map(|(k, _)| k.clone())
        .collect();
    out.sort();
    out
}

fn agent_fields(schema: &Value) -> Vec<String> {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return vec![];
    };
    let mut out: Vec<String> = props
        .iter()
        .filter(|(k, p)| {
            p.get("x-agent").and_then(Value::as_bool) == Some(true) && is_identifier(k)
        })
        .map(|(k, _)| k.clone())
        .collect();
    out.sort();
    out
}

/// Names of the schema's top-level properties whose `x-type` is `ty`,
/// looking through `Option` wrappers (`anyOf`/`oneOf` with `null`).
fn fields_of_type(schema: &Value, ty: &str) -> Vec<String> {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return vec![];
    };
    props
        .iter()
        .filter(|(_, p)| {
            p.get("x-type").and_then(Value::as_str) == Some(ty)
                || ["anyOf", "oneOf"].iter().any(|k| {
                    p.get(*k).and_then(Value::as_array).is_some_and(|alts| {
                        alts.iter()
                            .any(|a| a.get("x-type").and_then(Value::as_str) == Some(ty))
                    })
                })
        })
        .map(|(k, _)| k.clone())
        .collect()
}

/// `(name, value)` of the schema's top-level properties carrying the string
/// annotation `key` (e.g. `x-ref`), looking through `Option` wrappers.
fn fields_with(schema: &Value, key: &str) -> Vec<(String, String)> {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return vec![];
    };
    props
        .iter()
        .filter_map(|(k, p)| {
            let direct = p.get(key).and_then(Value::as_str);
            let wrapped = || {
                ["anyOf", "oneOf"].iter().find_map(|w| {
                    p.get(*w)
                        .and_then(Value::as_array)?
                        .iter()
                        .find_map(|a| a.get(key).and_then(Value::as_str))
                })
            };
            direct.or_else(wrapped).map(|v| (k.clone(), v.to_owned()))
        })
        .collect()
}
