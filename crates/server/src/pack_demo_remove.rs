//! `karb pack demo-remove`: a sample site stops being a sample.
//!
//! What a pack's demo data made is taken away through the ordinary
//! `<type>.delete` commands, only while nobody has touched it: the row's one
//! event is its creation by the system (or [`DEMO_ACTOR`]), it is still at
//! version 1 and has no translation. A row a visitor or the owner added is
//! never sample data; when it points (`x-ref`) at a sample row, both stay and
//! both are listed. Sample people are known by their actor; content rows and
//! posts are told from the pack's own by the pack's `demo.json`, so the pack
//! is needed.
//!
//! The lines printed carry a type, an id, a post's slug or an import's key,
//! never a row's data. The marker goes last (see [`Options`]).

use crate::app::AppState;
use crate::pack::Pack;
use crate::pack_demo::{DEMO_ACTOR, DEMO_TYPES, Demo};
use crate::sample_site::{self, PublicSample};
use anyhow::anyhow;
use karb_core::{auth::Actor, ctx::Ctx, settings::SettingsGroup};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Say what would happen and write nothing.
    pub dry_run: bool,
    /// Take the marker away even though made-up rows stay. Without it the
    /// site stays marked while any does.
    pub accept_kept: bool,
    /// Delete on a site with no sample marker. Without it such a site is only
    /// listed: a key or a slug that a newer pack calls demo may be a real
    /// business's own goods, seeded when the pack still held them.
    pub remove_unmarked: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Rows deleted (in a dry run, to be deleted).
    pub removed: usize,
    /// `type id` (or `post slug`, `import key`) of what the demo made and stays.
    pub kept: Vec<String>,
    /// Whether the marker was taken away (in a dry run, would be).
    pub unmarked: bool,
}

/// (entity type, id).
type Row = (String, String);

/// Why a row nobody at the pack made stays.
const NOT_OURS: &str = "not made by the demo (a person's row)";

/// The pack named by the marker, when it is one built into this binary.
pub fn marked_pack(state: &AppState) -> Option<Pack> {
    marker_pack_id(state).and_then(|id| crate::pack::by_name(&id))
}

fn marker_pack_id(state: &AppState) -> Option<String> {
    let text = std::fs::read_to_string(state.config.data_dir.join(sample_site::FILE)).ok()?;
    text.split_whitespace().nth(1).map(str::to_owned)
}

fn ctx(state: &AppState, perms: Vec<String>) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = perms;
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("cli:demo-remove".to_owned()),
    }
}

/// The row's version, or `None` when it is gone or its type is not in this build.
async fn version_of(state: &AppState, (type_, id): &Row) -> anyhow::Result<Option<i64>> {
    let Some(def) = state.modules.entity(type_) else {
        return Ok(None);
    };
    // The table name comes from the module registry.
    let sql = format!("SELECT version FROM {} WHERE id = ?", def.table);
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?)
}

/// Why the row may not be removed; `None` when nobody has touched it.
async fn touched(
    state: &AppState,
    row: &Row,
    version: i64,
) -> anyhow::Result<Option<&'static str>> {
    let events: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, actor FROM event_log WHERE entity_type = ? AND entity_id = ? ORDER BY seq",
    )
    .bind(&row.0)
    .bind(&row.1)
    .fetch_all(&state.pool)
    .await?;
    let system = Actor::system().sub;
    let made_here = events.first().is_some_and(|(event, actor)| {
        *event == format!("{}.created", row.0)
            && actor
                .as_deref()
                .is_some_and(|a| a == system || a == DEMO_ACTOR)
    });
    if !made_here {
        return Ok(Some(NOT_OURS));
    }
    if events.len() > 1 || version != 1 {
        return Ok(Some("changed since the demo made it"));
    }
    let translations: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM translation WHERE target_id = ?")
            .bind(&row.1)
            .fetch_one(&state.pool)
            .await?;
    Ok((translations > 0).then_some("translated since the demo made it"))
}

/// The rows whose reference field holds this row's id.
async fn referrers(state: &AppState, (type_, id): &Row) -> anyhow::Result<Vec<Row>> {
    let mut out = Vec::new();
    let Some(def) = state.modules.entity(type_) else {
        return Ok(out);
    };
    for back in &def.referenced_by {
        // Table and field come from the module registry.
        let sql = format!(
            "SELECT id FROM {} WHERE json_extract(data, '$.{}') = ? ORDER BY id",
            back.table, back.field
        );
        let ids: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_all(&state.pool)
            .await?;
        out.extend(ids.into_iter().map(|i| (back.type_.clone(), i)));
    }
    Ok(out)
}

/// Removes what the demo data made (see the module notes). `pack` is the one
/// applied with `--demo`; without it only the sample people can be told.
pub async fn run(
    state: &AppState,
    pack: Option<&Pack>,
    opts: Options,
    say: &mut dyn FnMut(String),
) -> anyhow::Result<Outcome> {
    let marked = sample_site::is_sample(&state.config.data_dir);
    let demo = match pack {
        Some(p) => Demo::of(p)?.unwrap_or_default(),
        None => Demo::default(),
    };
    let ledger: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT pack_id, key, entity_type, entity_id FROM pack_seed ORDER BY pack_id, key",
    )
    .fetch_all(&state.pool)
    .await?;
    let made: Vec<Row> = sqlx::query_as(
        "SELECT entity_type, entity_id FROM event_log
         WHERE actor = ? AND event = entity_type || '.created' ORDER BY seq",
    )
    .bind(DEMO_ACTOR)
    .fetch_all(&state.pool)
    .await?;
    // The log keeps a removed row's creation: only rows still there count.
    let mut people = Vec::new();
    for row in made {
        if version_of(state, &row).await?.is_some() {
            people.push(row);
        }
    }

    let demo_keys: BTreeSet<&str> = demo
        .seed
        .iter()
        .map(|r| r.key.as_str())
        .chain(demo.imports.iter().map(|i| i.key.as_str()))
        .collect();
    // Did this pack's demo ever reach this site? Without that, a slug or a
    // key that happens to match proves nothing.
    let evidence = pack.is_some_and(|p| {
        (marked && marker_pack_id(state).as_deref() == Some(p.id.as_str()))
            || ledger
                .iter()
                .any(|(id, key, ..)| *id == p.id && demo_keys.contains(key.as_str()))
    });
    if let Some(p) = pack
        && marked
        && !evidence
    {
        anyhow::bail!(
            "this site shows no demo data of pack {}: wrong --pack?",
            p.id
        );
    }
    if !marked && !evidence && people.is_empty() {
        say(match pack {
            Some(_) => "no sample marker and no demo data found: nothing to remove",
            None => {
                "no sample marker and no sample people: nothing to remove \
                     (pass --pack to check content rows and posts)"
            }
        }
        .to_owned());
        return Ok(Outcome::default());
    }
    let Some(pack) = pack else {
        anyhow::bail!(
            "pass --pack with the pack that was applied with --demo \
             (the sample marker's line names its id)"
        );
    };

    let mut candidates: BTreeSet<Row> = people
        .into_iter()
        .filter(|row| DEMO_TYPES.contains(&row.0.as_str()))
        .collect();
    // Staying rows the demo made, with why.
    let mut kept: BTreeMap<Row, String> = BTreeMap::new();
    let own_ids: BTreeSet<&str> = ledger
        .iter()
        .filter(|(id, key, ..)| *id == pack.id && pack.seed.iter().any(|r| r.key == *key))
        .map(|r| r.3.as_str())
        .collect();
    if evidence {
        for (id, key, type_, entity_id) in &ledger {
            if *id != pack.id || type_ == "import" {
                continue;
            }
            let row = (type_.clone(), entity_id.clone());
            if demo_keys.contains(key.as_str()) {
                if !own_ids.contains(entity_id.as_str()) {
                    candidates.insert(row);
                }
            } else if !pack.seed.iter().any(|r| r.key == *key)
                && version_of(state, &row).await?.is_some()
            {
                kept.insert(row, "seeded, but no longer in the pack's files".to_owned());
            }
        }
    }

    // Posts are not in the ledger: a demo post is one the system made whose
    // slug demo.json names.
    let posts: Vec<(String, Option<String>)> = if evidence {
        sqlx::query_as("SELECT id, json_extract(data, '$.slug') FROM site_post ORDER BY id")
            .fetch_all(&state.pool)
            .await?
    } else {
        Vec::new()
    };
    let own_slugs: BTreeSet<&str> = pack
        .posts
        .iter()
        .chain(pack.posts_in.values().flatten())
        .map(|p| p.slug.as_str())
        .collect();
    let mut slugs: BTreeMap<String, String> = BTreeMap::new();
    for (id, slug) in posts {
        let slug = slug.unwrap_or_default();
        if own_slugs.contains(slug.as_str()) {
            continue;
        }
        let row = ("post".to_owned(), id.clone());
        let Some(version) = version_of(state, &row).await? else {
            continue;
        };
        if demo.posts.iter().any(|p| p.slug == slug) {
            slugs.insert(id, slug);
            candidates.insert(row);
        } else if touched(state, &row, version).await? != Some(NOT_OURS) {
            slugs.insert(id, slug);
            kept.insert(row, "made by a pack, slug not in its files".to_owned());
        }
    }

    // Who stays: rows gone already drop out, touched ones are kept.
    let mut removable: BTreeMap<Row, i64> = BTreeMap::new();
    // Rows a person made: listed, but not made-up content.
    let mut persons: BTreeSet<Row> = BTreeSet::new();
    for row in candidates {
        let Some(version) = version_of(state, &row).await? else {
            continue;
        };
        match touched(state, &row, version).await? {
            None => {
                removable.insert(row, version);
            }
            Some(why) => {
                if why == NOT_OURS {
                    persons.insert(row.clone());
                }
                kept.insert(row, why.to_owned());
            }
        }
    }
    // A row a staying row points at stays, and so on up the chain.
    loop {
        let mut held = None;
        'rows: for row in removable.keys() {
            for by in referrers(state, row).await? {
                if !removable.contains_key(&by) {
                    held = Some((row.clone(), by));
                    break 'rows;
                }
            }
        }
        let Some((row, by)) = held else { break };
        removable.remove(&row);
        kept.insert(row, format!("{} {} refers to it", by.0, by.1));
    }
    // What a person added and points at a staying sample row is listed too.
    let mut added: BTreeMap<Row, Row> = BTreeMap::new();
    for row in kept.keys() {
        for by in referrers(state, row).await? {
            if let Some(version) = version_of(state, &by).await?
                && !kept.contains_key(&by)
                && touched(state, &by, version).await? == Some(NOT_OURS)
            {
                added.insert(by, row.clone());
            }
        }
    }

    let name = |row: &Row| match slugs.get(&row.1) {
        Some(slug) => format!("post {slug}"),
        None => format!("{} {}", row.0, row.1),
    };
    let mut out = Outcome::default();
    let list_only = !marked && !opts.remove_unmarked;
    // Referrers first.
    let mut left = removable;
    while !left.is_empty() {
        let mut next = None;
        for row in left.keys() {
            if !referrers(state, row)
                .await?
                .iter()
                .any(|r| left.contains_key(r))
            {
                next = Some(row.clone());
                break;
            }
        }
        let row = next.ok_or_else(|| anyhow!("demo rows refer to each other in a circle"))?;
        let Some(version) = left.remove(&row) else {
            continue;
        };
        if list_only {
            say(format!("= would remove {}", name(&row)));
            continue;
        }
        if !opts.dry_run {
            let command = format!("{}.delete", row.0);
            let ctx = ctx(state, vec![format!("{}:write", row.0)]);
            let input = json!({"id": row.1, "version": version});
            if let Err(e) = state.commands.run(&ctx, &command, input).await {
                // Changed or referred to meanwhile, or its module is off.
                say(format!("! not removed {}: {e}", name(&row)));
                kept.insert(row, "the delete was refused".to_owned());
                continue;
            }
        }
        say(format!("- remove {}", name(&row)));
        out.removed += 1;
    }

    for (row, why) in &kept {
        say(format!("= keep {}: {why}", name(row)));
        if !persons.contains(row) {
            out.kept.push(name(row));
        }
    }
    for (by, row) in &added {
        say(format!(
            "= keep {}: added by a person, points to {}",
            name(by),
            name(row)
        ));
    }
    for imp in &demo.imports {
        if evidence
            && ledger
                .iter()
                .any(|(id, key, ..)| *id == pack.id && *key == imp.key)
        {
            say(format!(
                "= keep import {}: loaded by {}; no command removes it",
                imp.key, imp.command
            ));
            out.kept.push(format!("import {}", imp.key));
        }
    }
    for module in &demo.modules {
        let own = pack.modules.as_ref().is_some_and(|m| m.contains(module));
        if evidence && !own && state.modules.is_enabled(module) {
            say(format!(
                "= keep module {module} on: a switch, not content; \
                 turn it off in the dashboard if unused"
            ));
        }
    }
    if evidence && serde_json::to_string(&demo)?.contains("media/") {
        say("= keep uploaded demo files: remove them in the dashboard's media".to_owned());
    }
    if ledger.iter().any(|(id, ..)| *id != pack.id) {
        say(
            "note: another pack was applied here too; if with --demo, run again with its --pack"
                .to_owned(),
        );
    }

    if list_only {
        say(
            "no sample marker: listed only, nothing was removed. If these are demo rows \
             and not the business's own, run again with --remove-unmarked"
                .to_owned(),
        );
    }
    finish(state, marked, opts, &mut out, say).await?;
    Ok(out)
}

/// The marker and the public sample switch, last.
async fn finish(
    state: &AppState,
    marked: bool,
    opts: Options,
    out: &mut Outcome,
    say: &mut dyn FnMut(String),
) -> anyhow::Result<()> {
    let group = PublicSample::GROUP;
    let (value, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
    let closed = value["forms_closed"] == true;
    let clear = out.kept.is_empty() || opts.accept_kept;
    if !out.kept.is_empty() {
        say(format!(
            "WARNING: {} made-up item(s) are still on this site:",
            out.kept.len()
        ));
        for what in &out.kept {
            say(format!("WARNING:   {what}"));
        }
    }
    if !marked {
        say("the site has no sample marker".to_owned());
    } else if !clear {
        say(
            "the site STAYS marked as a sample: edit or delete the items above, \
             or run again with --accept-kept"
                .to_owned(),
        );
    }
    if !(marked && clear) {
        if closed {
            say("setting public_sample is still ON: visitors' forms are discarded".to_owned());
        }
        return Ok(());
    }
    // A bought site with closed forms would silently lose its enquiries.
    if closed {
        if !opts.dry_run {
            let ctx = ctx(state, vec!["settings:write".to_owned()]);
            let input =
                json!({"group": group, "value": {"forms_closed": false}, "version": version});
            state
                .commands
                .run(&ctx, "settings.update", input)
                .await
                .map_err(|e| anyhow!("switching {group} off: {e}"))?;
        }
        say("- setting public_sample off: visitors' forms are open again".to_owned());
    }
    if !opts.dry_run {
        std::fs::remove_file(state.config.data_dir.join(sample_site::FILE))?;
    }
    out.unmarked = true;
    say("- remove marker sample-site".to_owned());
    say("restart the server: it reads the marker only at start".to_owned());
    Ok(())
}
