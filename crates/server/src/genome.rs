//! The genome: a site's shape as a tree of small text files (cell slice C1,
//! the first half of the export ADR 0017 plans).
//!
//! `collect` reads the shape through the stores and returns the tree as a
//! map of relative path to bytes; the same state always gives the same
//! bytes. `write` puts a tree on disk in one move, `check` says how a tree
//! on disk differs, and `to_pack` turns a tree back into a [`Pack`], so
//! `karb pack apply` can seed an empty site from it.
//!
//! What the tree may hold is two closed lists ([`SETTINGS_IN`],
//! [`TYPES_IN`]). Everything else is left out: people, leads, bookings,
//! messages, the wallet, the event log, stored files and every provider
//! setting. Nothing here writes to the site.

use crate::app::AppState;
use crate::pack::Pack;
use anyhow::{Context, anyhow, bail};
use karb_core::entity::ListOrder;
use karb_core::module::ModuleRegistry;
use karb_core::settings::SettingsError;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The tree's format; `cell.toml` carries it and `to_pack` refuses another.
pub const FORMAT: i64 = 1;
/// The file that ties a tree to a backup. It changes with every event, so
/// `check` ignores it and the host step never commits for it alone.
pub const LOCK: &str = "cell.lock";
/// Modules a pack may not list: the kernel's and the control room's.
const NOT_SWITCHED: [&str; 2] = ["site", "fleet"];
/// The largest file copied from the theme package or the engine folder.
const MAX_COPIED: u64 = 2 * 1024 * 1024;

/// The settings groups the genome holds, each with its reason.
pub const SETTINGS_IN: &[(&str, &str)] = &[
    ("site", "the site's name, tagline and logo"),
    ("chrome", "header, menu and footer"),
    ("theme", "colours, type and motion"),
    ("languages", "the base language and the extra ones"),
    ("layout", "the page builder's switch"),
    ("brain", "what the owner wrote about the business"),
    ("ai", "the switch for model calls"),
];

/// The settings groups the genome never holds, each with its reason.
pub const SETTINGS_OUT: &[(&str, &str)] = &[
    ("notify", "holds the owner's phone number"),
    ("control_room", "the operator's own settings, box 2"),
];

/// The record types the genome holds, each with its reason. A type here
/// may not declare a retention rule or intake fields (`collect` refuses).
pub const TYPES_IN: &[(&str, &str)] = &[
    ("page", "a page of the site"),
    ("post", "a post of the site"),
    ("composition", "a piece of the site's library"),
    ("faq_item", "a public question and its answer"),
    ("redirects_rule", "an address that sends visitors elsewhere"),
    ("alias", "an old address of a page or post"),
    ("seo_meta", "search text of one page"),
    ("seo_tag", "a tag shown on the site"),
    ("seo_site", "search text of the whole site"),
    ("shop_category", "a catalogue category"),
    ("shop_product", "a catalogue product"),
    ("location", "a branch shown on the booking page"),
    ("service", "a service shown on the booking page"),
    ("provider", "a provider shown on the booking page"),
    ("provider_service", "which provider gives which service"),
    ("resource_pool", "rooms and equipment for booking"),
    ("resource_unit", "one room or one piece of equipment"),
    ("service_requirement", "what a service needs"),
    ("availability_rule", "weekly opening hours"),
    ("availability_override", "a closed or changed day"),
    ("booking_settings", "how booking works on this site"),
];

/// The record types the genome never holds, each with its reason.
pub const TYPES_OUT: &[(&str, &str)] = &[
    ("lead", "a visitor's message"),
    ("booking", "a visitor's appointment"),
    ("shop_request", "a visitor's purchase request"),
    ("crm_business", "a prospect"),
    ("crm_contact", "a person"),
    ("crm_opportunity", "a deal with a prospect"),
    ("crm_activity", "a note about a prospect"),
    ("crm_growth_asset", "sales material tied to prospects"),
    ("crm_outreach_draft", "a message to a prospect"),
    (
        "crm_outreach_settings",
        "outreach limits, kept with the CRM",
    ),
    (
        "kb_source",
        "source text for the assistant, kept with the backup",
    ),
    (
        "fleet_customer_site",
        "the operator's record of a customer, box 2",
    ),
    ("fleet_site_request", "a person's request for a site, box 2"),
];

/// A site's shape: relative path to bytes, and what was skipped.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Genome {
    pub files: BTreeMap<String, Vec<u8>>,
    /// One line for each thing left out for a reason worth saying.
    pub notes: Vec<String>,
}

/// A path the tree may hold: no absolute path, no `..`, no hidden name, and
/// only `[A-Za-z0-9._@-]` in each part.
pub fn path_ok(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'@' | b'-'))
        })
}

/// The value with every object's keys in order, at every depth.
fn sorted(v: &Value) -> Value {
    match v {
        Value::Object(o) => {
            let keys: BTreeMap<&String, &Value> = o.iter().collect();
            let mut out = Map::new();
            for (k, v) in keys {
                out.insert(k.clone(), sorted(v));
            }
            Value::Object(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// The one way a value becomes bytes: sorted keys, two spaces, text as
/// written (no `\u` escapes), one newline at the end.
pub fn canonical(v: &Value) -> Vec<u8> {
    let mut out = serde_json::to_vec_pretty(&sorted(v)).expect("a JSON value serializes");
    out.push(b'\n');
    out
}

impl Genome {
    fn put(&mut self, path: String, bytes: Vec<u8>) -> anyhow::Result<()> {
        if !path_ok(&path) {
            bail!("the genome cannot hold a file named {path:?}");
        }
        if self.files.insert(path.clone(), bytes).is_some() {
            bail!("the genome has two files named {path:?}");
        }
        Ok(())
    }

    fn put_json(&mut self, path: String, v: &Value) -> anyhow::Result<()> {
        self.put(path, canonical(v))
    }

    /// Lines such as `pages 4`, one for each top folder or file.
    pub fn summary(&self) -> Vec<String> {
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for path in self.files.keys() {
            *count
                .entry(path.split('/').next().unwrap_or(path))
                .or_default() += 1;
        }
        count.iter().map(|(k, n)| format!("{k} {n}")).collect()
    }
}

/// Where a record's file goes.
fn record_path(type_: &str, id: &str, data: &Value) -> String {
    match type_ {
        "page" => format!("pages/{id}.json"),
        "post" => format!("posts/{id}.json"),
        "composition" => match (data["type"].as_str(), data["version"].as_u64()) {
            (Some(t), Some(v)) => format!("pieces/{t}@{v}.json"),
            _ => format!("pieces/{id}.json"),
        },
        _ => format!("seed/{type_}/{id}.json"),
    }
}

/// Every `/media/<id>` a value refers to.
fn media_ids(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::String(s) => {
            let mut rest = s.as_str();
            while let Some(at) = rest.find("/media/") {
                rest = &rest[at + "/media/".len()..];
                let end = rest
                    .bytes()
                    .position(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
                    .unwrap_or(rest.len());
                if end > 0 {
                    out.insert(rest[..end].to_owned());
                }
                rest = &rest[end..];
            }
        }
        Value::Array(a) => a.iter().for_each(|v| media_ids(v, out)),
        Value::Object(o) => o.values().for_each(|v| media_ids(v, out)),
        _ => {}
    }
}

/// The site's shape. Reads only; the same state gives the same bytes.
pub async fn collect(state: &AppState) -> anyhow::Result<Genome> {
    let mut g = Genome::default();
    let mut media = BTreeSet::new();

    let mut site_name = String::new();
    for (group, _) in SETTINGS_IN {
        let (value, version) = match state.settings.get(group).await {
            Ok(got) => got,
            Err(SettingsError::UnknownGroup) => continue,
            Err(e) => bail!("reading {group} settings: {e}"),
        };
        if version == 0 {
            continue;
        }
        if *group == "site" {
            site_name = value["name"].as_str().unwrap_or_default().to_owned();
        }
        media_ids(&value, &mut media);
        g.put_json(format!("settings/{group}.json"), &value)?;
    }

    for (type_, _) in TYPES_IN {
        let Some(def) = state.modules.entity(type_) else {
            continue;
        };
        if def.retention_days.is_some() || !def.intake_fields.is_empty() {
            bail!("{type_} holds personal data and cannot be in the genome");
        }
        if !state.modules.is_enabled(&def.module) {
            continue;
        }
        let mut after: Option<String> = None;
        loop {
            let page = state
                .entities
                .list_ordered(&def, None, after.as_deref(), 200, ListOrder::Newest)
                .await
                .with_context(|| format!("reading {type_}"))?;
            for row in page["items"].as_array().into_iter().flatten() {
                let id = row["id"].as_str().unwrap_or_default();
                media_ids(&row["data"], &mut media);
                g.put_json(record_path(type_, id, &row["data"]), &row["data"])?;
            }
            after = page["next"].as_str().map(str::to_owned);
            if after.is_none() {
                break;
            }
        }
    }

    type PlanRow = (String, String, String, i64, i64, String, i64);
    let plans: Vec<PlanRow> = sqlx::query_as(
        "SELECT slug, name, description, price_rial, duration_days, quotas, position
         FROM plan ORDER BY slug",
    )
    .fetch_all(&state.read_pool)
    .await?;
    for (slug, name, description, price_rial, duration_days, quotas, position) in plans {
        let quotas: Value = serde_json::from_str(&quotas).unwrap_or_else(|_| json!({}));
        let plan = json!({"slug": slug, "name": name, "description": description,
            "price_rial": price_rial, "duration_days": duration_days, "quotas": quotas,
            "position": position});
        g.put_json(format!("plans/{slug}.json"), &plan)?;
    }

    type TranslationRow = (String, String, String, String, i64);
    let rows: Vec<TranslationRow> = sqlx::query_as(
        "SELECT target_type, target_id, lang, data, published FROM translation
         ORDER BY target_type, target_id, lang",
    )
    .fetch_all(&state.read_pool)
    .await?;
    let mut translations = vec![];
    for (target_type, target_id, lang, data, published) in rows {
        let held = match target_type.as_str() {
            "settings" => SETTINGS_IN.iter().any(|(g, _)| *g == target_id),
            other => TYPES_IN.iter().any(|(t, _)| *t == other),
        };
        if !held {
            continue;
        }
        let data: Value = serde_json::from_str(&data)
            .map_err(|e| anyhow!("stored translation of {target_type} is corrupt: {e}"))?;
        media_ids(&data, &mut media);
        translations.push(json!({"target_type": target_type, "target_id": target_id,
            "lang": lang, "published": published != 0, "data": data}));
    }
    if !translations.is_empty() {
        g.put_json("translations.json".into(), &Value::Array(translations))?;
    }

    let engine = state.config.data_dir.join("engine");
    for name in ["routing.toml", "budgets.toml", "policy.toml", "nodes.toml"] {
        copy_file(&mut g, &engine.join(name), format!("engine/{name}"))?;
    }
    for folder in ["agents", "workflows", "prompts"] {
        for (name, path) in entries(&engine.join(folder))? {
            if path.is_file() && name.ends_with(".toml") {
                copy_file(&mut g, &path, format!("engine/{folder}/{name}"))?;
            } else {
                g.notes.push(format!(
                    "engine/{folder}/{name}: not an engine file, left out"
                ));
            }
        }
    }
    copy_tree(
        &mut g,
        &state.config.data_dir.join("themes/active"),
        "theme",
    )?;

    let mut lock = vec![];
    for id in &media {
        let row: Option<(String, Option<i64>, String)> = sqlx::query_as(
            "SELECT filename, size_bytes, content_type FROM storage_object
             WHERE id = ? AND kind = 'media' AND state = 'ready'",
        )
        .bind(id)
        .fetch_optional(&state.read_pool)
        .await?;
        match row {
            Some((filename, size, content_type)) => lock.push(json!({"id": id,
                "filename": filename, "size_bytes": size, "content_type": content_type})),
            None => g
                .notes
                .push(format!("media {id}: referred to, but not stored")),
        }
    }
    if !lock.is_empty() {
        g.put_json("media.lock".into(), &Value::Array(lock))?;
    }

    let mut modules: Vec<String> = state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["enabled"] == true)
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    modules.sort();
    let base = state.settings.base_lang().await?;
    let base = serde_json::to_value(base)?;
    let mut cell = toml::Table::new();
    cell.insert("format".into(), toml::Value::Integer(FORMAT));
    cell.insert("name".into(), toml::Value::String(site_name));
    cell.insert(
        "base_language".into(),
        toml::Value::String(base.as_str().unwrap_or_default().to_owned()),
    );
    cell.insert(
        "modules".into(),
        toml::Value::Array(modules.into_iter().map(toml::Value::String).collect()),
    );
    g.put("cell.toml".into(), toml::to_string(&cell)?.into_bytes())?;

    let head: Option<(i64, String)> =
        sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&state.read_pool)
            .await?;
    let (seq, hash) = head.unwrap_or_default();
    let mut lock = toml::Table::new();
    lock.insert("event_seq".into(), toml::Value::Integer(seq));
    lock.insert("event_hash".into(), toml::Value::String(hash));
    lock.insert(
        "karb_version".into(),
        toml::Value::String(env!("CARGO_PKG_VERSION").into()),
    );
    g.put(LOCK.into(), toml::to_string(&lock)?.into_bytes())?;
    Ok(g)
}

/// The entries of a folder by name, sorted; empty when there is no folder.
fn entries(dir: &Path) -> anyhow::Result<Vec<(String, PathBuf)>> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Ok(vec![]);
    };
    let mut out = vec![];
    for entry in read {
        let entry = entry?;
        out.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        ));
    }
    out.sort();
    Ok(out)
}

/// Copies one regular file into the tree; a missing one is not an error.
fn copy_file(g: &mut Genome, from: &Path, to: String) -> anyhow::Result<()> {
    let Ok(meta) = std::fs::symlink_metadata(from) else {
        return Ok(());
    };
    if !meta.is_file() || meta.len() > MAX_COPIED || !path_ok(&to) {
        g.notes
            .push(format!("{to}: not a plain small file, left out"));
        return Ok(());
    }
    let bytes = std::fs::read(from).with_context(|| format!("reading {}", from.display()))?;
    g.put(to, bytes)
}

/// Copies a folder of plain files into the tree, at any depth.
fn copy_tree(g: &mut Genome, from: &Path, to: &str) -> anyhow::Result<()> {
    for (name, path) in entries(from)? {
        let meta = std::fs::symlink_metadata(&path)?;
        if meta.is_dir() && path_ok(&name) {
            copy_tree(g, &path, &format!("{to}/{name}"))?;
        } else {
            copy_file(g, &path, format!("{to}/{name}"))?;
        }
    }
    Ok(())
}

/// The tree on disk at `dir`, less anything hidden (`.git`).
pub fn read_tree(dir: &Path) -> anyhow::Result<BTreeMap<String, Vec<u8>>> {
    fn walk(dir: &Path, at: &str, out: &mut BTreeMap<String, Vec<u8>>) -> anyhow::Result<()> {
        for (name, path) in entries(dir)? {
            if name.starts_with('.') {
                continue;
            }
            let rel = if at.is_empty() {
                name
            } else {
                format!("{at}/{name}")
            };
            if std::fs::symlink_metadata(&path)?.is_dir() {
                walk(&path, &rel, out)?;
            } else {
                let bytes =
                    std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
                out.insert(rel, bytes);
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(dir, "", &mut out)?;
    Ok(out)
}

/// How the tree at `dir` differs from `g`: `+ path` is missing on disk,
/// `~ path` differs, `- path` is on disk only. [`LOCK`] is not compared.
pub fn check(dir: &Path, g: &Genome) -> anyhow::Result<Vec<String>> {
    let on_disk = read_tree(dir)?;
    let mut out = vec![];
    for (path, bytes) in &g.files {
        match on_disk.get(path) {
            _ if path == LOCK => {}
            None => out.push(format!("+ {path}")),
            Some(old) if old != bytes => out.push(format!("~ {path}")),
            Some(_) => {}
        }
    }
    for path in on_disk.keys() {
        if path != LOCK && !g.files.contains_key(path) {
            out.push(format!("- {path}"));
        }
    }
    Ok(out)
}

/// Puts the tree at `out`, replacing what was there in one move: the whole
/// tree is written beside it first, so a failure leaves the old one whole.
/// A `.git` folder at `out` is carried over. A folder that is neither empty
/// nor a genome is refused.
pub fn write(out: &Path, g: &Genome) -> anyhow::Result<()> {
    let name = out
        .file_name()
        .ok_or_else(|| anyhow!("{} is not a folder name", out.display()))?
        .to_string_lossy()
        .into_owned();
    let parent = match out.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    if out.exists() && !out.join("cell.toml").exists() && !entries(out)?.is_empty() {
        let only_git = entries(out)?.iter().all(|(n, _)| n == ".git");
        if !only_git {
            bail!(
                "{} is not empty and is not a genome (no cell.toml); nothing written",
                out.display()
            );
        }
    }
    let fresh = parent.join(format!(".{name}.new-{}", std::process::id()));
    let old = parent.join(format!(".{name}.old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&fresh);
    let made = (|| -> anyhow::Result<()> {
        std::fs::create_dir_all(&fresh)?;
        for (path, bytes) in &g.files {
            let file = fresh.join(path);
            if let Some(dir) = file.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&file, bytes).with_context(|| format!("writing {path}"))?;
        }
        if out.join(".git").exists() {
            std::fs::rename(out.join(".git"), fresh.join(".git"))?;
        }
        if out.exists() {
            std::fs::rename(out, &old)?;
        }
        std::fs::rename(&fresh, out)?;
        Ok(())
    })();
    if made.is_err() {
        // Put back what was moved, as far as it can be.
        if fresh.join(".git").exists() && old.exists() {
            let _ = std::fs::rename(fresh.join(".git"), old.join(".git"));
        }
        if old.exists() && !out.exists() {
            let _ = std::fs::rename(&old, out);
        }
        let _ = std::fs::remove_dir_all(&fresh);
    }
    made?;
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// The pack a tree describes, for `karb pack apply` on an empty site, and
/// what the pack format cannot carry. Records keep their file's id as the
/// seed key; a field that points at another record of the tree becomes
/// `@<id>`, and such records are put after the ones they point at.
pub fn to_pack(
    files: &BTreeMap<String, Vec<u8>>,
    modules: &ModuleRegistry,
) -> anyhow::Result<(Pack, Vec<String>)> {
    let json_of = |path: &str| -> anyhow::Result<Option<Value>> {
        files
            .get(path)
            .map(|b| serde_json::from_slice(b).with_context(|| format!("parsing {path}")))
            .transpose()
    };
    let cell = files
        .get("cell.toml")
        .ok_or_else(|| anyhow!("not a genome: no cell.toml"))?;
    let cell: toml::Table =
        toml::from_str(std::str::from_utf8(cell)?).context("parsing cell.toml")?;
    if cell.get("format").and_then(toml::Value::as_integer) != Some(FORMAT) {
        bail!("this genome's format is not {FORMAT}; this karb cannot read it");
    }
    let enabled: Vec<Value> = cell
        .get("modules")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        // The kernel's module and the control room's are not a pack's to switch.
        .filter(|m| !NOT_SWITCHED.contains(m))
        .map(|m| json!(m))
        .collect();

    let mut notes = vec![];
    let (mut pages, mut posts, mut pieces, mut plans) = (vec![], vec![], vec![], vec![]);
    // key -> (type, data)
    let mut seed: BTreeMap<String, (String, Value)> = BTreeMap::new();
    for path in files.keys() {
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["cell.toml"] | ["cell.lock"] | ["settings", _] => {}
            ["pages", _] => pages.extend(json_of(path)?),
            ["posts", _] => posts.extend(json_of(path)?),
            ["pieces", _] => pieces.extend(json_of(path)?),
            ["plans", _] => plans.extend(json_of(path)?),
            ["seed", type_, file] => {
                let key = file.strip_suffix(".json").unwrap_or(file).to_owned();
                let data = json_of(path)?.unwrap_or_default();
                seed.insert(key, ((*type_).to_owned(), data));
            }
            ["translations.json"] | ["media.lock"] => {
                notes.push(format!("{path}: a pack cannot carry it; not applied"));
            }
            ["engine", ..] | ["theme", ..] => {}
            _ => bail!("the genome has a file this karb does not know: {path}"),
        }
    }
    for folder in ["engine", "theme"] {
        if files.keys().any(|p| p.starts_with(&format!("{folder}/"))) {
            notes.push(format!(
                "{folder}/: copy it into the site's data folder by hand"
            ));
        }
    }
    if files.contains_key("settings/ai.json") {
        notes.push("settings/ai.json: a pack cannot carry it; not applied".into());
    }

    // Point each reference at its key, and order rows after what they need.
    let keys: BTreeSet<String> = seed.keys().cloned().collect();
    let mut needs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, (type_, data)) in &mut seed {
        let def = modules
            .entity(type_)
            .ok_or_else(|| anyhow!("seed/{type_}: this build has no such record type"))?;
        let refs: BTreeSet<&str> = def.refs.iter().map(|r| r.field.as_str()).collect();
        let Some(obj) = data.as_object_mut() else {
            bail!("seed/{type_}/{key}.json: not an object");
        };
        for (field, v) in obj.iter_mut() {
            let Some(s) = v.as_str() else { continue };
            if refs.contains(field.as_str()) && keys.contains(s) {
                needs.entry(key.clone()).or_default().push(s.to_owned());
                *v = json!(format!("@{s}"));
            } else if s.starts_with('@') {
                bail!(
                    "seed/{type_}/{key}.json: `{field}` starts with @, which a pack reads as a key"
                );
            }
        }
    }
    let mut ordered: Vec<Value> = vec![];
    let mut done: BTreeSet<String> = BTreeSet::new();
    fn visit(
        key: &str,
        seed: &BTreeMap<String, (String, Value)>,
        needs: &BTreeMap<String, Vec<String>>,
        done: &mut BTreeSet<String>,
        path: &mut Vec<String>,
        out: &mut Vec<Value>,
    ) -> anyhow::Result<()> {
        if done.contains(key) {
            return Ok(());
        }
        if path.iter().any(|k| k == key) {
            bail!("seed rows refer to each other in a circle at {key}");
        }
        path.push(key.to_owned());
        for need in needs.get(key).into_iter().flatten() {
            visit(need, seed, needs, done, path, out)?;
        }
        path.pop();
        done.insert(key.to_owned());
        let (type_, data) = &seed[key];
        out.push(json!({"type": type_, "key": key, "data": data}));
        Ok(())
    }
    for key in seed.keys() {
        visit(key, &seed, &needs, &mut done, &mut vec![], &mut ordered)?;
    }

    let theme = match json_of("settings/theme.json")? {
        Some(t) => t,
        None => serde_json::to_value(karb_core::site::theme::ThemeSettings::default())?,
    };
    let mut pack = json!({
        "id": "genome", "version": 1, "theme": theme, "modules": enabled,
        "pages": pages, "posts": posts, "plans": plans, "seed": ordered,
        "compositions": pieces,
    });
    for (field, group) in [
        ("brain", "brain"),
        ("languages", "languages"),
        ("site", "site"),
        ("chrome", "chrome"),
    ] {
        if let Some(v) = json_of(&format!("settings/{group}.json"))? {
            pack[field] = v;
        }
    }
    if let Some(v) = json_of("settings/layout.json")? {
        pack["layout"] = json!(v["enabled"] == true);
    }
    let pack: Pack = serde_json::from_value(pack).context("the genome does not fit a pack")?;
    Ok((pack, notes))
}

/// [`to_pack`] of the tree on disk at `dir`.
pub fn read(dir: &Path, modules: &ModuleRegistry) -> anyhow::Result<(Pack, Vec<String>)> {
    to_pack(&read_tree(dir)?, modules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_value_gives_the_same_bytes_whatever_the_key_order() {
        let a: Value =
            serde_json::from_str(r#"{"b":[{"z":1,"a":"نیم‌فاصله"}],"a":{"y":null,"x":true}}"#)
                .unwrap();
        let b: Value =
            serde_json::from_str(r#"{"a":{"x":true,"y":null},"b":[{"a":"نیم‌فاصله","z":1}]}"#)
                .unwrap();
        let bytes = canonical(&a);
        assert_eq!(bytes, canonical(&b));
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with("{\n  \"a\": {\n    \"x\": true"), "{text}");
        assert!(text.contains("نیم‌فاصله") && !text.contains("\\u"), "{text}");
        assert!(text.ends_with("}\n") && !text.ends_with("\n\n"));
    }

    #[test]
    fn only_plain_relative_names_are_paths() {
        for ok in [
            "cell.toml",
            "pages/01J8.json",
            "pieces/lib_hero@2.json",
            "seed/service/a-b.json",
        ] {
            assert!(path_ok(ok), "{ok}");
        }
        for bad in [
            "",
            "/etc/passwd",
            "../x",
            "a/../b",
            "a//b",
            ".git/config",
            "a/.hidden",
            "نام.json",
            "a b.json",
            "a\\b",
        ] {
            assert!(!path_ok(bad), "{bad}");
        }
    }

    #[test]
    fn media_ids_are_found_inside_longer_text() {
        let v = json!({"a": "/media/01ABC", "b": ["<img src=\"/media/x_y-9/w800.webp\"> /media/"], "c": 4});
        let mut out = BTreeSet::new();
        media_ids(&v, &mut out);
        assert_eq!(out.into_iter().collect::<Vec<_>>(), ["01ABC", "x_y-9"]);
    }

    #[test]
    fn a_write_replaces_the_tree_keeps_git_and_refuses_a_strange_folder() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("g");
        let mut g = Genome::default();
        g.put("cell.toml".into(), b"format = 1\n".to_vec()).unwrap();
        g.put("pages/a.json".into(), b"{}\n".to_vec()).unwrap();
        g.put(LOCK.into(), b"event_seq = 1\n".to_vec()).unwrap();
        write(&out, &g).unwrap();
        std::fs::create_dir(out.join(".git")).unwrap();
        std::fs::write(out.join(".git/HEAD"), "ref").unwrap();
        assert!(check(&out, &g).unwrap().is_empty());

        let mut next = Genome::default();
        next.put("cell.toml".into(), b"format = 1\n".to_vec())
            .unwrap();
        next.put("pages/b.json".into(), b"{}\n".to_vec()).unwrap();
        next.put(LOCK.into(), b"event_seq = 2\n".to_vec()).unwrap();
        assert_eq!(
            check(&out, &next).unwrap(),
            ["+ pages/b.json", "- pages/a.json"]
        );
        write(&out, &next).unwrap();
        assert!(!out.join("pages/a.json").exists());
        assert_eq!(
            std::fs::read_to_string(out.join(".git/HEAD")).unwrap(),
            "ref"
        );
        assert!(check(&out, &next).unwrap().is_empty());
        // Nothing is left beside it.
        assert_eq!(entries(dir.path()).unwrap().len(), 1);

        let other = dir.path().join("other");
        std::fs::create_dir(&other).unwrap();
        std::fs::write(other.join("notes.txt"), "mine").unwrap();
        assert!(write(&other, &g).is_err());
        assert_eq!(
            std::fs::read_to_string(other.join("notes.txt")).unwrap(),
            "mine"
        );
    }

    #[test]
    fn a_name_the_tree_cannot_hold_is_refused() {
        let mut g = Genome::default();
        assert!(g.put("../x".into(), vec![]).is_err());
        g.put("a.json".into(), vec![]).unwrap();
        assert!(g.put("a.json".into(), vec![]).is_err());
    }
}
