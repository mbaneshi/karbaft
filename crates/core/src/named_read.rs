//! A named read: what one module lets another read of it, by name. The owner
//! declares it with `ModuleBuilder::named_read`; the reader says the name
//! under `asks` in its manifest and asks with `Read::ask`.
//! Neither names the other's crate, tables or fields.
//!
//! ```ignore
//! m.named_read(
//!     NamedRead::new("licenses.one")
//!         .value("licence").gives(&["id", "title", "issuer"])
//!         .rows("items").gives(&["kind", "seq", "label"])
//!         .narrow_by(&["id"])
//!         .load(|read, asked| Box::pin(one(read, asked))),
//! );
//! ```
//!
//! No person's right is asked: the owner chose what leaves, the reader said
//! in its manifest that it takes it. What it then shows, it answers for.
//! One with `screen` is a dashboard read too: `GET /v1/reads/{name}`. A page
//! must know how each field is shown, so its parts say `of` a type with the
//! words a record has, in place of `gives`:
//!
//! ```ignore
//! #[derive(Serialize, JsonSchema)]
//! struct Owing {
//!     #[schemars(extend("x-label" = "مانده", "x-money" = true))]
//!     owed_rial: i64,
//! }
//! // .rows("owing").of::<Owing>()
//! ```
//!
//! One with `mine` in place of `screen` is a person's own: its load says
//! `read.me()` and narrows by the id it is given (F, FD-87). The kernel gives
//! no answer of a load that did not ask, refuses whoever is not a signed-in
//! person, and lets no module name it under `asks`. That the load does narrow
//! by the id only a test with two people shows: each such read has one.

use crate::auth::ActorKind;
use crate::command::CommandError;
use crate::ctx::Ctx;
use crate::definition::check_schema;
use crate::entity::EntityDef;
use crate::manifest::Manifest;
use crate::module_db::{Answers, Groups, Me, Own, Read};
use crate::record_type::{Commanded, Kin};
use crate::side_table::SideTable;
use anyhow::{Context, anyhow, bail, ensure};
use schemars::JsonSchema;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::{future::Future, pin::Pin};

type Answer<'a> = Pin<Box<dyn Future<Output = Result<Value, CommandError>> + Send + 'a>>;

/// Makes the answer: one object, a key for each part, with every given field
/// (`null` when there is none). A value that was not found is `null`, rows
/// that were not are `[]`. It gets a [`Read`] with the owner's records and
/// what the reader narrowed by, writes nothing, and cannot ask in turn.
type Load = for<'a> fn(&'a mut Read, Value) -> Answer<'a>;

type Fields = &'static [&'static str];

pub struct NamedRead {
    name: &'static str,
    parts: Vec<Part>,
    narrow: Fields,
    load: Option<Load>,
    screen: Option<(&'static str, &'static str)>,
    mine: bool,
    program: bool,
}

struct Part {
    key: &'static str,
    rows: bool,
    /// The fields given.
    fields: Vec<String>,
    /// How each is shown, where the part is `of` a type.
    schema: Option<Value>,
}

impl NamedRead {
    /// `name`: `<module>.<name>`. It is kept for good; a changed meaning is a
    /// new name.
    pub fn new(name: &'static str) -> NamedRead {
        let (parts, narrow, load) = (Vec::new(), &[], None);
        NamedRead {
            name,
            parts,
            narrow,
            load,
            screen: None,
            mine: false,
            program: false,
        }
    }

    /// A part that is one object.
    pub fn value(self, key: &'static str) -> NamedRead {
        self.part(key, false)
    }

    /// A part that is rows.
    pub fn rows(self, key: &'static str) -> NamedRead {
        self.part(key, true)
    }

    fn part(mut self, key: &'static str, rows: bool) -> NamedRead {
        let (fields, schema) = (Vec::new(), None);
        self.parts.push(Part {
            key,
            rows,
            fields,
            schema,
        });
        self
    }

    /// The fields of the part before it that another module gets, whatever
    /// else `load` answers. A read with a screen says [`NamedRead::of`].
    pub fn gives(mut self, fields: Fields) -> NamedRead {
        self.last().fields = fields.iter().map(|f| (*f).to_owned()).collect();
        self
    }

    /// The fields of the part before it are `T`'s, with the words that say how
    /// each is shown. What `load` answers for the part is a `T`. A field whose
    /// type is an enum needs `#[schemars(inline)]` on that enum, as in a record,
    /// or it is "not one plain value".
    pub fn of<T: JsonSchema>(mut self) -> NamedRead {
        let schema = serde_json::to_value(schemars::schema_for!(T)).expect("schema serializes");
        let part = self.last();
        let fields = schema["properties"].as_object().into_iter().flatten();
        part.fields = fields.map(|(name, _)| name.clone()).collect();
        part.schema = Some(schema);
        self
    }

    fn last(&mut self) -> &mut Part {
        let part = self.parts.last_mut().expect("gives and of follow a part");
        let (name, key) = (self.name, part.key);
        assert!(part.fields.is_empty(), "{name}: {key} gives twice");
        part
    }

    /// What a reader may narrow by, each to one text, number or yes/no.
    pub fn narrow_by(mut self, names: Fields) -> NamedRead {
        self.narrow = names;
        self
    }

    pub fn load(mut self, load: Load) -> NamedRead {
        self.load = Some(load);
        self
    }

    /// The program alone asks it: a module that says it does stops the start.
    pub fn for_the_program(mut self) -> NamedRead {
        self.program = true;
        self
    }

    /// A dashboard read too, for a person who holds `right`. A filter's value
    /// from the address is always text (`"3"`, not 3).
    pub fn screen(mut self, label: &'static str, right: &'static str) -> NamedRead {
        self.screen = Some((label, right));
        self
    }

    /// [`NamedRead::screen`], of the asker's own rows: the load says
    /// [`Read::me`].
    pub fn mine(mut self, label: &'static str, right: &'static str) -> NamedRead {
        self.mine = true;
        self.screen(label, right)
    }

    /// What the server lists of a read with a screen: the fields of its one
    /// value, and each of its rows by name.
    fn listed(&self, owner: &str) -> anyhow::Result<Option<ScreenRead>> {
        let Some((label, right)) = self.screen else {
            return Ok(None);
        };
        let one = self.parts.iter().filter(|p| !p.rows).count() <= 1;
        ensure!(one, "named read {}: two values", self.name);
        let mut parts = Map::new();
        for p in &self.parts {
            let shown = p.schema.as_ref();
            let shown = shown.context("shown on a screen: say `of` a type, not `gives`");
            let shown = shown.and_then(|s| words(s).map(|()| s));
            let shown = shown.with_context(|| format!("named read {}: {}", self.name, p.key))?;
            parts.insert(p.key.to_owned(), json!({"list": p.rows, "schema": shown}));
        }
        let of = |p: &Part| {
            if p.rows {
                vec![p.key.to_owned()]
            } else {
                p.fields.clone()
            }
        };
        Ok(Some(ScreenRead {
            owner: owner.to_owned(),
            name: self.name,
            label,
            right,
            fields: self.parts.iter().flat_map(of).collect(),
            filters: self.narrow,
            mine: self.mine,
            parts: parts.into(),
        }))
    }

    /// What is given of `answer`. A given field that is not there is an error.
    fn given(&self, answer: &Value) -> anyhow::Result<Value> {
        let mut out = Map::new();
        for p in &self.parts {
            let (key, rows, gives) = (p.key, p.rows, &p.fields);
            let cut = |v: &Value| -> anyhow::Result<Value> {
                let of = |f: &String| Some((f.clone(), v.get(f).filter(|v| plain(v))?.clone()));
                let cut: Map<_, _> = gives.iter().filter_map(of).collect();
                ensure!(
                    cut.len() == gives.len(),
                    "{key}: a field is missing or not plain"
                );
                Ok(cut.into())
            };
            let part = match &answer[key] {
                Value::Array(all) if rows => all.iter().map(cut).collect::<Result<_, _>>()?,
                Value::Null if !rows && answer.get(key).is_some() => Value::Null,
                one if !rows => cut(one)?,
                _ => bail!("{key}: not rows"),
            };
            out.insert(key.to_owned(), part);
        }
        Ok(out.into())
    }
}

/// One dashboard read, as the server lists it among those a screen names.
pub struct ScreenRead {
    pub owner: String,
    pub name: &'static str,
    pub label: &'static str,
    pub right: &'static str,
    pub fields: Vec<String>,
    pub filters: Fields,
    /// Of the asker's own rows ([`NamedRead::mine`]).
    pub mine: bool,
    /// By key: `{list, schema}`, the schema with a record's words.
    pub parts: Value,
}

/// Each field of a shown part is one plain value and has its label, and the
/// words are those a record may use.
fn words(schema: &Value) -> anyhow::Result<()> {
    if let Some(e) = check_schema(schema).first() {
        bail!("{e}");
    }
    for (name, field) in schema["properties"].as_object().into_iter().flatten() {
        let types = match &field["type"] {
            Value::Array(all) => all.clone(),
            one => vec![one.clone()],
        };
        let single = |t: &Value| t.is_string() && t != "object" && t != "array";
        ensure!(types.iter().all(single), "{name}: not one plain value");
        let label = field["x-label"].as_str().unwrap_or_default().trim();
        ensure!(!label.is_empty(), "{name}: no x-label");
        // The page would get the value all the same: leave the field out.
        ensure!(
            field.get("x-hidden").is_none(),
            "{name}: x-hidden in a read"
        );
    }
    Ok(())
}

/// The owner the kernel's own reads are listed under. It is no module: no
/// switch turns it off.
pub(crate) const KERNEL: &str = "kernel";

pub(crate) type Answering = dyn Fn(&str, bool) -> bool + Send + Sync;

/// The kernel's own reads, `kernel.<name>`: a closed list this file does not
/// know.
#[async_trait::async_trait]
pub(crate) trait OwnReads: Send + Sync {
    /// Whether a module may ask `name`.
    fn has(&self, name: &str) -> bool;
    /// Those a dashboard shows, declared as a module's are, with no `load`:
    /// no module asks them.
    fn screens(&self) -> Vec<NamedRead>;
    /// The rights of those screens that no command asks for.
    fn rights(&self) -> &'static [&'static str] {
        &[]
    }
    async fn answer(
        &self,
        read: &mut Read,
        name: &str,
        narrow: Value,
        on: &Answering,
    ) -> Result<Value, CommandError>;
}

/// What one module brings: its manifest, its reads and what is its own.
pub(crate) type Brought<'a> = (
    &'a Manifest,
    Vec<NamedRead>,
    (Vec<EntityDef>, Vec<SideTable>, Groups),
);

/// Every named read of the build and who asks it.
pub struct Reads {
    /// By name, with the owner.
    all: HashMap<&'static str, (String, NamedRead)>,
    /// `(asker, read)`, and whether the asker's pages show the owner's rows.
    asks: HashMap<(String, String), bool>,
    own: HashMap<String, Own>,
    on: Box<Answering>,
    kernel: Box<dyn OwnReads>,
}

impl Reads {
    /// `on`: whether a module answers, and to one whose pages show its rows.
    /// An error stops the start.
    pub(crate) fn new<'a>(
        modules: impl Iterator<Item = Brought<'a>>,
        kernel: Box<dyn OwnReads>,
        on: impl Fn(&str, bool) -> bool + Send + Sync + 'static,
    ) -> anyhow::Result<Arc<Reads>> {
        let (mut all, mut asks, mut own) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (m, reads, (records, tables, groups)) in modules {
            for r in reads {
                let name = r.name;
                let gives = !r.parts.is_empty() && r.parts.iter().all(|p| !p.fields.is_empty());
                ensure!(
                    name.split('.').next() == Some(&m.id),
                    "named read {name}: not of {}",
                    m.id
                );
                ensure!(
                    gives && r.load.is_some(),
                    "named read {name}: gives or loads nothing"
                );
                r.listed(&m.id)?;
                let twice = all.insert(name, (m.id.clone(), r)).is_some();
                ensure!(!twice, "named read {name}: twice");
            }
            for name in &m.asks {
                let owner = name.split('.').next().unwrap_or_default();
                ensure!(owner != m.id, "module {owner} asks itself {name}");
                let shown = m.reads.iter().any(|r| r == owner);
                asks.insert((m.id.clone(), name.clone()), shown);
            }
            let kin: Arc<[Kin]> = records.iter().map(|d| Kin::of(d.record_type())).collect();
            let commanded: Arc<Commanded> = Arc::default();
            let records = records.into_iter().map(|mut def| {
                def.kin = kin.clone();
                def.commanded = commanded.clone();
                Arc::new(def)
            });
            own.insert(m.id.clone(), (records.collect(), tables, commanded, groups));
        }
        for (asker, name) in asks.keys() {
            let own_only = all.get(name.as_str()).is_some_and(|(_, r)| r.mine);
            ensure!(
                !own_only,
                "module {asker} asks {name}: a person's own read is asked by no module"
            );
            let absent = name.split_once('.').is_some_and(|n| !own.contains_key(n.0));
            let known = match name.starts_with("kernel.") {
                true => kernel.has(name),
                false => absent || all.contains_key(name.as_str()),
            };
            ensure!(known, "module {asker} asks {name}: no such read");
            let closed = all.get(name.as_str()).is_some_and(|(_, r)| r.program);
            ensure!(
                !closed,
                "module {asker} asks {name}: the program alone does"
            );
        }
        for r in kernel.screens() {
            ensure!(!kernel.has(r.name), "{}: for a module or a screen", r.name);
            // `screen` answers the kernel's on a way that asks nobody's name.
            ensure!(!r.mine, "{}: the kernel has no read of one's own", r.name);
            ensure!(r.listed(KERNEL)?.is_some(), "{}: no screen", r.name);
        }
        let on = Box::new(on);
        Ok(Arc::new(Reads {
            all,
            asks,
            own,
            on,
            kernel,
        }))
    }

    pub(crate) fn own(&self, module: &str) -> Own {
        self.own.get(module).cloned().unwrap_or_default()
    }
}

impl Reads {
    pub fn screens(&self) -> Vec<ScreenRead> {
        let all = self.all.values();
        let kernels = self.kernel.screens();
        let kernels = kernels.iter().map(|r| r.listed(KERNEL));
        all.map(|(owner, r)| r.listed(owner))
            .chain(kernels)
            .filter_map(|r| r.expect("checked at the start"))
            .collect()
    }

    /// The reads whose name ends so, in the order of their names.
    pub fn names_ending(&self, end: &str) -> Vec<&'static str> {
        let mut names: Vec<_> = self.all.values().map(|(_, r)| r.name).collect();
        names.retain(|name| name.ends_with(end));
        names.sort_unstable();
        names
    }

    /// What a screen gets. The caller has asked the person's right. It names
    /// nobody, so a read of one's own refuses it, and one for people only.
    pub async fn load_screen(
        &self,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        self.screen(None, pool, name, narrow).await
    }

    /// [`Reads::load_screen`] for the person of `ctx`.
    pub async fn load_screen_as(
        &self,
        ctx: &Ctx,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        self.screen(Some(ctx), pool, name, narrow).await
    }

    async fn screen(
        &self,
        ctx: Option<&Ctx>,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        let none = || CommandError::NotFound(name.to_owned());
        // A customer is a visitor to the dashboard; an agent, a key and a job
        // are no person.
        let person = ctx.filter(|c| c.actor.kind == ActorKind::Human);
        // The members are never an agent's to read, whatever its rights.
        if name == "kernel.members" && person.is_none() {
            let reason = format!("{name} is for people only");
            return Err(CommandError::Forbidden { reason });
        }
        let mut read = Read::begin(pool).await?;
        if name.starts_with("kernel.") {
            let all = self.kernel.screens();
            let r = all.iter().find(|r| r.name == name).ok_or_else(none)?;
            let on = self.on.as_ref();
            let answer = self.kernel.answer(&mut read, name, narrow, on).await?;
            return Ok(r.given(&answer).context(r.name)?);
        }
        let found = self.all.get(name);
        let (owner, r) = found.filter(|(_, r)| r.screen.is_some()).ok_or_else(none)?;
        read.hand.0 = self.own(owner);
        // The server has asked the person's right.
        read.sees = crate::record_type::Sees::All;
        if r.mine {
            let person = person.ok_or_else(|| {
                let reason = format!("{name}: a signed-in person reads their own");
                CommandError::Forbidden { reason }
            })?;
            read.me = Some(Me {
                id: person.actor.sub.clone(),
                now: person.clock.now(),
            });
        }
        let answer = r.load.expect("checked at the start")(&mut read, narrow).await?;
        if r.mine && !read.asked_me {
            let fault = anyhow!("{name}: its load did not say read.me(), so nothing is given");
            return Err(fault.into());
        }
        Ok(r.given(&answer).context(r.name)?)
    }

    /// Whether the program may ask `name` and tell it all these `words`: a
    /// read for the program alone, or none because its owner is not here.
    pub fn answers_program(&self, name: &str, words: &[&str]) -> bool {
        let owner = name.split('.').next().unwrap_or_default();
        let fits = |r: &NamedRead| r.program && words.iter().all(|w| r.narrow.contains(w));
        !self.own.contains_key(owner) || self.all.get(name).is_some_and(|(_, r)| fits(r))
    }

    /// Every read with a screen names a right that `exists`, so a misspelt one
    /// does not pass unseen by the owner, who holds them all.
    pub(crate) fn checked<F: Fn(&str) -> bool>(&self, exists: F) -> anyhow::Result<F> {
        let kernels = self.kernel.screens();
        let all = self.all.iter().map(|(name, (_, r))| (*name, r));
        for (name, r) in all.chain(kernels.iter().map(|r| (r.name, r))) {
            if let Some((_, right)) = r.screen {
                let known = self.kernel.rights().contains(&right) || exists(right);
                ensure!(known, "named read {name}: no right {right:?}");
            }
        }
        Ok(exists)
    }
}

/// A text, a number, yes/no or nothing: what is in it can be listed.
fn plain(v: &Value) -> bool {
    !v.is_object() && !v.is_array()
}

#[async_trait::async_trait]
impl Answers for Reads {
    fn public(&self, type_: &str) -> Option<bool> {
        let mut defs = self.own.values().flat_map(|own| &own.0);
        defs.find(|d| d.type_ == type_).map(|d| d.public.is_some())
    }

    async fn answer(
        &self,
        read: &mut Read,
        asker: &str,
        name: &str,
        narrow: Value,
    ) -> Result<Option<Value>, CommandError> {
        let Some(shown) = self.asks.get(&(asker.to_owned(), name.to_owned())) else {
            return Err(anyhow!("module {asker} does not say that it asks {name}").into());
        };
        if name.starts_with("kernel.") {
            let on = self.on.as_ref();
            let kernel = self.kernel.answer(read, name, narrow, on);
            return kernel.await.map(Some);
        }
        let found = self.all.get(name);
        let Some((owner, r)) = found.filter(|(owner, _)| (self.on)(owner, *shown)) else {
            return Ok(None);
        };
        self.loaded(owner, r, read, narrow).await.map(Some)
    }
}

impl Reads {
    /// The read is the owner's while it loads, and it asks nobody; after an
    /// error too it is the asker's again.
    async fn loaded(
        &self,
        owner: &str,
        r: &NamedRead,
        read: &mut Read,
        narrow: Value,
    ) -> Result<Value, CommandError> {
        let known =
            |(k, v): (&String, &Value)| r.narrow.contains(&k.as_str()) && plain(v) && !v.is_null();
        if !narrow.as_object().is_some_and(|n| n.iter().all(known)) {
            return Err(anyhow!("{}: narrowed by {:?}, each plain", r.name, r.narrow).into());
        }
        let theirs = (self.own(owner), None);
        let mine = std::mem::replace(&mut read.hand, theirs);
        let answer = r.load.expect("checked at the start")(read, narrow).await;
        read.hand = mine;
        Ok(r.given(&answer?).context(r.name)?)
    }

    /// For the host's own programs and tools, never a module: the named read
    /// `name`, narrowed as in [`Read::ask`], whether its owner is switched on
    /// or off. `None`: it is not in this build.
    pub async fn ask_as_host(
        &self,
        read: &mut Read,
        name: &str,
        narrow: Value,
    ) -> Result<Option<Value>, CommandError> {
        let owner = name.split('.').next().unwrap_or_default();
        if !self.own.contains_key(owner) {
            return Ok(None);
        }
        let found = self.all.get(name);
        let (owner, r) = found.ok_or_else(|| anyhow!("{name}: no such read"))?;
        self.loaded(owner, r, read, narrow).await.map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kernel screen with a right nobody has; `true` makes it one's own.
    struct Typo(bool);

    #[async_trait::async_trait]
    impl OwnReads for Typo {
        fn has(&self, _: &str) -> bool {
            false
        }

        fn screens(&self) -> Vec<NamedRead> {
            #[derive(JsonSchema)]
            #[allow(dead_code)]
            struct One {
                #[schemars(extend("x-label" = "n"))]
                n: i64,
            }
            let read = NamedRead::new("kernel.typo").value("one").of::<One>();
            vec![match self.0 {
                true => read.mine("p", "persn:read"),
                false => read.screen("p", "persn:read"),
            }]
        }

        async fn answer(
            &self,
            _: &mut Read,
            _: &str,
            _: Value,
            _: &Answering,
        ) -> Result<Value, CommandError> {
            Ok(Value::Null)
        }
    }

    #[test]
    fn a_kernel_screen_with_a_made_up_right_is_refused() {
        let reads = Reads::new(std::iter::empty(), Box::new(Typo(false)), |_, _| true);
        let reads = reads.expect("the reads build");
        let e = reads.checked(|right| right == "person:read").err();
        let e = format!("{:#}", e.expect("the start must stop"));
        assert!(e.contains("kernel.typo") && e.contains("persn:read"), "{e}");
    }

    /// It would answer everybody the same, and nobody would see it.
    #[test]
    fn a_kernel_screen_of_ones_own_is_refused() {
        let reads = Reads::new(std::iter::empty(), Box::new(Typo(true)), |_, _| true);
        let e = format!("{:#}", reads.err().expect("the start must stop"));
        assert!(e.contains("kernel.typo") && e.contains("one's own"), "{e}");
    }
}
