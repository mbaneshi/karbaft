//! Two additions to a pack: imports and demo data.
//!
//! **Imports.** Some modules keep their data in side tables with no record
//! type, so `seed` cannot fill them (the licence catalogue is one). A pack
//! lists such a load under `imports`: `{key, command, input}`, where
//! `command` is a `<module>.import` command. It runs through the command
//! registry, like `karb data import`, so the command's own checks and audit
//! apply. Each `(pack id, key)` is recorded in the `pack_seed` ledger: an
//! import runs once, and applying the pack again never overwrites what the
//! owner loaded since. A module that holds personal data may not be imported
//! into.
//!
//! **Demo data.** Made-up content reaches a site only through `demo.json`,
//! beside `pack.json`, read only when `karb pack apply --demo` is given. It
//! may hold module ids to add to the pack's list, posts, seed rows and
//! imports. [`effective`] joins these to the pack before it is applied, so
//! they are filled, checked and recorded like the pack's own.
//!
//! **Sample people** (enquiries, purchase requests, CRM rows) look like
//! personal data, and `pack.json` still may not seed a personal type. Such a
//! row is of one of [`DEMO_TYPES`] and is made up on its face: each `name`
//! holds the word «نمونه», each `phone` or `mobile` is from the block set
//! aside for sample rows ([`demo_phone_ok`]), and no row carries a way to
//! reach anyone ([`DEMO_REFUSED_KEYS`]). These rows are created as the actor
//! [`DEMO_ACTOR`], for which the enquiry and purchase-request hooks raise no
//! owner notice. Any other seed row is of one of [`DEMO_CONTENT_TYPES`]; a
//! type outside both lists is refused. A file that breaks a rule is refused
//! before the site is opened. Demo rows use the same ledger as seed rows, so
//! a second apply adds nothing and a row the owner deleted stays deleted.

use crate::app::AppState;
use crate::pack::{self, Pack, PackChange, PackVars, SeedRow};
use anyhow::{Context, anyhow, bail};
use karb_core::{auth::Actor, ctx::Ctx, site::Post};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One load through a module's import command (see the module notes).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackImport {
    /// Names the import inside the pack; shares the ledger with seed keys.
    pub key: String,
    /// A `<module>.import` command, e.g. `licenses.import`.
    pub command: String,
    /// The command's input, as one JSON object.
    pub input: Value,
}

/// The file of demo rows, beside `pack.json`.
pub const DEMO_FILE: &str = "demo.json";
/// The word every demo `name` holds, so a sample person reads as a sample.
pub const DEMO_NAME_WORD: &str = "نمونه";
/// What every demo phone starts with; three more digits follow.
///
/// Demo phones are `09700000` plus three digits: a fixed block set aside for
/// sample rows. It has the form of an Iranian mobile (`09` and nine more
/// digits), so the kernel's phone check takes it. The prefix is this one
/// constant.
pub const DEMO_PHONE_PREFIX: &str = "09700000";
/// What the id of every licence a demo file loads starts with: how a sample
/// is told from a catalogue (`crate::readiness` does not count these).
pub const DEMO_LICENCE_PREFIX: &str = "nemooneh-";
/// The types of sample people a demo file may hold: enquiries, purchase
/// requests and the CRM's records.
pub const DEMO_TYPES: [&str; 8] = [
    "lead",
    "shop_request",
    "crm_business",
    "crm_contact",
    "crm_opportunity",
    "crm_activity",
    "crm_growth_asset",
    "crm_outreach_draft",
];
/// The types of made-up content a demo file may hold, seeded like the pack's
/// own rows. A type in neither list is refused, so a demo file cannot add,
/// say, a booking.
pub const DEMO_CONTENT_TYPES: [&str; 16] = [
    "faq_item",
    "kb_source",
    "shop_category",
    "shop_product",
    "shop_delivery_method",
    "shop_settings",
    "location",
    "provider",
    "service",
    "provider_service",
    "availability_rule",
    "booking_settings",
    "seo_site",
    "seo_meta",
    "redirects_rule",
    "alias",
];
/// The keys that must hold a demo phone, at any depth.
pub const DEMO_PHONE_KEYS: [&str; 2] = ["phone", "mobile"];
/// Keys no demo row may have, at any depth: a demo row carries no way to
/// reach anyone.
pub const DEMO_REFUSED_KEYS: [&str; 3] = ["email", "bale_id", "website"];

/// Who the demo rows are created by (`actor.sub`; still the system kind).
/// The enquiry and purchase-request hooks raise no owner notice for this
/// actor, so a demo site alerts nobody.
///
/// A module may not depend on this crate, so each of the two keeps its own
/// copy of the text: `DEMO_ACTOR` in `crates/modules/leads/src/lib.rs` and
/// in `crates/modules/shop/src/request.rs`. Change all three together;
/// `tests/pack_demo.rs` applies every pack's demo rows on a site with the
/// owner's channels set and fails when one drifts.
pub const DEMO_ACTOR: &str = "system:pack-demo";

/// The built-in packs' demo rows, by pack id: a built-in pack has no folder
/// to read `demo.json` from, so the file is part of the binary.
const BUILT_IN: &[(&str, &str)] = &[(
    "professional",
    include_str!("../../../packs/professional/demo.json"),
)];

/// Whether `s` is a made-up demo phone: [`DEMO_PHONE_PREFIX`] and three
/// Latin digits, written exactly so.
pub fn demo_phone_ok(s: &str) -> bool {
    s.len() == DEMO_PHONE_PREFIX.len() + 3
        && s.starts_with(DEMO_PHONE_PREFIX)
        && s.bytes().all(|b| b.is_ascii_digit())
}

/// A pack's demo data (`demo.json`), applied only on request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    /// The currency of the prices in these rows (ADR 0609, decision 6): it
    /// must be the pack's, or the pack's gets it when the pack names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<karb_core::money::Currency>,
    /// Module ids added to the pack's list.
    #[serde(default)]
    pub modules: Vec<String>,
    #[serde(default)]
    pub posts: Vec<Post>,
    /// Content rows ([`DEMO_CONTENT_TYPES`]) and sample people
    /// ([`DEMO_TYPES`]).
    #[serde(default)]
    pub seed: Vec<SeedRow>,
    #[serde(default)]
    pub imports: Vec<PackImport>,
}

impl Demo {
    /// The demo rows of the pack in `dir`; `None` when it ships none. A file
    /// with an unknown key, or a row that is not made up on its face, is
    /// refused.
    pub fn from_dir(dir: &Path) -> anyhow::Result<Option<Demo>> {
        let file = dir.join(DEMO_FILE);
        if !file.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let text = crate::brand::current().fill(&text, "fa");
        let demo: Demo =
            serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
        demo.check_made_up()
            .with_context(|| format!("checking {}", file.display()))?;
        Ok(Some(demo))
    }

    /// The demo rows of a loaded pack: the folder's `demo.json`, or for a
    /// built-in pack the file built into the binary. `None` when the pack
    /// ships none.
    pub fn of(pack: &Pack) -> anyhow::Result<Option<Demo>> {
        match &pack.dir {
            Some(dir) => Demo::from_dir(dir),
            None => BUILT_IN
                .iter()
                .find(|(id, _)| *id == pack.id)
                .map(|(id, text)| {
                    let text = crate::brand::current().fill(text, "fa");
                    let demo: Demo = serde_json::from_str(&text)
                        .with_context(|| format!("parsing the built-in demo rows of {id}"))?;
                    demo.check_made_up()?;
                    Ok(demo)
                })
                .transpose(),
        }
    }

    /// Every row is of a type in [`DEMO_TYPES`] or [`DEMO_CONTENT_TYPES`].
    /// In a row of the former, every `name` holds «نمونه», every `phone` and
    /// `mobile` is a string from the demo block, and no `email`, `bale_id` or
    /// `website` is there. Keys are checked at any depth. The refusal names
    /// the row and the field, never the value.
    pub fn check_made_up(&self) -> anyhow::Result<()> {
        fn walk(v: &Value, row: &str) -> anyhow::Result<()> {
            match v {
                Value::Object(o) => {
                    for (k, x) in o {
                        let k = k.as_str();
                        if DEMO_REFUSED_KEYS.contains(&k) {
                            bail!("demo `{row}`: `{k}` is not allowed in a demo row");
                        }
                        if DEMO_PHONE_KEYS.contains(&k) {
                            if !x.as_str().is_some_and(demo_phone_ok) {
                                bail!(
                                    "demo `{row}`: `{k}` must be the text {DEMO_PHONE_PREFIX} \
                                     and three digits"
                                );
                            }
                            continue;
                        }
                        match x {
                            Value::String(s) if k == "name" && !s.contains(DEMO_NAME_WORD) => {
                                bail!("demo `{row}`: a name must hold the word «{DEMO_NAME_WORD}»")
                            }
                            _ => walk(x, row)?,
                        }
                    }
                    Ok(())
                }
                Value::Array(a) => a.iter().try_for_each(|x| walk(x, row)),
                _ => Ok(()),
            }
        }
        for r in &self.seed {
            if DEMO_CONTENT_TYPES.contains(&r.type_.as_str()) {
                continue;
            }
            anyhow::ensure!(
                is_person(r),
                "demo `{}`: type `{}` is not a demo type ({}, {})",
                r.key,
                r.type_,
                DEMO_TYPES.join(", "),
                DEMO_CONTENT_TYPES.join(", ")
            );
            walk(&r.data, &r.key)?;
        }
        for imp in self
            .imports
            .iter()
            .filter(|i| i.command == "licenses.import")
        {
            let rows = imp.input["licenses"].as_array();
            anyhow::ensure!(
                rows.into_iter().flatten().all(|l| l["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with(DEMO_LICENCE_PREFIX))),
                "demo import `{}`: every licence id must start with {DEMO_LICENCE_PREFIX}",
                imp.key
            );
        }
        Ok(())
    }
}

/// Whether a demo row is a sample person, created by [`apply_demo`].
fn is_person(row: &SeedRow) -> bool {
    DEMO_TYPES.contains(&row.type_.as_str())
}

/// The pack with its demo data joined to it: the demo's module ids added to
/// the list, its posts, content rows and imports after the pack's own. The
/// sample people stay in `demo`. A key or post slug used twice is refused.
pub fn effective(pack: &Pack, demo: &Demo) -> anyhow::Result<Pack> {
    demo.check_made_up()?;
    let mut keys: BTreeSet<&str> = pack
        .seed
        .iter()
        .map(|r| r.key.as_str())
        .chain(pack.imports.iter().map(|i| i.key.as_str()))
        .collect();
    let demo_keys = demo
        .seed
        .iter()
        .map(|r| r.key.as_str())
        .chain(demo.imports.iter().map(|i| i.key.as_str()));
    for key in demo_keys {
        anyhow::ensure!(
            keys.insert(key),
            "demo key `{key}` is used twice (demo rows share keys with the pack's seed rows)"
        );
    }
    let mut slugs: BTreeSet<&str> = pack.posts.iter().map(|p| p.slug.as_str()).collect();
    for post in &demo.posts {
        anyhow::ensure!(
            slugs.insert(post.slug.as_str()),
            "demo post `{}` is used twice (demo posts share slugs with the pack's posts)",
            post.slug
        );
    }
    let mut out = pack.clone();
    if let Some(c) = demo.currency {
        if let Some(own) = pack.currency {
            anyhow::ensure!(
                own == c,
                "the demo has its prices in {c}, the pack `{}` in {own}",
                pack.id
            );
        }
        out.currency = Some(c);
    }
    // With its demo data a demonstration pack may be applied.
    out.demo_only = false;
    if !demo.modules.is_empty() {
        // Without a list the pack leaves every switch as it is, and a list
        // made here would turn the others off on a fresh site.
        let list = out
            .modules
            .as_mut()
            .ok_or_else(|| anyhow!("demo modules need a pack with a module list"))?;
        for m in &demo.modules {
            if !list.contains(m) {
                list.push(m.clone());
            }
        }
    }
    out.posts.extend(demo.posts.iter().cloned());
    out.seed
        .extend(demo.seed.iter().filter(|r| !is_person(r)).cloned());
    out.imports.extend(demo.imports.iter().cloned());
    Ok(out)
}

/// Whether `module` is on once the pack is applied: as the pack's list says
/// when it has one, as the site has it otherwise.
fn on_after(state: &AppState, pack: &Pack, module: &str) -> bool {
    match &pack.modules {
        Some(list) => list.iter().any(|m| m == module),
        None => state.modules.is_enabled(module),
    }
}

/// The system actor holding exactly `perms`.
fn actor_ctx(state: &AppState, perms: Vec<String>) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = perms;
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// The module an import command belongs to: `<module>.import`, nothing else.
fn import_module(command: &str) -> anyhow::Result<&str> {
    command
        .strip_suffix(".import")
        .filter(|m| !m.is_empty() && !m.contains('.'))
        .ok_or_else(|| anyhow!("{command:?} is not an import command (<module>.import)"))
}

/// Whether `module` declares a type that holds personal data: one with a
/// retention rule or intake fields, the rule seed rows are held to.
fn holds_personal_data(state: &AppState, module: &str) -> bool {
    let list = state.modules.list();
    let types = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["id"] == module)
        .flat_map(|m| m["entities"].as_array().into_iter().flatten())
        .filter_map(|e| e["type"].as_str());
    types
        .filter_map(|t| state.modules.entity(t))
        .any(|d| d.retention_days.is_some() || !d.intake_fields.is_empty())
}

/// Every import names a known `<module>.import` command of a module the pack
/// has on, with an object as input and a key no seed row or other import
/// uses. A module that holds personal data is refused first, whatever its
/// commands: an import is no way around the seed rule. Checked before any
/// write.
pub(crate) fn check_imports(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    let mut seen: BTreeSet<&str> = pack.seed.iter().map(|r| r.key.as_str()).collect();
    for imp in &pack.imports {
        let module = import_module(&imp.command)?;
        anyhow::ensure!(
            !holds_personal_data(state, module),
            "pack may not import personal data: {module}"
        );
        anyhow::ensure!(
            state.commands.autonomy(&imp.command).is_some(),
            "import `{}`: this build has no command {}",
            imp.key,
            imp.command
        );
        anyhow::ensure!(on_after(state, pack, module), "pack needs module {module}");
        anyhow::ensure!(
            imp.input.is_object(),
            "import `{}`: input must be an object",
            imp.key
        );
        anyhow::ensure!(
            !imp.key.is_empty() && seen.insert(imp.key.as_str()),
            "import key `{}` is empty or used twice",
            imp.key
        );
    }
    Ok(())
}

/// Runs each import the ledger does not know yet, holding only
/// `<module>:manage`, and records it. One `import <key>` change each.
pub(crate) async fn apply_imports(
    state: &AppState,
    pack: &Pack,
    dry_run: bool,
    out: &mut Vec<PackChange>,
) -> anyhow::Result<()> {
    for imp in &pack.imports {
        let (kind, slug) = ("import".to_owned(), imp.key.clone());
        if pack::ledger_get(state, &pack.id, &imp.key).await?.is_some() {
            out.push(PackChange::Kept { kind, slug });
            continue;
        }
        let module = import_module(&imp.command)?;
        // Like a seed row: added by a later apply, once the module is unlocked.
        if pack::locked(state, module) {
            let slug = format!("{slug} (not added: {module} is not unlocked)");
            out.push(PackChange::Kept { kind, slug });
            continue;
        }
        if !dry_run {
            let ctx = actor_ctx(state, vec![format!("{module}:manage")]);
            state
                .commands
                .run(&ctx, &imp.command, imp.input.clone())
                .await
                .map_err(|e| anyhow!("{} (import `{}`): {e}", imp.command, imp.key))?;
            pack::ledger_put(state, &pack.id, &imp.key, "import", &imp.command).await?;
        }
        out.push(PackChange::Added { kind, slug });
    }
    Ok(())
}

/// Every sample person names a known entity type of a module the pack has on,
/// and each `@key` names an earlier sample row or one of the seed rows of
/// `pack`, which is the [`effective`] one. Checked before any write. Personal
/// types are allowed here, and only here.
fn check_demo(state: &AppState, pack: &Pack, demo: &Demo) -> anyhow::Result<()> {
    let mut known: BTreeMap<String, String> = pack
        .seed
        .iter()
        .map(|r| (r.key.clone(), String::new()))
        .collect();
    for row in demo.seed.iter().filter(|r| is_person(r)) {
        let def = state.modules.entity(&row.type_).ok_or_else(|| {
            anyhow!(
                "pack needs module: no module of this build has entity type `{}` (demo `{}`)",
                row.type_,
                row.key
            )
        })?;
        anyhow::ensure!(
            on_after(state, pack, &def.module),
            "pack needs module {} (demo `{}`)",
            def.module,
            row.key
        );
        anyhow::ensure!(
            row.data.is_object(),
            "demo `{}`: data must be an object",
            row.key
        );
        pack::resolve_keys(&mut row.data.clone(), &known, &row.key)?;
        known.insert(row.key.clone(), String::new());
    }
    Ok(())
}

/// Adds the sample people the ledger does not know yet, through `<type>.create`.
/// One `demo <type> <key>` change each. The actor is [`DEMO_ACTOR`]. A row is never matched to an
/// existing one by its data: a real visitor's row is never taken for a demo.
async fn apply_demo(
    state: &AppState,
    pack: &Pack,
    demo: &Demo,
    dry_run: bool,
    out: &mut Vec<PackChange>,
) -> anyhow::Result<()> {
    let perms = demo
        .seed
        .iter()
        .filter(|r| is_person(r))
        .map(|r| format!("{}:write", r.type_))
        .collect();
    let mut ctx = actor_ctx(state, perms);
    ctx.actor.sub = DEMO_ACTOR.to_owned();
    let entity = |row: &SeedRow| {
        state
            .modules
            .entity(&row.type_)
            .ok_or_else(|| anyhow!("`{}`: unknown entity type", row.key))
    };
    // What a demo row may point at with `@key`: the pack's own seed rows, by
    // the ledger. Keys whose row is gone are not re-made, nor what refers to
    // them. In a dry run before the pack is applied the rows are yet to come.
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut gone: BTreeSet<String> = BTreeSet::new();
    for row in &pack.seed {
        match pack::ledger_get(state, &pack.id, &row.key).await? {
            Some(id) if pack::row_exists(state, &entity(row)?.table, &id).await? => {
                ids.insert(row.key.clone(), id);
            }
            None if dry_run && !pack::locked(state, &entity(row)?.module) => {
                ids.insert(row.key.clone(), format!("@new:{}", row.key));
            }
            _ => {
                gone.insert(row.key.clone());
            }
        }
    }
    for row in demo.seed.iter().filter(|r| is_person(r)) {
        let def = entity(row)?;
        let (kind, slug) = ("demo".to_owned(), format!("{} {}", row.type_, row.key));
        if pack::locked(state, &def.module)
            && pack::ledger_get(state, &pack.id, &row.key).await?.is_none()
        {
            gone.insert(row.key.clone());
            let slug = format!("{slug} (not added: {} is not unlocked)", def.module);
            out.push(PackChange::Kept { kind, slug });
            continue;
        }
        let refers_to_gone = pack::seed_keys_in(&row.data)
            .iter()
            .any(|k| gone.contains(*k));
        if refers_to_gone {
            gone.insert(row.key.clone());
            out.push(PackChange::Kept { kind, slug });
            continue;
        }
        if let Some(id) = pack::ledger_get(state, &pack.id, &row.key).await? {
            if pack::row_exists(state, &def.table, &id).await? {
                ids.insert(row.key.clone(), id);
            } else {
                gone.insert(row.key.clone());
            }
            out.push(PackChange::Kept { kind, slug });
            continue;
        }
        let id = if dry_run {
            format!("@new:{}", row.key)
        } else {
            let mut data = row.data.clone();
            pack::resolve_keys(&mut data, &ids, &row.key)?;
            let name = format!("{}.create", row.type_);
            let made = state
                .commands
                .run(&ctx, &name, json!({ "data": data }))
                .await
                .map_err(|e| anyhow!("{name} (demo `{}`): {e}", row.key))?;
            let id = made["id"]
                .as_str()
                .ok_or_else(|| anyhow!("{name} returned no id"))?
                .to_owned();
            pack::ledger_put(state, &pack.id, &row.key, &row.type_, &id).await?;
            id
        };
        ids.insert(row.key.clone(), id);
        out.push(PackChange::Added { kind, slug });
    }
    Ok(())
}

/// [`pack::apply`]; with `demo`, of the [`effective`] pack and then the sample
/// people. The demo data is checked before anything is written, so a bad
/// `demo.json` changes nothing. The sample people are not filled from `vars`.
/// With `demo` the site is marked a sample ([`crate::sample_site`]).
pub async fn apply(
    state: &AppState,
    pack: &Pack,
    vars: &PackVars,
    demo: Option<&Demo>,
    dry_run: bool,
) -> anyhow::Result<Vec<PackChange>> {
    let Some(demo) = demo else {
        return pack::apply(state, pack, vars, dry_run).await;
    };
    let pack = &effective(pack, demo)?;
    check_demo(state, pack, demo)?;
    if !dry_run {
        // Every check first, so a refused apply leaves no mark; then the mark,
        // before the first row, so a half-done apply still says it is a sample.
        pack::apply(state, pack, vars, true).await?;
        crate::sample_site::mark(&state.config.data_dir, &pack.id, state.clock.now())?;
    }
    let mut out = pack::apply(state, pack, vars, dry_run).await?;
    apply_demo(state, pack, demo, dry_run, &mut out).await?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_demo_phone_is_the_prefix_and_three_digits() {
        assert!(demo_phone_ok("09700000101"));
        for bad in [
            "09121234567",
            "0970000010",
            "097000001011",
            "0970000010a",
            "۰۹۷۰۰۰۰۰۱۰۱",
            "+989700000101",
        ] {
            assert!(!demo_phone_ok(bad), "{bad}");
        }
        // The kernel takes it as a mobile and stores it unchanged.
        assert_eq!(
            karb_core::types::phone::normalize_phone("09700000101", false).as_deref(),
            Some("09700000101")
        );
    }

    #[test]
    fn a_demo_row_must_read_as_made_up() {
        let demo = |data: Value| Demo {
            currency: None,
            modules: vec![],
            posts: vec![],
            imports: vec![],
            seed: vec![SeedRow {
                type_: "lead".into(),
                key: "a".into(),
                data,
                new_site_only: false,
            }],
        };
        let ok = json!({"name": "مریم نمونه", "phone": "09700000101", "page": "contact",
            "who": {"mobile": "09700000102"}});
        demo(ok).check_made_up().unwrap();
        for (bad, want) in [
            (json!({"name": "مریم", "phone": "09700000101"}), "name"),
            (
                json!({"name": "مریم نمونه", "phone": "09121234567"}),
                "`phone`",
            ),
            (json!({"who": {"name": "x"}}), "name"),
            (json!({"mobile": "09121234567"}), "`mobile`"),
            (json!({"who": [{"mobile": "09121234567"}]}), "`mobile`"),
            // A phone that is not text is refused, whatever it holds.
            (json!({"phone": 9121234567u64}), "`phone`"),
            (json!({"phone": null}), "`phone`"),
            (json!({"mobile": ["09700000101"]}), "`mobile`"),
            (json!({"email": "someone@example.org"}), "`email`"),
            (json!({"who": {"bale_id": "09121234567"}}), "`bale_id`"),
            (json!({"links": [{"website": "example.org"}]}), "`website`"),
        ] {
            let err = demo(bad).check_made_up().unwrap_err().to_string();
            assert!(err.contains(want) && err.contains("`a`"), "{err}");
            for part in ["912", "example", "someone"] {
                assert!(!err.contains(part), "the value is not echoed: {err}");
            }
        }
    }

    #[test]
    fn a_demo_row_is_of_a_demo_type() {
        let demo = |type_: &str| Demo {
            currency: None,
            modules: vec![],
            posts: vec![],
            imports: vec![],
            seed: vec![SeedRow {
                type_: type_.into(),
                key: "a".into(),
                data: json!({}),
                new_site_only: false,
            }],
        };
        for t in DEMO_TYPES {
            demo(t).check_made_up().unwrap();
        }
        for other in ["booking", "page", "site_request", "nope"] {
            let err = demo(other).check_made_up().unwrap_err().to_string();
            assert!(
                err.contains(&format!("type `{other}`")) && err.contains("`a`"),
                "{err}"
            );
        }
    }

    #[test]
    fn a_built_in_pack_carries_its_demo_rows() {
        for (id, _) in BUILT_IN {
            let pack = pack::by_name(id).unwrap();
            assert_eq!(&pack.id, id);
            assert!(pack.dir.is_none());
            let demo = Demo::of(&pack).unwrap().unwrap();
            assert!(!demo.seed.is_empty(), "{id}");
        }
    }

    #[test]
    fn only_an_import_command_is_an_import() {
        assert_eq!(import_module("licenses.import").unwrap(), "licenses");
        for bad in ["licenses.derive", ".import", "a.b.import", "import"] {
            assert!(import_module(bad).is_err(), "{bad}");
        }
    }
}
