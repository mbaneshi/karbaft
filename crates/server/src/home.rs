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
//! The export itself writes no row and no event: nothing personal leaves,
//! and an event per export would move the head it records. (Opening the
//! site, as every `karb` command does, may still run its start-up work.)
//!
//! **The target directory.** A directory that already has files the export
//! would own is accepted only if it has `HEAD.json`, the mark of an earlier
//! export; so a pack or another project is never overwritten. A symbolic
//! link where the export would read, write or remove is refused.
//!
//! **Layout.**
//! ```text
//! modules.json                       which modules are on
//! definitions/<type>.json            the shape of each exported type
//! records/<type>/<id>.json           one row: {"id", "type", "data"}
//! settings/<group>.json              a saved settings group
//! translations/<lang>/<type>/<id>.json
//! HEAD.json                          the event log's head (seq, hash)
//! ```
//! `HEAD.json` is rewritten only when another file changed (or it is
//! missing): the log moves with every visitor request, and the tree must not.

use crate::app::AppState;
use anyhow::Context;
use serde_json::{Map, Value, json};
use sqlx::AssertSqlSafe;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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
    "resource_unit",
    "seo_meta",
    "seo_site",
    "seo_tag",
    "service",
    "service_requirement",
    "shop_category",
    "shop_product",
];

/// The settings groups that describe the site a visitor sees: none holds a
/// secret, a person's contact details or an internal profile.
pub const SETTINGS_GROUPS: &[&str] = &["chrome", "languages", "layout", "site", "theme"];

/// The directories and root files the export owns. Anything else in the
/// target directory (`.git`, a README, `home.toml`) is never touched.
const OWNED_DIRS: &[&str] = &["definitions", "records", "settings", "translations"];
const OWNED_FILES: &[&str] = &["modules.json", HEAD];
const HEAD: &str = "HEAD.json";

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

/// The whole tree, path to bytes, without [`HEAD`]. Paths use `/`.
pub async fn tree(state: &AppState) -> anyhow::Result<BTreeMap<String, Vec<u8>>> {
    Ok(snapshot(state).await?.1)
}

/// `HEAD.json` and the tree, read in one transaction: one state of the
/// site, even while it serves.
async fn snapshot(state: &AppState) -> anyhow::Result<(Vec<u8>, BTreeMap<String, Vec<u8>>)> {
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

    let mut exported_rows: BTreeSet<(String, String)> = BTreeSet::new();
    for type_ in RECORD_TYPES {
        let Some(def) = state.modules.entity(type_) else {
            continue; // not in this build
        };
        anyhow::ensure!(
            exportable(&def),
            "record type `{type_}` holds personal data and may not be exported"
        );
        let has_published = def.schema["properties"]["published"].is_object();
        files.insert(
            format!("definitions/{}.json", safe_name(type_)),
            file_bytes(def.definition().to_json())?,
        );
        let rows: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT id, data FROM {} ORDER BY id",
            def.table
        )))
        .fetch_all(&mut *tx)
        .await
        .with_context(|| format!("reading `{type_}`"))?;
        for (id, data) in rows {
            let mut data: Value = serde_json::from_str(&data)
                .with_context(|| format!("a `{type_}` row is not JSON"))?;
            if has_published && data["published"] != true {
                continue;
            }
            if let Some(fields) = data.as_object_mut() {
                for (_, field) in INTERNAL_FIELDS.iter().filter(|(t, _)| t == type_) {
                    fields.remove(*field);
                }
            }
            exported_rows.insert(((*type_).to_owned(), id.clone()));
            files.insert(
                format!("records/{}/{}.json", safe_name(type_), safe_name(&id)),
                file_bytes(json!({"id": id, "type": type_, "data": data}))?,
            );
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
    anyhow::ensure!(
        out.is_empty() || out.contains(HEAD),
        "the directory has `records`, `settings` or the like but no {HEAD}: \
         it is not an earlier export, so it is left alone"
    );
    Ok(out)
}

fn at(dir: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(dir.to_path_buf(), |p, part| p.join(part))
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
    let (head, files) = snapshot(state).await?;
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
    // A type this build does not have (a module left out at compile time)
    // keeps the files another build wrote for it.
    let absent: BTreeSet<String> = RECORD_TYPES
        .iter()
        .filter(|t| state.modules.entity(t).is_none())
        .map(|t| safe_name(t))
        .collect();
    let of_absent_type = |rel: &str| {
        let parts: Vec<&str> = rel.split('/').collect();
        let type_ = match parts.as_slice() {
            ["records", t, ..] => Some(*t),
            ["definitions", f] => f.strip_suffix(".json"),
            ["translations", _, t, ..] => Some(*t),
            _ => None,
        };
        type_.is_some_and(|t| absent.contains(t))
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
        if rel != HEAD && !files.contains_key(rel) && !of_absent_type(rel) {
            changes.push(Change::Removed(rel.clone()));
        }
    }

    let head_missing = !on_disk.contains(HEAD);
    if changes.is_empty() && !head_missing {
        return Ok(changes);
    }
    changes.sort_by(|a, b| path_of(a).cmp(path_of(b)));
    // The head goes last, so a run that stops midway leaves the old head.
    if head_missing {
        changes.push(Change::Added(HEAD.to_owned()));
    } else if std::fs::read(dir.join(HEAD))? != head {
        changes.push(Change::Changed(HEAD.to_owned()));
    }
    if dry_run {
        return Ok(changes);
    }

    for change in &changes {
        match change {
            Change::Removed(rel) => {
                std::fs::remove_file(at(dir, rel)).with_context(|| format!("removing {rel}"))?
            }
            Change::Added(rel) | Change::Changed(rel) => {
                let path = at(dir, rel);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let bytes = if rel == HEAD { &head } else { &files[rel] };
                // Whole or not at all: a new file beside it, then a rename.
                let tmp = path.with_extension("json.tmp");
                std::fs::write(&tmp, bytes).with_context(|| format!("writing {rel}"))?;
                std::fs::rename(&tmp, &path).with_context(|| format!("writing {rel}"))?;
            }
        }
    }
    prune_empty(dir)?;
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
