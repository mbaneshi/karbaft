//! A site's piece library (UI primitives stage 5c, ADR 0039): the entity
//! `composition`, one row per (type, version), never edited; the commands
//! `composition.save` and `composition.remove`; the registry loaded from it.
//! The generic `composition.create`, `.update` and `.delete` stay, made safe
//! by the hooks: create is checked like save, update is refused, delete is
//! refused while a page or a piece pins the version.

use super::composition::{self, LIB_PREFIX, PieceDef, check_body, check_cycles};
use super::page::Page;
use crate::command::{Autonomy, Command, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{self, Entity, EntityDef, EntityStore};
use async_trait::async_trait;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::borrow::Cow;
use std::sync::Arc;

/// One stored piece version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Composition(pub PieceDef);

impl JsonSchema for Composition {
    fn schema_name() -> Cow<'static, str> {
        "Composition".into()
    }
    fn json_schema(g: &mut SchemaGenerator) -> Schema {
        let mut s = PieceDef::json_schema(g);
        let order = ["label", "type", "version", "region", "hint", "description"];
        let rest = ["schema", "variants", "slots", "fixtures"];
        s.insert("x-order".into(), json!([&order[..], &rest[..]].concat()));
        s.insert("x-icon".into(), json!("squares"));
        // The editor reads the library; a piece is never edited as a record.
        s.insert("x-menu".into(), json!(false));
        let what = "قطعه‌هایی که یک بار ساخته و در چند صفحه به کار می‌روند.";
        s.insert("x-description".into(), json!(what));
        s
    }
}

/// `composition.type`: a site's piece is `lib_<name>` and names no block.
fn type_errors(t: &str) -> Vec<(String, String)> {
    let name = t.strip_prefix(LIB_PREFIX).unwrap_or("");
    let ident = name.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
    let block = super::blocks::block_def(t).is_some() || super::blocks::module_block(t).is_some();
    if ident && t.len() <= 40 && !block {
        vec![]
    } else {
        vec![("/type".to_owned(), "composition.type".to_owned())]
    }
}

/// Every check a piece gets on every path that writes one.
fn errors(p: &PieceDef, batch: &[PieceDef]) -> Vec<(String, String)> {
    let mut out = type_errors(&p.type_);
    // A cycle first: it is the reason the nodes it names fail the rest.
    out.extend(composition::with_drafts(batch, || {
        let mut e = check_cycles(p, batch);
        e.extend(check_body(p));
        e
    }));
    out
}

impl Entity for Composition {
    const TYPE: &'static str = "composition";
    const LABEL: &'static str = "قطعه";
    const LABEL_PLURAL: &'static str = "قطعه‌ها";
    const TITLE_FIELD: &'static str = "label";
    /// Every field: a piece is not personal data.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "type",
        "version",
        "label",
        "hint",
        "description",
        "region",
        "schema",
        "variants",
        "slots",
        "fixtures",
    ];

    fn check(data: &Value) -> Vec<(String, String)> {
        match serde_json::from_value::<PieceDef>(data.clone()) {
            Ok(p) => errors(&p, &[]),
            Err(_) => vec![(String::new(), "composition.shape".to_owned())],
        }
    }

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            crate::settings::layout_on_in(tx).await?,
            "layout.off: the page builder is off"
        );
        let t = data["type"].as_str().unwrap_or("");
        let v = data["version"].as_u64().unwrap_or(0);
        let others = stored_versions(tx, t, Some(id)).await?;
        anyhow::ensure!(!others.contains(&v), "composition.taken: {t}@{v} exists");
        let next = others.iter().max().map_or(1, |m| m + 1);
        anyhow::ensure!(
            v == next,
            "composition.version: the next version of {t} is {next}"
        );
        Ok(())
    }

    /// Refuses any change: only a save of the same data passes.
    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        let (before, after): (Option<String>, Option<String>) = sqlx::query_as(
            "SELECT before, after FROM event_log WHERE entity_type = 'composition'
             AND entity_id = ? ORDER BY seq DESC LIMIT 1",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        let read = |t: Option<String>| t.and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let same = read(before).is_some_and(|b| Some(b) == read(after));
        anyhow::ensure!(
            same,
            "composition.immutable: a piece version is never edited"
        );
        Ok(())
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        let before: Option<String> = sqlx::query_scalar(
            "SELECT before FROM event_log WHERE entity_type = 'composition' AND entity_id = ?
             ORDER BY seq DESC LIMIT 1",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .flatten();
        let p = before.and_then(|b| read_stored(&b).ok());
        let Some(p) = p else { return Ok(()) };
        anyhow::ensure!(
            !pinned(tx, &p.type_, p.version).await?,
            "composition.used: {}@{} is still placed",
            p.type_,
            p.version
        );
        Ok(())
    }
}

async fn stored_versions(
    conn: &mut SqliteConnection,
    t: &str,
    except: Option<&str>,
) -> anyhow::Result<Vec<u64>> {
    let rows: Vec<i64> = sqlx::query_scalar(
        "SELECT json_extract(data, '$.version') FROM site_composition
         WHERE json_extract(data, '$.type') = ? AND id != ?",
    )
    .bind(t)
    .bind(except.unwrap_or(""))
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|v| v.max(0) as u64).collect())
}

/// One linked use of a piece on a page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Use {
    pub page_id: String,
    pub slug: String,
    pub title: String,
    pub instance: String,
    pub version: u32,
}

/// Every instance of `type_` on every page, with the version it pins.
pub async fn uses(conn: &mut SqliteConnection, type_: &str) -> anyhow::Result<Vec<Use>> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT id, data FROM site_page ORDER BY id")
        .fetch_all(&mut *conn)
        .await?;
    let mut out = vec![];
    for (id, data) in rows {
        let Some(page) = serde_json::from_str(&data)
            .ok()
            .and_then(|v| Page::lenient(&v))
        else {
            continue;
        };
        for b in page
            .doc
            .blocks()
            .filter(|b| b.type_ == type_ && b.version.is_some())
        {
            out.push(Use {
                page_id: id.clone(),
                slug: page.slug.clone(),
                title: page.title.clone(),
                instance: b.id.clone(),
                version: b.version.unwrap_or(0),
            });
        }
    }
    Ok(out)
}

/// Adopt: one `page.change` op per page with a linked use of `type_` at a
/// version other than `to`, a `pin` per use, for one changeset.
pub async fn adopt_ops(
    conn: &mut SqliteConnection,
    type_: &str,
    to: u32,
) -> anyhow::Result<Vec<crate::changeset_op::Op>> {
    let mut by_page: Vec<(String, Vec<Value>)> = vec![];
    for u in uses(conn, type_)
        .await?
        .into_iter()
        .filter(|u| u.version != to)
    {
        let pin = json!({"op": "pin", "id": u.instance, "version": to});
        match by_page.iter_mut().find(|(p, _)| *p == u.page_id) {
            Some((_, pins)) => pins.push(pin),
            None => by_page.push((u.page_id, vec![pin])),
        }
    }
    let mut out = vec![];
    for (page_id, ops) in by_page {
        let q = "SELECT version FROM site_page WHERE id = ?";
        let version: i64 = sqlx::query_scalar(q)
            .bind(&page_id)
            .fetch_one(&mut *conn)
            .await?;
        let input = json!({"page_id": page_id, "version": version, "ops": ops});
        let command = "page.change".to_owned();
        out.push(crate::changeset_op::Op { command, input });
    }
    Ok(out)
}

/// Whether a page or another stored piece places `type_` at `version`.
async fn pinned(conn: &mut SqliteConnection, t: &str, version: u32) -> anyhow::Result<bool> {
    if uses(conn, t).await?.iter().any(|u| u.version == version) {
        return Ok(true);
    }
    let places = |p: &PieceDef| {
        let mut nodes = p
            .variants
            .iter()
            .flat_map(|v| v.body.walk().map(|(_, n)| n.clone()).collect::<Vec<_>>());
        nodes.any(|n| n.type_ == t && n.version == Some(version))
    };
    Ok(read_all(conn).await?.iter().any(places))
}

async fn read_all(conn: &mut SqliteConnection) -> anyhow::Result<Vec<PieceDef>> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT id, data FROM site_composition ORDER BY id")
            .fetch_all(&mut *conn)
            .await?;
    let read = |(id, d): &(String, String)| match read_stored(d) {
        Ok(p) => Some(p),
        Err(e) => {
            // The row and where it failed: serde's own message can quote the
            // piece's text, which does not belong in a log.
            let (kind, line, column) = (e.classify(), e.line(), e.column());
            tracing::warn!(row = %id, ?kind, line, column, "stored piece does not read; skipped");
            None
        }
    };
    Ok(rows.iter().filter_map(read).collect())
}

/// The registry's library becomes the table's rows (after every write).
pub async fn sync(conn: &mut SqliteConnection) -> anyhow::Result<()> {
    composition::replace_library(read_all(conn).await?);
    Ok(())
}

/// At boot, once the module registry has made the table (absent when the
/// site module is not in the build: then the library is empty).
pub async fn load(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut conn = pool.acquire().await?;
    let q = "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'site_composition'";
    let n: i64 = sqlx::query_scalar(q).fetch_one(&mut *conn).await?;
    if n == 0 {
        composition::replace_library(vec![]);
        return Ok(());
    }
    sync(&mut conn).await
}

fn invalid(errors: Vec<(String, String)>, under: &str) -> CommandError {
    let mut e = FieldErrors::default();
    for (p, c) in errors {
        e.insert(format!("{under}{p}"), c.clone(), c);
    }
    CommandError::Invalid(e)
}

fn one(at: &str, code: &str) -> CommandError {
    invalid(vec![(at.to_owned(), code.to_owned())], "")
}

/// The pieces a pack carries: the whole batch checked first (each piece
/// with the others visible), then each (type, version) compared with the
/// stored one: the same is kept, another declaration is refused. With
/// `write`, each missing one is written with the version given, in order,
/// all or none. Returns `(type, version, added)` per piece; the caller syncs.
pub async fn install_batch(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    pieces: &[PieceDef],
    write: bool,
) -> Result<Vec<(String, u32, bool)>, CommandError> {
    for (i, p) in pieces.iter().enumerate() {
        let e = errors(p, pieces);
        if !e.is_empty() {
            return Err(invalid(e, &format!("/compositions/{i}")));
        }
    }
    let stored = read_all(conn).await?;
    let mut out = vec![];
    for p in pieces {
        let old = stored
            .iter()
            .find(|s| s.type_ == p.type_ && s.version == p.version);
        if old.is_some_and(|o| o != p) {
            let what = format!("piece {}@{} is declared differently", p.type_, p.version);
            return Err(CommandError::Other(anyhow::anyhow!(what)));
        }
        out.push((p.type_.clone(), p.version, old.is_none()));
    }
    if !write {
        return Ok(out);
    }
    let def = Arc::new(EntityDef::of::<Composition>("site"));
    let sql = |q: &'static str| sqlx::query(q);
    sql("SAVEPOINT pieces")
        .execute(&mut *conn)
        .await
        .map_err(anyhow::Error::from)?;
    for p in pieces.iter().filter(|p| {
        out.iter()
            .any(|(t, v, a)| *a && *t == p.type_ && *v == p.version)
    }) {
        let data = serde_json::to_value(p).map_err(anyhow::Error::from)?;
        if let Err(e) = entity::create_in(conn, ctx, &def, data, "composition.create").await {
            sql("ROLLBACK TO pieces")
                .execute(&mut *conn)
                .await
                .map_err(anyhow::Error::from)?;
            return Err(e);
        }
    }
    sql("RELEASE pieces")
        .execute(&mut *conn)
        .await
        .map_err(anyhow::Error::from)?;
    Ok(out)
}

/// The piece `composition.save` writes: the switch on, `base_version` the
/// latest stored (or saved earlier in the same changeset: `drafts`), the
/// version set to the next. The checks run on the write (`Entity::check`).
pub(crate) async fn prepare(
    conn: &mut SqliteConnection,
    i: &SaveInput,
    drafts: &[PieceDef],
) -> Result<Value, CommandError> {
    if !crate::settings::layout_on_in(conn).await? {
        return Err(one("/piece", "layout.off"));
    }
    if !i.piece.is_object() {
        return Err(one("/piece", "composition.shape"));
    }
    let t = i.piece["type"].as_str().unwrap_or("");
    let drafted = drafts.iter().filter(|d| d.type_ == t);
    let mut all = stored_versions(conn, t, None).await?;
    all.extend(drafted.map(|d| u64::from(d.version)));
    let latest = all.into_iter().max().unwrap_or(0);
    if latest != u64::from(i.base_version) {
        let current = latest as i64;
        return Err(CommandError::EntityConflict { current });
    }
    let mut piece = i.piece.clone();
    piece["version"] = json!(latest + 1);
    Ok(piece)
}

/// A piece as the store would write it (its schema, then every piece check),
/// errors under `/piece`: the changeset's replay of `composition.save`.
pub(crate) fn validate(data: Value, lang: crate::text::Lang) -> Result<PieceDef, CommandError> {
    let def = EntityDef::of::<Composition>("site");
    let data = def
        .validate(data, lang, Default::default())
        .map_err(|e| match e {
            CommandError::Invalid(f) => {
                let under = |p: &String| p.replacen("/data", "/piece", 1);
                let codes = f.codes.iter().map(|(p, c)| (under(p), c.clone()));
                invalid(codes.collect(), "")
            }
            e => e,
        })?;
    Ok(serde_json::from_value(data).map_err(anyhow::Error::from)?)
}

#[derive(Deserialize, JsonSchema)]
pub struct SaveInput {
    /// The new piece; `version` is set by the command (latest + 1, or 1).
    pub piece: Value,
    /// The latest version the caller saw; 0 for a new type.
    pub base_version: u32,
}

#[derive(Deserialize, JsonSchema)]
pub struct RemoveInput {
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    pub version: u32,
}

struct Store {
    store: EntityStore,
    def: Arc<EntityDef>,
}

struct Save(Store);
struct Remove(Store);

#[async_trait]
impl Command for Save {
    const NAME: &'static str = "composition.save";
    const DESCRIPTION: &'static str = "Save a new piece, or a new version of one (base_version: the latest version seen, 0 for a new type). A saved version is never edited, and saving moves no page: each use stays on its version until it is pinned to another.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SaveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SaveInput) -> Result<Value, CommandError> {
        let mut tx = self.0.store.begin().await?;
        let piece = prepare(&mut tx, &i, &[]).await?;
        let out = json!({"type": piece["type"], "version": piece["version"]});
        let command = "composition.save";
        let (id, _) = entity::create_in(&mut tx, ctx, &self.0.def, piece, command).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        self.0.store.changed(&self.0.def, &id, "created");
        sync(
            &mut *self
                .0
                .store
                .pool()
                .acquire()
                .await
                .map_err(anyhow::Error::from)?,
        )
        .await?;
        Ok(out)
    }
}

#[async_trait]
impl Command for Remove {
    const NAME: &'static str = "composition.remove";
    const DESCRIPTION: &'static str =
        "Remove one version of a piece that no page and no piece places.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RemoveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: RemoveInput) -> Result<Value, CommandError> {
        let mut tx = self.0.store.begin().await?;
        let row: Option<(String, i64)> = sqlx::query_as(
            "SELECT id, version FROM site_composition
             WHERE json_extract(data, '$.type') = ? AND json_extract(data, '$.version') = ?",
        )
        .bind(&i.type_)
        .bind(i.version)
        .fetch_optional(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        let Some((id, row_version)) = row else {
            return Err(CommandError::EntityNotFound);
        };
        if pinned(&mut tx, &i.type_, i.version).await? {
            return Err(one("/version", "composition.used"));
        }
        let command = "composition.remove";
        let gone = entity::delete_in(&mut tx, ctx, &self.0.def, &id, row_version, command).await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        for (def, id) in &gone {
            self.0.store.changed(def, id, "deleted");
        }
        self.0.store.changed(&self.0.def, &id, "deleted");
        sync(
            &mut *self
                .0
                .store
                .pool()
                .acquire()
                .await
                .map_err(anyhow::Error::from)?,
        )
        .await?;
        Ok(json!({}))
    }
}

/// "composition.save", "composition.remove"; `defs` must hold the entity.
pub fn commands(store: &EntityStore, defs: &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>> {
    let def = defs.iter().find(|d| d.type_ == Composition::TYPE);
    let def = def.expect("composition entity registered").clone();
    let s = || Store {
        store: store.clone(),
        def: def.clone(),
    };
    vec![Box::new(Save(s())), Box::new(Remove(s()))]
}

/// A STORED piece, read leniently like a stored page: a style key this binary cannot read is
/// dropped alone (with a warning), never the piece. A piece somebody writes (composition.save,
/// a pack, a proposal) is not read here: `PieceDef` itself stays strict.
pub fn read_stored(raw: &str) -> Result<PieceDef, serde_json::Error> {
    fn walk(n: &mut Value) {
        let emptied = match n.get_mut("style") {
            Some(Value::Object(style)) => {
                let bad: Vec<String> =
                    crate::site::node::unread_keys(&Value::Object(style.clone()))
                        .into_iter()
                        .map(|(k, _)| k.clone())
                        .collect();
                for k in bad {
                    tracing::warn!(key = %k, "a style key this version cannot read; dropped alone");
                    style.remove(&k);
                }
                style.is_empty()
            }
            _ => false,
        };
        // Nothing left reads as no style, as on a stored page, not as an empty one.
        if emptied && let Some(o) = n.as_object_mut() {
            o.remove("style");
        }
        n.get_mut("children")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
            .for_each(walk);
    }
    let mut v: Value = serde_json::from_str(raw)?;
    let bodies = v.get_mut("variants").and_then(Value::as_array_mut);
    bodies
        .into_iter()
        .flatten()
        .filter_map(|x| x.get_mut("body"))
        .for_each(walk);
    serde_json::from_value(v)
}
