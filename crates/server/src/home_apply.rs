//! `karb pack apply --pack <dir>` on a directory written by
//! `karb home export`: a site's repository is also a pack (ADR 0808, K1
//! task 2).
//!
//! The same rule as any pack: it adds only what is missing and never
//! overwrites. Every write is a command run by the pack's system actor, so
//! rows are validated and recorded like any other. What the owner deleted
//! after an apply is not brought back (the pack ledger).
//!
//! **All or nothing.** The apply is first rehearsed on a copy of the site's
//! database. If anything is refused there, nothing is written to the site;
//! what the rehearsal did is what a dry run prints.
//!
//! **A whole export only.** `MANIFEST.json` lists every file with its
//! SHA-256. A missing, changed or unlisted file, an unfinished export or a
//! list in an unknown format is refused. A tree changed by hand (it is made
//! to be kept in git) needs `--edited`, which still refuses a missing file.
//!
//! **Ids are kept.** A file is named by its row's id and rows point at each
//! other by id, so a row is created under the id it had. That is what makes
//! an export after an apply write the same files. The id comes from the
//! command context's id source, for the one row the command creates.
//!
//! **Only what an export may write is read.** A record type outside
//! [`home::RECORD_TYPES`] or a settings group outside
//! [`home::SETTINGS_GROUPS`] is refused, so a repository edited elsewhere
//! cannot reach personal data or a withheld group. A module or a field this
//! version does not know is refused too, never dropped. `definitions/`
//! describes the shapes and is not applied.
//!
//! **What is left to do is said.** A home does not carry users, staff, their
//! working hours, payment details or pictures. After the rows are written
//! the report lists what a person must still enter before the site works.

use crate::app::AppState;
use crate::home;
use crate::pack::{self, PackChange};
use anyhow::{Context, anyhow, bail, ensure};
use karb_core::{config::Config, ctx::Ctx, ids::IdGen, translation::base_fields};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The name these rows carry in the pack ledger: a row the owner deleted
/// after an apply is not brought back by the next one.
const LEDGER: &str = home::HOME_LEDGER;

/// Settings groups in the order they are applied: the language decides how
/// every later text is saved.
const GROUP_ORDER: &[&str] = &[
    "languages",
    "theme",
    "site",
    "chrome",
    "layout",
    "header",
    "phone",
];

/// True for a directory an export wrote, or started to: it is then read
/// here, and an incomplete one is refused with the reason. A directory with
/// a `pack.json` is an ordinary pack.
pub fn is_export(dir: &Path) -> bool {
    !dir.join("pack.json").exists()
        && (dir.join(home::MARKER).exists()
            || dir.join(home::MANIFEST).exists()
            || (dir.join("HEAD.json").is_file() && dir.join("modules.json").is_file()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    #[serde(rename = "type")]
    type_: String,
    data: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Translation {
    target_type: String,
    target_id: String,
    lang: String,
    data: BTreeMap<String, Field>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    text: String,
    source_hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    count: usize,
    files: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Money {
    code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Seeded {
    pack: String,
    key: String,
    #[serde(rename = "type")]
    type_: String,
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModuleSwitch {
    id: String,
    enabled: bool,
}

/// An export, read and checked, before anything is written.
struct Home {
    modules: Vec<ModuleSwitch>,
    settings: BTreeMap<String, Value>,
    records: Vec<Record>,
    translations: Vec<Translation>,
    /// Absent in an export made before the currency was written.
    currency: Option<String>,
    ledger: Vec<Seeded>,
}

/// Gives the wanted id once, then ordinary ids (the event and the version of
/// the same command take theirs after the row).
struct OneId(Mutex<Option<String>>, Arc<dyn IdGen>);

impl IdGen for OneId {
    fn new_id(&self) -> String {
        let wanted = self.0.lock().expect("no panic holds this lock").take();
        wanted.unwrap_or_else(|| self.1.new_id())
    }
}

fn id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse<T: serde::de::DeserializeOwned>(
    files: &BTreeMap<String, Vec<u8>>,
    rel: &str,
) -> anyhow::Result<T> {
    let bytes = files
        .get(rel)
        .ok_or_else(|| anyhow!("{rel} is missing from this export"))?;
    serde_json::from_slice(bytes).with_context(|| format!("parsing {rel}"))
}

/// Holds the tree against its manifest; returns, for an `edited` tree, the
/// files that differ from the list.
fn check_manifest(files: &BTreeMap<String, Vec<u8>>, edited: bool) -> anyhow::Result<Vec<String>> {
    let head: Value = parse(files, home::MANIFEST)?;
    ensure!(
        head["format"] == 1,
        "MANIFEST.json is in a format this version does not know"
    );
    let list: Manifest = parse(files, home::MANIFEST)?;
    ensure!(
        list.format == 1 && list.count == list.files.len(),
        "MANIFEST.json does not agree with itself: export again"
    );
    for rel in list.files.keys() {
        ensure!(
            files.contains_key(rel),
            "{rel} is listed in MANIFEST.json but missing: this export is incomplete"
        );
    }
    let mut differs = vec![];
    for (rel, bytes) in files {
        if rel == home::MANIFEST {
            continue;
        }
        let sum: String = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let what = match list.files.get(rel) {
            Some(listed) if *listed == sum => continue,
            Some(_) => format!("{rel} changed since the export"),
            None => format!("{rel} is not listed in MANIFEST.json"),
        };
        ensure!(edited, "{what}; if the change is yours, pass --edited");
        differs.push(what);
    }
    Ok(differs)
}

fn read(state: &AppState, dir: &Path, edited: bool) -> anyhow::Result<(Home, Vec<String>)> {
    ensure!(
        !dir.join(home::MARKER).exists(),
        "this export did not finish: run the export again"
    );
    ensure!(
        dir.join(home::MANIFEST).is_file(),
        "this export has no MANIFEST.json: export again"
    );
    ensure!(
        dir.join("HEAD.json").is_file(),
        "HEAD.json is missing: this export is incomplete"
    );
    // Refuses a symbolic link anywhere in what is read below.
    let mut files = BTreeMap::new();
    for rel in home::owned_on_disk(dir)? {
        let bytes = std::fs::read(dir.join(&rel)).with_context(|| format!("reading {rel}"))?;
        files.insert(rel, bytes);
    }
    let differs = check_manifest(&files, edited)?;
    let mut home = Home {
        modules: parse(&files, "modules.json")?,
        settings: BTreeMap::new(),
        records: vec![],
        translations: vec![],
        currency: None,
        ledger: vec![],
    };
    let known: BTreeSet<String> = module_ids(state).into_iter().collect();
    for m in &home.modules {
        ensure!(
            !m.enabled || known.contains(&m.id),
            "modules.json: this build does not have the module `{}`",
            m.id
        );
    }
    for rel in files.keys() {
        ensure!(rel.ends_with(".json"), "{rel}: not a file an export writes");
        let parts: Vec<&str> = rel.split('/').collect();
        match parts.as_slice() {
            ["settings", file] => {
                let group = file
                    .strip_suffix(".json")
                    .ok_or_else(|| anyhow!("{rel}: not a file an export writes"))?;
                ensure!(
                    home::SETTINGS_GROUPS.contains(&group),
                    "{rel}: the settings group `{group}` is not one an export carries"
                );
                home.settings.insert(group.to_owned(), parse(&files, rel)?);
            }
            ["records", type_, _] => {
                let record: Record = parse(&files, rel)?;
                ensure!(
                    home::RECORD_TYPES.contains(type_) && record.type_ == *type_,
                    "{rel}: not a record type an export carries"
                );
                ensure!(
                    id_ok(&record.id)
                        && *rel == format!("records/{type_}/{}.json", home::safe_name(&record.id)),
                    "{rel}: the id inside does not match the file's name"
                );
                let def = state
                    .modules
                    .entity(type_)
                    .ok_or_else(|| anyhow!("{rel}: this build has no record type `{type_}`"))?;
                ensure!(
                    home::exportable(&def),
                    "{rel}: the type `{type_}` holds personal data"
                );
                ensure!(record.data.is_object(), "{rel}: `data` must be an object");
                home.records.push(record);
            }
            ["translations", _, _, _] => home.translations.push(parse(&files, rel)?),
            ["currency.json"] => home.currency = Some(parse::<Money>(&files, rel)?.code),
            ["pack_ledger.json"] => {
                home.ledger = parse(&files, rel)?;
                for s in &home.ledger {
                    ensure!(
                        s.pack != LEDGER && !s.pack.is_empty() && !s.key.is_empty(),
                        "{rel}: not an entry an export writes"
                    );
                }
            }
            ["definitions", _] | ["modules.json"] | ["HEAD.json"] | ["MANIFEST.json"] => {}
            _ => bail!("{rel}: not a file an export writes"),
        }
    }
    Ok((home, differs))
}

fn module_ids(state: &AppState) -> Vec<String> {
    state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect()
}

/// The first thing `file` holds that `stored` has no place for. Values are
/// not compared (a command may normalise text); only nothing may be dropped.
fn dropped(file: &Value, stored: &Value) -> Option<String> {
    match (file, stored) {
        (Value::Object(f), Value::Object(s)) => f.iter().find_map(|(k, v)| match s.get(k) {
            Some(had) => dropped(v, had).map(|rest| format!("{k}/{rest}")),
            None if v.is_null() => None,
            None => Some(format!("{k}/")),
        }),
        (Value::Array(f), Value::Array(s)) => {
            f.iter().enumerate().find_map(|(i, v)| match s.get(i) {
                Some(had) => dropped(v, had).map(|rest| format!("{i}/{rest}")),
                None => Some(format!("{i}/")),
            })
        }
        _ => None,
    }
}

/// One `<type>.create` under the row's own id.
async fn create(state: &AppState, ctx: &Ctx, record: &Record) -> anyhow::Result<()> {
    let ctx = Ctx {
        ids: Arc::new(OneId(Mutex::new(Some(record.id.clone())), ctx.ids.clone())),
        ..ctx.clone()
    };
    let name = format!("{}.create", record.type_);
    let made = state
        .commands
        .run(&ctx, &name, json!({ "data": record.data }))
        .await
        .map_err(|e| anyhow!("{name}: {e}"))?;
    ensure!(
        made["id"] == record.id.as_str(),
        "{name} did not keep the id `{}`",
        record.id
    );
    Ok(())
}

async fn set_module(state: &AppState, ctx: &Ctx, id: &str, enabled: bool) -> anyhow::Result<()> {
    let input = json!({"module": id, "enabled": enabled});
    pack::run(state, ctx, "modules.set_enabled", input).await
}

/// What an apply did, or with a dry run would do.
#[derive(Debug)]
pub struct Report {
    /// Files of an edited tree that differ from its manifest.
    pub differs: Vec<String>,
    pub changes: Vec<PackChange>,
    /// What a person must still enter before the site can work.
    pub to_enter: Vec<String>,
}

/// Applies the export in `dir` to the site, or with `dry_run` says what it
/// would add. A change is `+` for added and `=` for kept. `edited` accepts
/// files that differ from the manifest.
pub async fn apply(
    state: &AppState,
    dir: &Path,
    dry_run: bool,
    edited: bool,
) -> anyhow::Result<Report> {
    let (home, differs) = read(state, dir, edited)?;
    if let Some(theirs) = &home.currency {
        let ours = karb_core::settings::currency_in(&mut *state.pool.acquire().await?).await?;
        ensure!(
            theirs == ours.code(),
            "nothing was written: this home's amounts are in {theirs} and this site is in {}; \
             a site's currency never changes, so make the new site with `currency = \"{theirs}\"`",
            ours.code()
        );
    }
    let rehearsed = rehearse(state, &home)
        .await
        .map_err(|e| anyhow!("nothing was written: {e:#}"))?;
    let (changes, to_enter) = match dry_run {
        true => rehearsed,
        false => {
            let changes = write(state, &home).await?;
            (changes, to_enter(state, &home).await?)
        }
    };
    Ok(Report {
        differs,
        changes,
        to_enter,
    })
}

/// The whole apply on a throwaway copy of the database.
async fn rehearse(state: &AppState, home: &Home) -> anyhow::Result<(Vec<PackChange>, Vec<String>)> {
    // The copy holds everything the site holds, so it stays in the site's
    // own data folder, for its own user, and is removed when dropped.
    let mut place = tempfile::Builder::new();
    place.prefix("rehearsal-");
    #[cfg(unix)]
    place.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    let tmp = place
        .tempdir_in(&state.config.data_dir)
        .context("a place for the rehearsal")?;
    let copy = tmp.path().join(karb_core::db::DB_FILE);
    let copy = copy.to_str().context("the temporary path is not UTF-8")?;
    sqlx::query("VACUUM INTO ?")
        .bind(copy)
        .execute(&state.pool)
        .await
        .context("copying the database for a rehearsal")?;
    let mut config: Config = (*state.config).clone();
    config.data_dir = tmp.path().to_path_buf();
    let caps = crate::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let trial = crate::app::build_state(config, modules, caps).await?;
    let out = async {
        let changes = write(&trial, home).await?;
        anyhow::Ok((changes, to_enter(&trial, home).await?))
    }
    .await;
    trial.pool.close().await;
    trial.read_pool.close().await;
    out
}

/// The apply itself. A failure puts the module switches back.
async fn write(state: &AppState, home: &Home) -> anyhow::Result<Vec<PackChange>> {
    let ctx = pack::system_ctx(state);
    let before: Vec<(String, bool)> = module_ids(state)
        .into_iter()
        .map(|id| {
            let on = state.modules.is_enabled(&id);
            (id, on)
        })
        .collect();
    let out = write_all(state, &ctx, home, &before).await;
    if out.is_err() {
        for (id, on) in &before {
            if state.modules.is_enabled(id) != *on {
                set_module(state, &ctx, id, *on).await?;
            }
        }
    }
    out
}

fn line(added: bool, kind: &str, slug: String) -> PackChange {
    let kind = kind.to_owned();
    match added {
        true => PackChange::Added { kind, slug },
        false => PackChange::Kept { kind, slug },
    }
}

async fn write_all(
    state: &AppState,
    ctx: &Ctx,
    home: &Home,
    before: &[(String, bool)],
) -> anyhow::Result<Vec<PackChange>> {
    let fresh = pack::is_fresh(state).await?;
    let mut out = vec![];
    let known: BTreeSet<&str> = before.iter().map(|(id, _)| id.as_str()).collect();

    // On a fresh site a module that holds rows of the export is on while
    // they are made, and off again afterwards if the export has it off.
    let listed: Vec<String> = home
        .modules
        .iter()
        .filter(|m| m.enabled)
        .map(|m| m.id.clone())
        .collect();
    let mut list = listed.clone();
    let mut off_again: Vec<String> = vec![];
    if fresh {
        for record in &home.records {
            let Some(def) = state.modules.entity(&record.type_) else {
                continue;
            };
            let id = def.module.to_string();
            if id != "site" && !list.contains(&id) {
                list.push(id.clone());
                off_again.push(id);
            }
        }
    }
    pack::switch_modules(state, ctx, Some(&list), fresh, false, &mut out).await?;
    out.retain(|c| match c {
        PackChange::Added { slug, .. } | PackChange::Kept { slug, .. } => !off_again
            .iter()
            .any(|id| slug.strip_prefix(id.as_str()) == Some(" on")),
    });
    for m in home
        .modules
        .iter()
        .filter(|m| !known.contains(m.id.as_str()))
    {
        let slug = format!("{} (not in this build, and off in the export)", m.id);
        out.push(line(false, "module", slug));
    }

    for group in GROUP_ORDER {
        let Some(value) = home.settings.get(*group) else {
            continue;
        };
        let (_, version) = state
            .settings
            .get(group)
            .await
            .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
        if version == 0 {
            let input = json!({"group": group, "value": value, "version": 0});
            pack::run(state, ctx, "settings.update", input)
                .await
                .with_context(|| format!("settings/{group}.json"))?;
            let (stored, _) = state
                .settings
                .get(group)
                .await
                .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
            if let Some(field) = dropped(value, &stored) {
                bail!("settings/{group}.json: this version does not know `{field}`");
            }
        }
        out.push(line(version == 0, "settings", (*group).to_owned()));
    }

    // Rows point at rows, and the files say nothing about order: what is
    // refused now is tried again after the others, until a round adds none.
    let mut waiting: Vec<&Record> = vec![];
    let mut made: BTreeSet<(String, String)> = BTreeSet::new();
    for record in &home.records {
        let def = state
            .modules
            .entity(&record.type_)
            .expect("checked in read");
        let key = format!("{}/{}", record.type_, record.id);
        if pack::row_exists(state, &def.table, &record.id).await? {
            pack::ledger_put(state, LEDGER, &key, &record.type_, &record.id).await?;
            out.push(line(false, "record", key));
            continue;
        }
        let why = if pack::ledger_get(state, LEDGER, &key).await?.is_some() {
            Some("deleted here".to_owned())
        } else if matches!(record.type_.as_str(), "page" | "post")
            && pack::slug_exists(
                state,
                &def.table,
                record.data["slug"].as_str().unwrap_or_default(),
            )
            .await?
        {
            Some("this site has another at that address".to_owned())
        } else if def.module != "site" && !state.modules.is_enabled(&def.module) {
            Some(format!("the module {} is off here", def.module))
        } else {
            None
        };
        match why {
            Some(why) => out.push(line(false, "record", format!("{key} ({why})"))),
            None => waiting.push(record),
        }
    }
    // Pieces first: a page names the pieces it is built from.
    waiting.sort_by_key(|r| (r.type_ != "composition", r.type_.clone(), r.id.clone()));
    while !waiting.is_empty() {
        let mut refused = vec![];
        let mut errors = vec![];
        let tried = waiting.len();
        let mut made_pieces = false;
        for record in waiting {
            let key = format!("{}/{}", record.type_, record.id);
            match create(state, ctx, record).await {
                Ok(()) => {
                    let def = state
                        .modules
                        .entity(&record.type_)
                        .expect("checked in read");
                    let stored: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                        "SELECT data FROM {} WHERE id = ?",
                        def.table
                    )))
                    .bind(&record.id)
                    .fetch_one(&state.pool)
                    .await?;
                    if let Some(field) = dropped(&record.data, &serde_json::from_str(&stored)?) {
                        bail!("records/{key}.json: this version does not know `data/{field}`");
                    }
                    pack::ledger_put(state, LEDGER, &key, &record.type_, &record.id).await?;
                    made_pieces |= record.type_ == "composition";
                    made.insert((record.type_.clone(), record.id.clone()));
                    out.push(line(true, "record", key));
                }
                Err(e) => {
                    errors.push(format!("records/{key}.json: {e}"));
                    refused.push(record);
                }
            }
        }
        if made_pieces {
            karb_core::site::library::sync(&mut *state.pool.acquire().await?).await?;
        }
        if refused.len() == tried {
            bail!("these rows were refused:\n{}", errors.join("\n"));
        }
        waiting = refused;
    }

    for t in &home.translations {
        translate(state, ctx, t, &made, &mut out).await?;
    }

    let mut seeds: BTreeMap<&str, bool> = BTreeMap::new();
    for s in &home.ledger {
        let known = pack::ledger_get(state, &s.pack, &s.key).await?.is_some();
        if !known {
            pack::ledger_put(state, &s.pack, &s.key, &s.type_, &s.id).await?;
        }
        *seeds.entry(&s.pack).or_default() |= !known;
    }
    for (name, added) in seeds {
        out.push(line(added, "seeds of", name.to_owned()));
    }

    for id in &off_again {
        set_module(state, ctx, id, false).await?;
        let was_on = before.iter().any(|(m, on)| m == id && *on);
        let slug = format!("{id} off (on only while its rows were made)");
        out.push(line(was_on, "module", slug));
    }
    Ok(out)
}

/// How many rows of `type_` the site has; 0 for a type this build lacks.
async fn rows(state: &AppState, type_: &str) -> anyhow::Result<i64> {
    let Some(def) = state.modules.entity(type_) else {
        return Ok(0);
    };
    let sql = format!("SELECT COUNT(*) FROM {}", def.table);
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(&state.pool)
        .await?)
}

async fn count(state: &AppState, sql: &'static str) -> anyhow::Result<i64> {
    Ok(sqlx::query_scalar(sql).fetch_one(&state.pool).await?)
}

/// The ids of the pictures named in `value`: every `/media/<id>` in any text,
/// and the bare id of a field its schema marks as a stored picture.
fn pictures(root: &Value, schema: &Value, value: &Value, out: &mut BTreeSet<String>) {
    let schema = schema["$ref"]
        .as_str()
        .and_then(|r| r.strip_prefix('#'))
        .and_then(|pointer| root.pointer(pointer))
        .unwrap_or(schema);
    match value {
        Value::String(text) => {
            if schema["x-widget"] == "image_file" && id_ok(text) {
                out.insert(text.clone());
            }
            for after in text.split("/media/").skip(1) {
                let id: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if id_ok(&id) {
                    out.insert(id);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                pictures(root, &schema["items"], item, out);
            }
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                pictures(root, &schema["properties"][name], field, out);
            }
        }
        _ => {}
    }
}

/// What the home could not bring, of what this site needs to work.
async fn to_enter(state: &AppState, home: &Home) -> anyhow::Result<Vec<String>> {
    // Whether the module that has this record type is on. A module is never
    // named here, only the types the answer is about.
    let on = |type_: &str| {
        state
            .modules
            .entity(type_)
            .is_some_and(|d| state.modules.is_enabled(&d.module))
    };
    let mut out = vec![];
    // A home written without the two files a later release writes (FD-72).
    if home.currency.is_none() {
        let ours = karb_core::settings::currency_in(&mut *state.pool.acquire().await?).await?;
        out.push(format!(
            "check the currency: this home does not say which money its amounts are in, \
             and this site is in {}",
            ours.code()
        ));
        out.push(
            "check after applying a pack again: this home does not say which sample rows \
             were deleted, so a deleted one may come back"
                .to_owned(),
        );
    }
    if count(state, "SELECT COUNT(*) FROM users").await? == 0 {
        out.push("an owner account (`karb user create-owner`): a home holds no users".to_owned());
    }
    if on("service")
        && rows(state, "service").await? > 0
        && (rows(state, "provider").await? == 0
            || rows(state, "provider_service").await? == 0
            || rows(state, "availability_rule").await? == 0)
    {
        out.push(
            "staff, the services each one does and their working hours: \
             nothing can be booked until all three are entered"
                .to_owned(),
        );
    }
    if on("shop_product")
        && rows(state, "shop_product").await? > 0
        && rows(state, "shop_settings").await? == 0
    {
        out.push("the shop's payment details (card number and the name on it)".to_owned());
    }
    let alerts = "SELECT COUNT(*) FROM settings WHERE \"group\" = 'notify'";
    if (on("lead") || on("service")) && count(state, alerts).await? == 0 {
        out.push("where the owner is told of a new request (the alerts settings)".to_owned());
    }

    let mut named = BTreeSet::new();
    for record in &home.records {
        if let Some(def) = state.modules.entity(&record.type_) {
            pictures(&def.schema, &def.schema, &record.data, &mut named);
        }
    }
    let groups = state.registry.schemas();
    for (group, value) in &home.settings {
        let schema = groups["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|g| g["group"] == group.as_str())
            .map_or(&Value::Null, |g| &g["schema"]);
        pictures(schema, schema, value, &mut named);
    }
    for id in named {
        let there: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM storage_object WHERE id = ? AND state = 'ready'",
        )
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
        if there == 0 {
            out.push(format!(
                "the picture {id}: the site names it and does not have it (restore it from a backup)"
            ));
        }
    }
    Ok(out)
}

/// One published translation. It is skipped, and said, when this site has no
/// text for it to translate: the same rule as for a row.
async fn translate(
    state: &AppState,
    ctx: &Ctx,
    t: &Translation,
    made: &BTreeSet<(String, String)>,
    out: &mut Vec<PackChange>,
) -> anyhow::Result<()> {
    let slug = format!("{}/{}/{}", t.lang, t.target_type, t.target_id);
    let key = format!("translation/{slug}");
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?",
    )
    .bind(&t.target_type)
    .bind(&t.target_id)
    .bind(&t.lang)
    .fetch_one(&state.pool)
    .await?;
    if exists > 0 {
        pack::ledger_put(state, LEDGER, &key, "translation", &t.target_id).await?;
        out.push(line(false, "translation", slug));
        return Ok(());
    }
    let why = 'why: {
        if pack::ledger_get(state, LEDGER, &key).await?.is_some() {
            break 'why Some("deleted here");
        }
        let there = match t.target_type.as_str() {
            "page" => pack::row_exists(state, "site_page", &t.target_id).await?,
            "post" => pack::row_exists(state, "site_post", &t.target_id).await?,
            // A settings group has its defaults from the start; the text
            // comparison below tells whether it is the translated one.
            "settings" => matches!(t.target_id.as_str(), "site" | "chrome"),
            _ => bail!("translations/{slug}.json: not something this version translates"),
        };
        if !there {
            break 'why Some("what it translates is not on this site");
        }
        let (languages, _) = state
            .settings
            .get("languages")
            .await
            .map_err(|e| anyhow!("reading languages settings: {e}"))?;
        if !languages["enabled"]
            .as_array()
            .is_some_and(|l| l.iter().any(|v| v == t.lang.as_str()))
        {
            break 'why Some("the language is off here");
        }
        // Text that was already here may not be the text that was translated.
        if !made.contains(&(t.target_type.clone(), t.target_id.clone())) {
            let base = base_fields(
                &mut *state.pool.acquire().await?,
                &t.target_type,
                &t.target_id,
            )
            .await?;
            let same = base.len() == t.data.len()
                && base.iter().all(|(path, text)| {
                    t.data
                        .get(path)
                        .is_some_and(|f| f.source_hash == karb_core::translation::source_hash(text))
                });
            if !same {
                break 'why Some("the text here differs");
            }
        }
        None
    };
    if let Some(why) = why {
        out.push(line(false, "translation", format!("{slug} ({why})")));
        return Ok(());
    }
    let fields: BTreeMap<&String, &String> = t.data.iter().map(|(k, f)| (k, &f.text)).collect();
    let input = json!({"target_type": t.target_type, "target_id": t.target_id,
        "lang": t.lang, "fields": fields, "published": true});
    pack::run(state, ctx, "translation.set", input)
        .await
        .with_context(|| format!("translations/{slug}.json"))?;
    pack::ledger_put(state, LEDGER, &key, "translation", &t.target_id).await?;
    out.push(line(true, "translation", slug));
    Ok(())
}
