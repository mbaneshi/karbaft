//! `karb home export`: the site's definition as a tree of text files, the
//! first slice of the home design
//! (`docs/superpowers/specs/2026-12-22-entity-homes-design.md`, S2).
//!
//! The tree is made to be kept in git. One file per record, keys sorted,
//! no timestamps and no row versions: two exports of an unchanged site are
//! the same bytes, so a commit appears only when something changed.
//!
//! **What is exported is a reviewed list, not "everything but".** A record
//! type or a settings group is written only if it is named in
//! [`RECORD_TYPES`] or [`SETTINGS_GROUPS`]. A second lock refuses any listed
//! type that has a retention rule or intake fields, the rule a pack's seed
//! rows already follow. `crates/server/tests/home_export.rs` holds the list
//! of what is withheld and fails when a new type or group is in neither.
//!
//! **What is never written:** rows of a type that holds personal data,
//! secrets, the event log, payments, sessions, media bytes.
//!
//! **Pictures are named, not carried.** A record that shows a picture holds
//! its id; the bytes are in the backup, and a rebuild lists every named
//! picture the site does not have (`home_apply.rs`).
//!
//! **The currency** is fixed when a site is made, so a restore into a site
//! with another one is refused.
//!
//! **First read, later written** (FD-72): `currency.json` and
//! `pack_ledger.json` are read by this release and written only once
//! [`WRITES_CURRENCY_AND_LEDGER`] is true. A site that goes back to the
//! release before has its home written again by that program, which would
//! leave the two files behind, unlisted, and the home would be refused.
//!
//! **The pack ledger** goes with the home so that a pack applied again after
//! a restore does not bring back what the owner deleted. It holds pack ids,
//! seed keys, types and row ids, and no row's content.
//!
//! **Which rows of an exported type stay home.**
//! - Every row of a module that is locked and was never given to the site.
//! - Unpublished rows of a type that has a `published` field.
//! - Rows with `active = false`.
//! - SEO, alias and redirect rows whose address or target is an unpublished
//!   page, post or product (see `home_links.rs`).
//! - SEO rows for a `/<lang>/` page or post address whose translation is not
//!   published; alias and redirect rows naming one that answers 404.
//! - Rows that belong or refer (`x-ref`) to a row that stays home, such as a
//!   product of an unpublished category.
//!
//! The rows of a **switched-off module are kept**: switching it on again
//! must not lose them, and `modules.json` records that it is off. The record
//! files of a type this build does not have are left as they are, so an
//! older binary keeps what a newer one wrote.
//!
//! Links in menus and ids inside page documents are not checked yet.
//!
//! The export itself writes no row and no event: nothing personal leaves,
//! and an event per export would move the head it records. (Opening the
//! site, as every `karb` command does, may still run its start-up work.)
//!
//! **The target directory.** A directory that already has files the export
//! would own is accepted only if it has `HEAD.json`, the mark of an earlier
//! export, or [`MARKER`], the mark of a first export that has not finished
//! (so it can simply be run again); so a pack or another project is never
//! overwritten. A symbolic link where the export would read, write or remove
//! is refused, and a temporary file is always a new file.
//!
//! **Layout.**
//! ```text
//! modules.json                       which modules are on
//! definitions/<type>.json            the shape of each exported type
//! records/<type>/<id>.json           one row: {"id", "type", "data"}
//! settings/<group>.json              a saved settings group
//! currency.json                      the money the amounts are in
//! pack_ledger.json                   which rows a pack has already made
//! translations/<lang>/<type>/<id>.json
//! HEAD.json                          the event log's head (seq, hash)
//! MANIFEST.json                      every file above, with its SHA-256
//! ```
//! `HEAD.json` is rewritten only when another file changed (or it is
//! missing): the log moves with every visitor request, and the tree must not.
//!
//! `MANIFEST.json` is written last: `{"format":1,"count":N,"files":{path:
//! sha256}}`, every file the export owns in the directory (the kept files of
//! types this build does not have included), except itself.

use crate::app::AppState;
use crate::home_links::Hidden;
use anyhow::Context;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, SqliteConnection};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The record types whose rows are part of a site's definition: content,
/// catalogue and set-up. None holds what a visitor or a customer typed, and
/// none describes a staff member. Of a type that has a `published` field,
/// only published rows are exported: what leaves is what the site shows.
pub const RECORD_TYPES: &[&str] = &[
    "alias",
    "booking_settings",
    "composition",
    "faq_item",
    "location",
    "page",
    "post",
    "redirects_rule",
    "resource_pool",
    "seo_meta",
    "seo_site",
    "seo_tag",
    "service",
    "service_requirement",
    "shop_category",
    "shop_delivery_method",
    "shop_product",
];

/// The settings groups that describe the site a visitor sees: none holds a
/// secret or an internal profile. `phone` holds the number the site shows
/// visitors to call.
pub const SETTINGS_GROUPS: &[&str] = &[
    "chrome",
    "header",
    "languages",
    "layout",
    "phone",
    "site",
    "theme",
];

/// The directories and root files the export owns. Anything else in the
/// target directory (`.git`, a README, `home.toml`) is never touched.
const OWNED_DIRS: &[&str] = &["definitions", "records", "settings", "translations"];
const OWNED_FILES: &[&str] = &["modules.json", CURRENCY, PACK_LEDGER, HEAD, MANIFEST];
pub(crate) const CURRENCY: &str = "currency.json";
pub(crate) const PACK_LEDGER: &str = "pack_ledger.json";
/// The name a restore's own rows carry in the pack ledger: they are the
/// export's rows again, so they are not written back into it.
pub(crate) const HOME_LEDGER: &str = "home";
/// Whether an export writes `currency.json` and `pack_ledger.json`. Turn on
/// only when every release a site may go back to reads them.
pub const WRITES_CURRENCY_AND_LEDGER: bool = false;
const HEAD: &str = "HEAD.json";
pub(crate) const MANIFEST: &str = "MANIFEST.json";
/// Present while a first export is being written.
pub(crate) const MARKER: &str = ".export-in-progress";

/// Fields left out of an exported row: notes for the people who run the
/// site, never shown on it.
const INTERNAL_FIELDS: &[(&str, &str)] = &[("redirects_rule", "note")];

/// One line of what an export did, or would do, to the target directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Added(String),
    Changed(String),
    Removed(String),
}

impl std::fmt::Display for Change {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Change::Added(p) => write!(f, "+ {p}"),
            Change::Changed(p) => write!(f, "~ {p}"),
            Change::Removed(p) => write!(f, "- {p}"),
        }
    }
}

/// `v` with every object's keys in byte order, at any depth.
fn sorted(v: Value) -> Value {
    match v {
        Value::Object(m) => {
            let ordered: BTreeMap<String, Value> =
                m.into_iter().map(|(k, v)| (k, sorted(v))).collect();
            Value::Object(ordered.into_iter().collect::<Map<String, Value>>())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// The bytes of one file: sorted keys, two-space indent, one final newline.
fn file_bytes(v: Value) -> anyhow::Result<Vec<u8>> {
    let mut out = serde_json::to_vec_pretty(&sorted(v))?;
    out.push(b'\n');
    Ok(out)
}

/// A file or directory name made from an id or a language: lower-case
/// letters, digits, `-` and `_` stay, a `.` stays unless it leads, every
/// other byte becomes `%XX`. So no id can name `..`, a hidden file or a
/// path, and two ids that differ only by case get two names on any disk.
pub(crate) fn safe_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for (i, b) in raw.bytes().enumerate() {
        let keep = b.is_ascii_lowercase()
            || b.is_ascii_digit()
            || b == b'-'
            || b == b'_'
            || (b == b'.' && i > 0);
        if keep {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    if out.is_empty() {
        out.push_str("%00");
    }
    out
}

/// The second lock on [`RECORD_TYPES`]: a type with a retention rule or
/// intake fields holds personal data and is never exported, listed or not.
pub(crate) fn exportable(def: &karb_core::entity::EntityDef) -> bool {
    def.retention_days.is_none() && def.intake_fields.is_empty()
}

/// The bytes of [`MANIFEST`] for these files and their hashes.
fn manifest_bytes(sums: BTreeMap<String, String>) -> anyhow::Result<Vec<u8>> {
    file_bytes(json!({"format": 1, "count": sums.len(), "files": sums}))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The whole tree, path to bytes, without [`HEAD`] and [`MANIFEST`]. Paths use `/`.
pub async fn tree(state: &AppState) -> anyhow::Result<BTreeMap<String, Vec<u8>>> {
    Ok(snapshot(state, WRITES_CURRENCY_AND_LEDGER).await?.1)
}

/// `HEAD.json` and the tree, read in one transaction: one state of the
/// site, even while it serves.
async fn snapshot(
    state: &AppState,
    later: bool,
) -> anyhow::Result<(Vec<u8>, BTreeMap<String, Vec<u8>>)> {
    let mut tx = state.read_pool.begin().await?;
    let head: Option<(i64, String)> =
        sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&mut *tx)
            .await?;
    let (seq, hash) = head.unwrap_or((0, String::new()));
    let head = file_bytes(json!({"seq": seq, "hash": hash}))?;
    let mut files = BTreeMap::new();

    let modules: Vec<Value> = state
        .modules
        .list()
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|m| json!({"id": m["id"], "enabled": m["enabled"]}))
        .collect();
    files.insert(
        "modules.json".to_owned(),
        file_bytes(Value::Array(modules))?,
    );

    let exported_rows = records(state, &mut tx, &mut files).await?;

    if later {
        let currency = karb_core::settings::currency_in(&mut tx).await?;
        files.insert(
            CURRENCY.to_owned(),
            file_bytes(json!({"code": currency.code()}))?,
        );

        let ledger: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT pack_id, key, entity_type, entity_id FROM pack_seed
         WHERE pack_id <> ? ORDER BY pack_id, key",
        )
        .bind(HOME_LEDGER)
        .fetch_all(&mut *tx)
        .await?;
        if !ledger.is_empty() {
            let entries: Vec<Value> = ledger
            .into_iter()
            .map(
                |(pack, key, type_, id)| json!({"pack": pack, "key": key, "type": type_, "id": id}),
            )
            .collect();
            files.insert(PACK_LEDGER.to_owned(), file_bytes(Value::Array(entries))?);
        }
    }

    let groups: Vec<(String, String)> =
        sqlx::query_as(r#"SELECT "group", value FROM settings ORDER BY "group""#)
            .fetch_all(&mut *tx)
            .await?;
    for (group, value) in groups {
        if !SETTINGS_GROUPS.contains(&group.as_str()) {
            continue;
        }
        let value: Value = serde_json::from_str(&value)
            .with_context(|| format!("settings group `{group}` is not JSON"))?;
        files.insert(
            format!("settings/{}.json", safe_name(&group)),
            file_bytes(value)?,
        );
    }

    let translations: Vec<(String, String, String, String, bool)> = sqlx::query_as(
        "SELECT target_type, target_id, lang, data, published FROM translation
         ORDER BY lang, target_type, target_id",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (target_type, target_id, lang, data, published) in translations {
        let wanted = match target_type.as_str() {
            "settings" => SETTINGS_GROUPS.contains(&target_id.as_str()),
            _ => exported_rows.contains(&(target_type.clone(), target_id.clone())),
        };
        if !wanted || !published {
            continue;
        }
        let data: Value = serde_json::from_str(&data)
            .with_context(|| format!("a translation of a `{target_type}` is not JSON"))?;
        files.insert(
            format!(
                "translations/{}/{}/{}.json",
                safe_name(&lang),
                safe_name(&target_type),
                safe_name(&target_id)
            ),
            file_bytes(json!({
                "target_type": target_type,
                "target_id": target_id,
                "lang": lang,
                "data": data,
            }))?,
        );
    }
    Ok((head, files))
}

/// What a record type's schema says about whether a row of it is public.
struct Rules {
    /// It has a `published` field.
    has_published: bool,
    /// Whether a row without `active` is shown: not when the type has the
    /// field, unless its default is `true`.
    active_when_absent: bool,
    /// Its `x-ref` fields: `(field, target type, required)`.
    refs: Vec<(String, String, bool)>,
}

impl Rules {
    fn of(schema: &Value) -> Rules {
        let properties = &schema["properties"];
        let required = schema["required"].as_array();
        Rules {
            has_published: properties["published"].is_object(),
            // The default is how the site itself reads a row saved without
            // the field (a booking service stays bookable), so such a row is
            // rightly public and is not held back.
            active_when_absent: !properties["active"].is_object()
                || properties["active"]["default"] == true,
            refs: properties
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(field, property)| {
                    let target = property["x-ref"].as_str()?;
                    let required = required.is_some_and(|r| r.iter().any(|f| f == field));
                    Some((field.clone(), target.to_owned(), required))
                })
                .collect(),
        }
    }
}

/// One stored row on its way to the tree.
struct Row {
    type_: &'static str,
    id: String,
    data: Value,
    rules: Arc<Rules>,
}

/// Whether the site shows a row of `type_`: **the one place that decides it**,
/// so it can later give way to a kernel rule in which each record type
/// declares which of its rows are public. `public` holds the `(type, id)` of
/// the rows still taken to be public; a type that is not exported or not in
/// this build has none there. What cannot be told stays home.
fn is_public(
    type_: &str,
    data: &Value,
    rules: &Rules,
    hidden: &Hidden,
    public: &BTreeSet<(String, String)>,
) -> bool {
    (!rules.has_published || data["published"] == true)
        && data
            .get("active")
            .map_or(rules.active_when_absent, |active| *active == true)
        && !hidden.hides(type_, data)
        // What it belongs to is public too: the shop page, for one, shows a
        // product only in a published category.
        && rules.refs.iter().all(|(field, target, required)| {
            match data.get(field) {
                None | Some(Value::Null) => !required,
                Some(Value::String(id)) => public.contains(&(target.clone(), id.clone())),
                Some(_) => false,
            }
        })
}

/// Adds the definitions and records to `files`; answers which rows went in.
async fn records(
    state: &AppState,
    tx: &mut SqliteConnection,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> anyhow::Result<BTreeSet<(String, String)>> {
    let hidden = Hidden::read(state, tx).await?;
    let mut rows: Vec<Row> = vec![];
    for type_ in RECORD_TYPES {
        let Some(def) = state.modules.entity(type_) else {
            continue; // not in this build
        };
        if state.modules.withholds_rows(&def.module) {
            continue;
        }
        anyhow::ensure!(
            exportable(&def),
            "record type `{type_}` holds personal data and may not be exported"
        );
        let rules = Arc::new(Rules::of(&def.schema));
        files.insert(
            format!("definitions/{}.json", safe_name(type_)),
            file_bytes(def.definition().to_json())?,
        );
        let stored: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT id, data FROM {} ORDER BY id",
            def.table
        )))
        .fetch_all(&mut *tx)
        .await
        .with_context(|| format!("reading `{type_}`"))?;
        for (id, data) in stored {
            let data: Value = serde_json::from_str(&data)
                .with_context(|| format!("a `{type_}` row is not JSON"))?;
            rows.push(Row {
                type_,
                id,
                data,
                rules: rules.clone(),
            });
        }
    }

    // A row that goes may take the rows that belong to it along, so the
    // question is asked again until no answer changes.
    let exported = loop {
        let public: BTreeSet<(String, String)> = rows
            .iter()
            .map(|r| (r.type_.to_owned(), r.id.clone()))
            .collect();
        let before = rows.len();
        rows.retain(|r| is_public(r.type_, &r.data, &r.rules, &hidden, &public));
        if rows.len() == before {
            break public;
        }
    };
    for Row {
        type_,
        id,
        mut data,
        ..
    } in rows
    {
        if let Some(fields) = data.as_object_mut() {
            for (_, field) in INTERNAL_FIELDS.iter().filter(|(t, _)| *t == type_) {
                fields.remove(*field);
            }
        }
        files.insert(
            format!("records/{}/{}.json", safe_name(type_), safe_name(&id)),
            file_bytes(json!({"id": id, "type": type_, "data": data}))?,
        );
    }
    Ok(exported)
}

/// Every file under the directories the export owns, and its owned root
/// files, as `/`-separated paths relative to `dir`.
pub(crate) fn owned_on_disk(dir: &Path) -> anyhow::Result<BTreeSet<String>> {
    fn walk(base: &Path, at: &Path, out: &mut BTreeSet<String>) -> anyhow::Result<()> {
        for entry in std::fs::read_dir(at)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                anyhow::bail!("a symbolic link is in the export directory; remove it first");
            } else if kind.is_dir() {
                walk(base, &path, out)?;
            } else if kind.is_file() {
                let rel = path.strip_prefix(base)?;
                let parts: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                out.insert(parts.join("/"));
            }
        }
        Ok(())
    }
    let mut out = BTreeSet::new();
    for name in OWNED_DIRS.iter().chain(OWNED_FILES) {
        let at = dir.join(name);
        let Ok(meta) = std::fs::symlink_metadata(&at) else {
            continue;
        };
        anyhow::ensure!(
            !meta.file_type().is_symlink(),
            "`{name}` in the export directory is a symbolic link; remove it first"
        );
        let is_dir = OWNED_DIRS.contains(name);
        anyhow::ensure!(
            meta.is_dir() == is_dir,
            "`{name}` in the export directory is not what an export writes"
        );
        if is_dir {
            walk(dir, &at, &mut out)?;
        } else {
            out.insert((*name).to_owned());
        }
    }
    let marker = match std::fs::symlink_metadata(dir.join(MARKER)) {
        Ok(meta) => {
            anyhow::ensure!(
                !meta.file_type().is_symlink(),
                "`{MARKER}` in the export directory is a symbolic link; remove it first"
            );
            meta.is_file()
        }
        Err(_) => false,
    };
    anyhow::ensure!(
        out.is_empty() || out.contains(HEAD) || marker,
        "the directory has `records`, `settings` or the like but no {HEAD}: \
         it is not an earlier export, so it is left alone"
    );
    Ok(out)
}

fn at(dir: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(dir.to_path_buf(), |p, part| p.join(part))
}

/// Writes `bytes` to a new file at `path`. Whatever stands at that name is
/// removed first, never followed.
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    std::fs::File::options()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(bytes)
}

fn remove_if_there(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Directories under an owned directory that a removal left empty, deepest
/// first; the owned directory itself stays.
fn prune_empty(dir: &Path) -> anyhow::Result<()> {
    fn prune(at: &Path) -> anyhow::Result<bool> {
        let mut empty = true;
        for entry in std::fs::read_dir(at)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() && prune(&entry.path())? {
                std::fs::remove_dir(entry.path())?;
            } else {
                empty = false;
            }
        }
        Ok(empty)
    }
    for sub in OWNED_DIRS {
        let at = dir.join(sub);
        if at.is_dir() {
            prune(&at)?;
        }
    }
    Ok(())
}

/// Brings `dir` to the site's current definition and says what changed, in
/// path order. `dry_run`: say it, write nothing. An empty answer means the
/// directory already matched, and then nothing at all is written.
pub async fn export(state: &AppState, dir: &Path, dry_run: bool) -> anyhow::Result<Vec<Change>> {
    export_writing(state, dir, dry_run, WRITES_CURRENCY_AND_LEDGER).await
}

/// [`export`], saying whether the two files a later release writes are
/// written, so that reading them is tested before anything writes them.
#[doc(hidden)]
pub async fn export_writing(
    state: &AppState,
    dir: &Path,
    dry_run: bool,
    later: bool,
) -> anyhow::Result<Vec<Change>> {
    let (head, files) = snapshot(state, later).await?;
    match std::fs::symlink_metadata(dir) {
        Ok(m) if m.file_type().is_symlink() => {
            anyhow::bail!("the export directory is a symbolic link")
        }
        Ok(m) if !m.is_dir() => anyhow::bail!("the export path is not a directory"),
        _ => {}
    }
    let on_disk = if dir.is_dir() {
        owned_on_disk(dir)?
    } else {
        BTreeSet::new()
    };
    // The record files of a type this build does not have (a module left out
    // at compile time, or a type newer than this binary) are kept.
    let mut known: BTreeSet<String> = state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["entities"].as_array().into_iter().flatten())
        .filter_map(|e| e["type"].as_str().map(safe_name))
        .collect();
    // Translations of settings are not a record type, and are all ours.
    known.insert("settings".to_owned());
    let of_absent_type = |rel: &str| {
        let parts: Vec<&str> = rel.split('/').collect();
        let type_ = match parts.as_slice() {
            ["records", t, f] if f.ends_with(".json") => Some(*t),
            ["definitions", f] => f.strip_suffix(".json"),
            ["translations", _, t, f] if f.ends_with(".json") => Some(*t),
            _ => None,
        };
        type_.is_some_and(|t| !known.contains(t))
    };

    let mut changes = vec![];
    for (rel, bytes) in &files {
        if !on_disk.contains(rel) {
            changes.push(Change::Added(rel.clone()));
        } else if std::fs::read(at(dir, rel))? != *bytes {
            changes.push(Change::Changed(rel.clone()));
        }
    }
    for rel in &on_disk {
        if rel != HEAD && rel != MANIFEST && !files.contains_key(rel) && !of_absent_type(rel) {
            changes.push(Change::Removed(rel.clone()));
        }
    }

    let head_missing = !on_disk.contains(HEAD);
    changes.sort_by(|a, b| path_of(a).cmp(path_of(b)));
    // The head goes after the tree, so a run that stops midway leaves the
    // old one. It changes only with another file.
    let old_head = if head_missing {
        None
    } else {
        Some(std::fs::read(dir.join(HEAD))?)
    };
    let head = match old_head {
        Some(old) if changes.is_empty() || old == head => old,
        old => {
            changes.push(match old {
                Some(_) => Change::Changed(HEAD.to_owned()),
                None => Change::Added(HEAD.to_owned()),
            });
            head
        }
    };

    // The manifest describes the directory as it will be, and goes last.
    let mut sums: BTreeMap<String, String> = files
        .iter()
        .map(|(rel, bytes)| (rel.clone(), sha256_hex(bytes)))
        .collect();
    sums.insert(HEAD.to_owned(), sha256_hex(&head));
    for rel in on_disk.iter().filter(|rel| of_absent_type(rel)) {
        if !files.contains_key(rel) {
            sums.insert(rel.clone(), sha256_hex(&std::fs::read(at(dir, rel))?));
        }
    }
    let manifest = manifest_bytes(sums)?;
    if !on_disk.contains(MANIFEST) {
        changes.push(Change::Added(MANIFEST.to_owned()));
    } else if std::fs::read(dir.join(MANIFEST))? != manifest {
        changes.push(Change::Changed(MANIFEST.to_owned()));
    }

    if changes.is_empty() {
        // Left by a run that stopped after its last file.
        if !dry_run {
            remove_if_there(&dir.join(MARKER))?;
        }
        return Ok(changes);
    }
    if dry_run {
        return Ok(changes);
    }

    if head_missing {
        std::fs::create_dir_all(dir)?;
        let marker = dir.join(MARKER);
        write_new(&marker, b"karb home export: not finished; run it again\n")
            .context("writing the progress marker")?;
    }
    for change in &changes {
        match change {
            // A leftover temporary file may already be gone: writing its
            // file replaces it.
            Change::Removed(rel) => {
                remove_if_there(&at(dir, rel)).with_context(|| format!("removing {rel}"))?
            }
            Change::Added(rel) | Change::Changed(rel) => {
                let path = at(dir, rel);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let bytes = match rel.as_str() {
                    HEAD => &head,
                    MANIFEST => &manifest,
                    _ => &files[rel],
                };
                // Whole or not at all: a new file beside it, then a rename.
                let tmp = path.with_extension("json.tmp");
                write_new(&tmp, bytes).with_context(|| format!("writing {rel}"))?;
                std::fs::rename(&tmp, &path).with_context(|| format!("writing {rel}"))?;
            }
        }
    }
    prune_empty(dir)?;
    remove_if_there(&dir.join(MARKER))?;
    Ok(changes)
}

fn path_of(change: &Change) -> &str {
    match change {
        Change::Added(p) | Change::Changed(p) | Change::Removed(p) => p,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_leave_their_directory() {
        assert_eq!(safe_name("01hzx-abc_9"), "01hzx-abc_9");
        assert_eq!(safe_name("Ab"), "%41b");
        assert_eq!(safe_name(".."), "%2E.");
        assert_eq!(safe_name("a/b"), "a%2Fb");
        assert_eq!(safe_name(".git"), "%2Egit");
        assert_eq!(safe_name(""), "%00");
        assert_eq!(safe_name("fa"), "fa");
    }

    /// Whether a row of a type with `schema` is public when `("parent", "p")`
    /// is the only other public row.
    fn shown(schema: &Value, data: Value) -> bool {
        let public = BTreeSet::from([("parent".to_owned(), "p".to_owned())]);
        is_public("t", &data, &Rules::of(schema), &Hidden::default(), &public)
    }

    #[test]
    fn a_type_with_active_needs_it_true() {
        let plain = json!({"properties": {"active": {"type": "boolean"}}});
        assert!(shown(&plain, json!({"active": true})));
        for data in [json!({}), json!({"active": null}), json!({"active": "yes"})] {
            assert!(!shown(&plain, data.clone()), "{data}");
        }
        // With a default of `true` the site reads an absent field as active.
        let defaulted = json!({"properties": {"active": {"default": true}}});
        assert!(shown(&defaulted, json!({})));
        assert!(!shown(&defaulted, json!({"active": null})));
    }

    #[test]
    fn a_required_reference_must_be_there() {
        let required = json!({
            "properties": {"of": {"x-ref": "parent"}},
            "required": ["of"],
        });
        assert!(shown(&required, json!({"of": "p"})));
        for data in [json!({}), json!({"of": null}), json!({"of": 7})] {
            assert!(!shown(&required, data.clone()), "{data}");
        }
        let optional = json!({"properties": {"of": {"x-ref": "parent"}}});
        assert!(shown(&optional, json!({})));
        assert!(shown(&optional, json!({"of": null})));
        assert!(!shown(&optional, json!({"of": 7})));
    }

    #[test]
    fn a_reference_to_a_type_with_no_public_rows_holds_the_row_back() {
        let schema = json!({"properties": {"of": {"x-ref": "not_exported"}}});
        assert!(!shown(&schema, json!({"of": "p"})));
    }

    #[test]
    fn keys_are_sorted_at_every_depth() {
        let v: Value = serde_json::from_str(r#"{"b":1,"a":{"z":[{"y":1,"x":2}],"c":3}}"#).unwrap();
        let text = String::from_utf8(file_bytes(v).unwrap()).unwrap();
        let order: Vec<usize> = ["\"a\"", "\"c\"", "\"z\"", "\"x\"", "\"y\"", "\"b\""]
            .iter()
            .map(|k| text.find(k).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{text}");
        assert!(text.ends_with("}\n"));
    }
}
