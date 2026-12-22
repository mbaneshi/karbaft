//! `karb pack apply --pack <dir>` on a directory written by
//! `karb home export`: a site's repository is also a pack (ADR 0808, K1
//! task 2).
//!
//! The same rule as any pack: it adds only what is missing and never
//! overwrites. Every write is a command run by the pack's system actor, so
//! rows are validated and recorded like any other.
//!
//! **Ids are kept.** A file is named by its row's id and rows point at each
//! other by id, so a row is created under the id it had. That is what makes
//! an export after an apply write the same files. The id comes from the
//! command context's id source, for the one row the command creates.
//!
//! **Only what an export may write is read.** A record type outside
//! [`home::RECORD_TYPES`] or a settings group outside
//! [`home::SETTINGS_GROUPS`] is refused, so a repository edited elsewhere
//! cannot reach personal data or a withheld group. Every file is read and
//! checked before the first write. `definitions/` describes the shapes and
//! is not applied.

use crate::app::AppState;
use crate::home;
use crate::pack::{self, PackChange};
use anyhow::{Context, anyhow, bail, ensure};
use karb_core::{ctx::Ctx, ids::IdGen};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The name these rows carry in the pack ledger: a row the owner deleted
/// after an apply is not brought back by the next one.
const LEDGER: &str = "home";

/// Settings groups in the order they are applied: the language decides how
/// every later text is saved.
const GROUP_ORDER: &[&str] = &["languages", "theme", "site", "chrome", "layout"];

/// True for a directory an export wrote: `HEAD.json` and `modules.json`,
/// and no `pack.json`.
pub fn is_export(dir: &Path) -> bool {
    dir.join("HEAD.json").is_file()
        && dir.join("modules.json").is_file()
        && !dir.join("pack.json").exists()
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
    data: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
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

fn parse<T: serde::de::DeserializeOwned>(dir: &Path, rel: &str) -> anyhow::Result<T> {
    let bytes = std::fs::read(dir.join(rel)).with_context(|| format!("reading {rel}"))?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing {rel}"))
}

fn read(state: &AppState, dir: &Path) -> anyhow::Result<Home> {
    let mut home = Home {
        modules: parse(dir, "modules.json")?,
        settings: BTreeMap::new(),
        records: vec![],
        translations: vec![],
    };
    // Refuses a symbolic link anywhere in the directories read below.
    for rel in home::owned_on_disk(dir)? {
        let parts: Vec<&str> = rel.split('/').collect();
        match parts.as_slice() {
            ["settings", file] => {
                let group = file
                    .strip_suffix(".json")
                    .ok_or_else(|| anyhow!("{rel}: not a .json file"))?;
                ensure!(
                    home::SETTINGS_GROUPS.contains(&group),
                    "{rel}: the settings group `{group}` is not one an export carries"
                );
                home.settings.insert(group.to_owned(), parse(dir, &rel)?);
            }
            ["records", type_, _] => {
                let record: Record = parse(dir, &rel)?;
                ensure!(
                    home::RECORD_TYPES.contains(type_) && record.type_ == *type_,
                    "{rel}: not a record type an export carries"
                );
                ensure!(
                    id_ok(&record.id)
                        && rel == format!("records/{type_}/{}.json", home::safe_name(&record.id)),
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
            ["translations", ..] => home.translations.push(parse(dir, &rel)?),
            ["definitions", _] | ["modules.json"] | ["HEAD.json"] => {}
            _ => bail!("{rel}: not a file an export writes"),
        }
    }
    Ok(home)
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

/// Applies the export in `dir` to the site, or with `dry_run` says what it
/// would add. A change is `+` for added and `=` for kept.
pub async fn apply(state: &AppState, dir: &Path, dry_run: bool) -> anyhow::Result<Vec<PackChange>> {
    let home = read(state, dir)?;
    let fresh = pack::is_fresh(state).await?;
    let ctx = pack::system_ctx(state);
    let mut out = vec![];
    let change = |added: bool, kind: &str, slug: String| {
        let kind = kind.to_owned();
        match added {
            true => PackChange::Added { kind, slug },
            false => PackChange::Kept { kind, slug },
        }
    };

    // A module that holds rows of the export must be on while they are
    // made; on a fresh site it is switched off again afterwards.
    let listed: Vec<String> = home
        .modules
        .iter()
        .filter(|m| m.enabled)
        .map(|m| m.id.clone())
        .collect();
    let needed: BTreeSet<String> = home
        .records
        .iter()
        .filter_map(|r| state.modules.entity(&r.type_))
        .map(|def| def.module.to_string())
        .collect();
    let mut off_again = vec![];
    let mut list = listed.clone();
    if fresh {
        for id in &needed {
            if !list.contains(id) && id != "site" {
                list.push(id.clone());
                off_again.push(id.clone());
            }
        }
    }
    pack::switch_modules(state, &ctx, Some(&list), fresh, dry_run, &mut out).await?;
    out.retain(|c| match c {
        PackChange::Added { slug, .. } | PackChange::Kept { slug, .. } => !off_again
            .iter()
            .any(|id| slug.strip_prefix(id.as_str()) == Some(" on")),
    });

    for group in GROUP_ORDER {
        let Some(value) = home.settings.get(*group) else {
            continue;
        };
        let (_, version) = state
            .settings
            .get(group)
            .await
            .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
        if version == 0 && !dry_run {
            let input = json!({"group": group, "value": value, "version": 0});
            pack::run(state, &ctx, "settings.update", input).await?;
        }
        out.push(change(version == 0, "settings", (*group).to_owned()));
    }

    // Rows point at rows, and the files say nothing about order: what is
    // refused now is tried again after the others, until a round adds none.
    let mut waiting: Vec<&Record> = vec![];
    for record in &home.records {
        let def = state
            .modules
            .entity(&record.type_)
            .expect("checked in read");
        let key = format!("{}/{}", record.type_, record.id);
        let slug_taken = match record.type_.as_str() {
            "page" | "post" => {
                let slug = record.data["slug"].as_str().unwrap_or_default();
                pack::slug_exists(state, &def.table, slug).await?
            }
            _ => false,
        };
        if slug_taken
            || pack::row_exists(state, &def.table, &record.id).await?
            || pack::ledger_get(state, LEDGER, &key).await?.is_some()
        {
            out.push(change(false, "record", key));
        } else {
            waiting.push(record);
        }
    }
    // Pieces first: a page names the pieces it is built from.
    waiting.sort_by_key(|r| (r.type_ != "composition", r.type_.clone(), r.id.clone()));
    while !waiting.is_empty() && !dry_run {
        let mut refused = vec![];
        let mut errors = vec![];
        let before = waiting.len();
        let mut made_pieces = false;
        for record in waiting {
            match create(state, &ctx, record).await {
                Ok(()) => {
                    let key = format!("{}/{}", record.type_, record.id);
                    pack::ledger_put(state, LEDGER, &key, &record.type_, &record.id).await?;
                    made_pieces |= record.type_ == "composition";
                    out.push(change(true, "record", key));
                }
                Err(e) => {
                    errors.push(format!("{}/{}: {e}", record.type_, record.id));
                    refused.push(record);
                }
            }
        }
        if made_pieces {
            karb_core::site::library::sync(&mut *state.pool.acquire().await?).await?;
        }
        if refused.len() == before {
            bail!("these rows were refused:\n{}", errors.join("\n"));
        }
        waiting = refused;
    }
    for record in waiting {
        let key = format!("{}/{}", record.type_, record.id);
        out.push(change(true, "record", key));
    }

    for t in &home.translations {
        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?",
        )
        .bind(&t.target_type)
        .bind(&t.target_id)
        .bind(&t.lang)
        .fetch_one(&state.pool)
        .await?;
        let slug = format!("{}/{}/{}", t.lang, t.target_type, t.target_id);
        if exists == 0 && !dry_run {
            let fields: BTreeMap<&String, &Value> =
                t.data.iter().map(|(k, v)| (k, &v["text"])).collect();
            let input = json!({"target_type": t.target_type, "target_id": t.target_id,
                "lang": t.lang, "fields": fields, "published": true});
            pack::run(state, &ctx, "translation.set", input)
                .await
                .with_context(|| slug.clone())?;
        }
        out.push(change(exists == 0, "translation", slug));
    }

    if !dry_run {
        for id in &off_again {
            set_module(state, &ctx, id, false).await?;
        }
    }
    Ok(out)
}
