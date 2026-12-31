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
//!
//! The pack's own rows are never deleted. One still as made that says «نمونه»
//! is made-up, so it is listed and holds the marker; the rest of those are
//! only counted by type. Rows of another pack's demo data hold the marker
//! until the command is run with that pack.

use crate::pack::Pack;
use crate::pack_demo::{DEMO_ACTOR, DEMO_TYPES, Demo};
use crate::sample_site::{self, PublicSample};
use crate::{Host, Site};
use anyhow::anyhow;
use karb_core::{auth::Actor, ctx::Ctx, settings::SettingsGroup};
use serde_json::{Value, json};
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

/// Another pack the ledger names, and its demo data, when its files are found.
type Others = BTreeMap<String, Option<(Pack, Demo)>>;

/// The word made-up content says of itself.
const SAMPLE_WORD: &str = "نمونه";
/// Words that start with the same letters and say nothing of the kind:
/// «portfolio», and the sampling a laboratory or a soil engineer sells.
const NOT_SAMPLES: [&str; 3] = ["کار", "برداری", "گیری"];

fn says_sample(v: &Value) -> bool {
    match v {
        Value::String(s) => NOT_SAMPLES
            .iter()
            // Written with a half space, a space or nothing between.
            .flat_map(|tail| ["\u{200c}", " ", ""].map(|gap| format!("{SAMPLE_WORD}{gap}{tail}")))
            .fold(s.clone(), |s, word| s.replace(&word, ""))
            .contains(SAMPLE_WORD),
        Value::Array(a) => a.iter().any(says_sample),
        Value::Object(o) => o.values().any(says_sample),
        _ => false,
    }
}

async fn row_says_sample(state: &Site, (type_, id): &Row) -> anyhow::Result<bool> {
    let Some(def) = state.modules.entity(type_) else {
        return Ok(false);
    };
    // The table name comes from the module registry.
    let sql = format!("SELECT data FROM {} WHERE id = ?", def.table);
    let data: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    Ok(match data {
        Some(d) => says_sample(&serde_json::from_str(&d)?),
        None => false,
    })
}

fn post_slugs(pack: &Pack) -> BTreeSet<&str> {
    pack.posts
        .iter()
        .chain(pack.posts_in.values().flatten())
        .map(|p| p.slug.as_str())
        .collect()
}

/// The pack of that id: built into the binary, or the folder beside `pack`'s.
fn other_pack(pack: &Pack, id: &str) -> anyhow::Result<Option<(Pack, Demo)>> {
    let plain = id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let beside = pack
        .dir
        .as_deref()
        .and_then(|d| d.parent())
        .map(|p| p.join(id))
        .filter(|d| plain && d.join("pack.json").is_file());
    let found = match beside {
        Some(dir) => Some(crate::pack::from_path(&dir)?),
        None => crate::pack::by_name(id)?,
    };
    found
        .filter(|p| p.id == id)
        .map(|p| {
            let demo = Demo::of(&p)?.unwrap_or_default();
            Ok((p, demo))
        })
        .transpose()
}

/// Why a row nobody at the pack made stays.
const NOT_OURS: &str = "not made by the demo (a person's row)";

/// The pack named by the marker, when it is one built into this binary.
pub fn marked_pack(host: &impl Host) -> anyhow::Result<Option<Pack>> {
    match marker_pack_id(&host.site()) {
        Some(id) => crate::pack::by_name(&id),
        None => Ok(None),
    }
}

fn marker_pack_id(state: &Site) -> Option<String> {
    let text = std::fs::read_to_string(state.data_dir.join(sample_site::FILE)).ok()?;
    text.split_whitespace().nth(1).map(str::to_owned)
}

fn ctx(state: &Site, perms: Vec<String>) -> Ctx {
    let mut actor = Actor::job(&[]);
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
async fn version_of(state: &Site, (type_, id): &Row) -> anyhow::Result<Option<i64>> {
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
async fn touched(state: &Site, row: &Row, version: i64) -> anyhow::Result<Option<&'static str>> {
    let events: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, actor FROM event_log WHERE entity_type = ? AND entity_id = ? ORDER BY seq",
    )
    .bind(&row.0)
    .bind(&row.1)
    .fetch_all(&state.pool)
    .await?;
    let system = Actor::job(&[]).sub;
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
async fn referrers(state: &Site, (type_, id): &Row) -> anyhow::Result<Vec<Row>> {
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

/// The module table whose rows hold this row ([`Entity::HELD_BY`]): its
/// delete would be refused, so a dry run says so too.
///
/// [`Entity::HELD_BY`]: karb_core::entity::Entity::HELD_BY
async fn holder(state: &Site, (type_, id): &Row) -> anyhow::Result<Option<&'static str>> {
    let Some(def) = state.modules.entity(type_) else {
        return Ok(None);
    };
    for &(table, column) in def.held_by() {
        // Table and column come from the module registry.
        let sql = format!("SELECT COUNT(*) FROM {table} WHERE {column} = ?");
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(&state.pool)
            .await?;
        if n > 0 {
            return Ok(Some(table));
        }
    }
    Ok(None)
}

/// Removes what the demo data made (see the module notes). `pack` is the one
/// applied with `--demo`; without it only the sample people can be told.
pub async fn run(
    host: &impl Host,
    pack: Option<&Pack>,
    opts: Options,
    say: &mut dyn FnMut(String),
) -> anyhow::Result<Outcome> {
    let state = &host.site();
    let marked = sample_site::is_sample(&state.data_dir);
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
        let unknown = state.modules.entity(&row.0).is_none();
        if unknown || version_of(state, &row).await?.is_some() {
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

    let mut others = Others::new();
    for (id, ..) in &ledger {
        if *id != pack.id && !others.contains_key(id) {
            others.insert(id.clone(), other_pack(pack, id)?);
        }
    }

    let mut candidates: BTreeSet<Row> = BTreeSet::new();
    // Staying rows the demo made, with why.
    let mut kept: BTreeMap<Row, String> = BTreeMap::new();
    // The packs' own rows: never deleted.
    let mut template: BTreeSet<Row> = BTreeSet::new();
    for row in people {
        if state.modules.entity(&row.0).is_none() {
            kept.insert(row, "this program has no such type".to_owned());
        } else if DEMO_TYPES.contains(&row.0.as_str()) {
            candidates.insert(row);
        }
    }
    let own_ids: BTreeSet<&str> = ledger
        .iter()
        .filter(|(id, key, ..)| *id == pack.id && pack.seed.iter().any(|r| r.key == *key))
        .map(|r| r.3.as_str())
        .collect();
    for (id, key, type_, entity_id) in &ledger {
        if type_ == "import" {
            continue;
        }
        let row = (type_.clone(), entity_id.clone());
        if state.modules.entity(type_).is_none() {
            kept.insert(row, "this program has no such type".to_owned());
            continue;
        }
        let Some(version) = version_of(state, &row).await? else {
            continue;
        };
        let files = if *id == pack.id {
            Some((pack, &demo))
        } else {
            others.get(id).and_then(Option::as_ref).map(|(p, d)| (p, d))
        };
        let why = match files {
            Some((p, d)) if d.seed.iter().any(|r| r.key == *key) => {
                if *id == pack.id {
                    if !own_ids.contains(entity_id.as_str()) {
                        candidates.insert(row);
                    }
                    continue;
                }
                format!("demo data of pack {}: run again with --pack for it", p.id)
            }
            Some((p, _)) if p.seed.iter().any(|r| r.key == *key) => {
                template.insert(row);
                continue;
            }
            Some(_) => "seeded, but no longer in the pack's files".to_owned(),
            None => format!("seeded by pack {id}, whose files are not found"),
        };
        if touched(state, &row, version).await? != Some(NOT_OURS) {
            kept.insert(row, why);
        }
    }

    // Posts are not in the ledger: a pack's post is one the system made, told
    // by its slug.
    let posts: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, json_extract(data, '$.slug') FROM site_post ORDER BY id")
            .fetch_all(&state.pool)
            .await?;
    let mut slugs: BTreeMap<String, String> = BTreeMap::new();
    for (id, slug) in posts {
        let slug = slug.unwrap_or_default();
        let row = ("post".to_owned(), id.clone());
        let Some(version) = version_of(state, &row).await? else {
            continue;
        };
        slugs.insert(id, slug.clone());
        let by_system = touched(state, &row, version).await? != Some(NOT_OURS);
        let other = others.values().flatten();
        if post_slugs(pack).contains(slug.as_str()) {
            template.insert(row);
        } else if demo.posts.iter().any(|p| p.slug == slug) {
            if evidence {
                candidates.insert(row);
            }
        } else if let Some((p, _)) = other
            .clone()
            .find(|(_, d)| d.posts.iter().any(|x| x.slug == slug))
        {
            if by_system {
                let why = format!("demo data of pack {}: run again with --pack for it", p.id);
                kept.insert(row, why);
            }
        } else if other
            .clone()
            .any(|(p, _)| post_slugs(p).contains(slug.as_str()))
        {
            template.insert(row);
        } else if by_system {
            kept.insert(row, "made by a pack, slug not in its files".to_owned());
        }
    }

    // A pack's own row, still as made: listed when it says it is a sample,
    // else counted.
    let mut as_made: BTreeMap<String, usize> = BTreeMap::new();
    for row in template {
        if candidates.contains(&row) || kept.contains_key(&row) {
            continue;
        }
        let Some(version) = version_of(state, &row).await? else {
            continue;
        };
        if touched(state, &row, version).await?.is_some() {
            continue;
        }
        if row_says_sample(state, &row).await? {
            kept.insert(row, "a made-up placeholder of the template".to_owned());
        } else {
            *as_made.entry(row.0).or_default() += 1;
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
        // What the delete would be refused for, said before it is tried.
        let off = state
            .modules
            .entity(&row.0)
            .filter(|d| !state.modules.is_enabled(&d.module))
            .map(|d| d.module.clone());
        match touched(state, &row, version).await? {
            None if off.is_some() => {
                let module = off.unwrap_or_default();
                kept.insert(
                    row,
                    format!("the delete is refused: module {module} is off"),
                );
            }
            None => match holder(state, &row).await? {
                Some(table) => {
                    kept.insert(row, format!("{table} holds it"));
                }
                None => {
                    removable.insert(row, version);
                }
            },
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
    let here = std::iter::once((pack, &demo)).chain(others.values().flatten().map(|(p, d)| (p, d)));
    for (p, imp) in here.flat_map(|(p, d)| d.imports.iter().map(move |i| (p, i))) {
        if ledger
            .iter()
            .any(|(id, key, ..)| *id == p.id && *key == imp.key)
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
    if list_only {
        say(
            "no sample marker: listed only, nothing was removed. If these are demo rows \
             and not the business's own, run again with --remove-unmarked"
                .to_owned(),
        );
    }
    // Before the mark's line: once the mark goes, this is the only warning.
    if !as_made.is_empty() {
        let counts: Vec<String> = as_made.iter().map(|(t, n)| format!("{t} {n}")).collect();
        say(format!(
            "these rows came with the template, check their names and hours \
             before the site goes to a client: {}",
            counts.join(", ")
        ));
    }
    finish(state, marked, opts, &mut out, say).await?;
    Ok(out)
}

/// The marker and the public sample switch, last.
async fn finish(
    state: &Site,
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
        std::fs::remove_file(state.data_dir.join(sample_site::FILE))?;
    }
    out.unmarked = true;
    say("- remove marker sample-site".to_owned());
    say("restart the server: it reads the marker only at start".to_owned());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portfolio_and_sampling_are_not_samples() {
        assert!(says_sample(&json!({"name": "دکتر سارا نمونه"})));
        assert!(says_sample(&json!({"a": ["نشانی (نمونهٔ)"]})));
        assert!(says_sample(&json!({"name": "نمونه\u{200c}گیری (نمونه)"})));
        for no in [
            "نمونه\u{200c}کارها",
            "نمونه کار ما",
            "نمونه\u{200c}برداری از خاک",
            "نمونه گیری در منزل",
            "نمونهگیری",
            "پزشک اول",
        ] {
            assert!(!says_sample(&json!({"title": no})), "{no}");
        }
    }
}
