//! Two additions to a pack: imports and demo data.
//!
//! **Imports.** Some modules keep their data in side tables with no record
//! type, so `seed` cannot fill them (the licence catalogue is one). A pack
//! lists such a load under `imports`: `{key, command, input}`, where
//! `command` is a `<module>.import` command. It runs through the command
//! registry, like `karb data import`, so the command's own checks and audit
//! apply. Each `(pack id, key)` is recorded in the `pack_seed` ledger: an
//! import runs once, and applying the pack again never overwrites what the
//! owner loaded since.
//!
//! **Demo data.** Sample people (enquiries, purchase requests, CRM rows) look
//! like personal data, so they must never reach a real customer's site. They
//! live in a separate file, `demo.json`, beside `pack.json`, and are read
//! only when `karb pack apply --demo` is given. `pack.json` still may not
//! seed a personal type. Every demo row is made up on its face: each `name`
//! holds the word «نمونه» and each `phone` is a number no operator can have
//! given out ([`demo_phone_ok`]). A file that breaks either rule is refused
//! before the site is opened. Demo rows use the same ledger as seed rows, so
//! a second apply adds nothing and a row the owner deleted stays deleted.

use crate::app::AppState;
use crate::pack::{self, Pack, PackChange, PackVars, SeedRow};
use anyhow::{Context, anyhow, bail};
use karb_core::{auth::Actor, ctx::Ctx};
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
/// It passes the kernel's check for an Iranian mobile (`09` and nine more
/// digits) but is not a number anyone holds. The operators' codes are
/// `090x`, `091x`, `092x`, `093x`, `0941` and `099x`; to our knowledge no
/// code in `095x` to `098x`, where `0970` lies, has been given out, and the
/// subscriber part is zeros and a counter. Applying a pack sends nothing to
/// a row's number either way.
pub const DEMO_PHONE_PREFIX: &str = "09700000";

/// Whether `s` is a made-up demo phone: [`DEMO_PHONE_PREFIX`] and three
/// Latin digits, written exactly so.
pub fn demo_phone_ok(s: &str) -> bool {
    s.len() == DEMO_PHONE_PREFIX.len() + 3
        && s.starts_with(DEMO_PHONE_PREFIX)
        && s.bytes().all(|b| b.is_ascii_digit())
}

/// A pack's demo rows (`demo.json`): seed rows that may be of a personal
/// type, applied only on request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    pub seed: Vec<SeedRow>,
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
        let demo: Demo =
            serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
        demo.check_made_up()
            .with_context(|| format!("checking {}", file.display()))?;
        Ok(Some(demo))
    }

    /// The demo rows of a loaded pack; `None` for a built-in pack or a
    /// directory without the file.
    pub fn of(pack: &Pack) -> anyhow::Result<Option<Demo>> {
        match &pack.dir {
            Some(dir) => Demo::from_dir(dir),
            None => Ok(None),
        }
    }

    /// Every `name` holds «نمونه» and every `phone` is a made-up number. The
    /// refusal names the row and the field, never the value.
    pub fn check_made_up(&self) -> anyhow::Result<()> {
        fn walk(v: &Value, row: &str) -> anyhow::Result<()> {
            match v {
                Value::Object(o) => {
                    for (k, x) in o {
                        match (k.as_str(), x) {
                            ("name", Value::String(s)) if !s.contains(DEMO_NAME_WORD) => {
                                bail!("demo `{row}`: a name must hold the word «{DEMO_NAME_WORD}»")
                            }
                            ("phone", Value::String(s)) if !demo_phone_ok(s) => bail!(
                                "demo `{row}`: a phone must be {DEMO_PHONE_PREFIX} and three digits"
                            ),
                            _ => walk(x, row)?,
                        }
                    }
                    Ok(())
                }
                Value::Array(a) => a.iter().try_for_each(|x| walk(x, row)),
                _ => Ok(()),
            }
        }
        self.seed.iter().try_for_each(|r| walk(&r.data, &r.key))
    }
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

/// Every import names a known `<module>.import` command of a module the pack
/// has on, with an object as input and a key no seed row or other import
/// uses. Checked before any write.
pub(crate) fn check_imports(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    let mut seen: BTreeSet<&str> = pack.seed.iter().map(|r| r.key.as_str()).collect();
    for imp in &pack.imports {
        let module = import_module(&imp.command)?;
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
        if !dry_run {
            let module = import_module(&imp.command)?;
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

/// Every demo row names a known entity type of a module the pack has on,
/// keys are new (among demo rows, seed rows and imports), and each `@key`
/// names an earlier demo row or one of the pack's seed rows. Checked before
/// any write. Personal types are allowed here, and only here.
fn check_demo(state: &AppState, pack: &Pack, demo: &Demo) -> anyhow::Result<()> {
    demo.check_made_up()?;
    let mut known: BTreeMap<String, String> = pack
        .seed
        .iter()
        .map(|r| (r.key.clone(), String::new()))
        .collect();
    let imports: BTreeSet<&str> = pack.imports.iter().map(|i| i.key.as_str()).collect();
    for row in &demo.seed {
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
        anyhow::ensure!(
            !known.contains_key(&row.key) && !imports.contains(row.key.as_str()),
            "demo key `{}` is used twice (demo rows share keys with the pack's seed rows)",
            row.key
        );
        pack::resolve_keys(&mut row.data.clone(), &known, &row.key)?;
        known.insert(row.key.clone(), String::new());
    }
    Ok(())
}

/// Adds the demo rows the ledger does not know yet, through `<type>.create`.
/// One `demo <type> <key>` change each. A row is never matched to an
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
        .map(|r| format!("{}:write", r.type_))
        .collect();
    let ctx = actor_ctx(state, perms);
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
            None if dry_run => {
                ids.insert(row.key.clone(), format!("@new:{}", row.key));
            }
            _ => {
                gone.insert(row.key.clone());
            }
        }
    }
    for row in &demo.seed {
        let def = entity(row)?;
        let (kind, slug) = ("demo".to_owned(), format!("{} {}", row.type_, row.key));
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

/// [`pack::apply`], then the demo rows when `demo` is given. The demo rows
/// are checked before anything is written, so a bad `demo.json` changes
/// nothing. The demo rows are not filled from `vars`.
pub async fn apply(
    state: &AppState,
    pack: &Pack,
    vars: &PackVars,
    demo: Option<&Demo>,
    dry_run: bool,
) -> anyhow::Result<Vec<PackChange>> {
    if let Some(demo) = demo {
        check_demo(state, pack, demo)?;
    }
    let mut out = pack::apply(state, pack, vars, dry_run).await?;
    if let Some(demo) = demo {
        apply_demo(state, pack, demo, dry_run, &mut out).await?;
    }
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
            seed: vec![SeedRow {
                type_: "lead".into(),
                key: "a".into(),
                data,
            }],
        };
        let ok = json!({"name": "مریم نمونه", "phone": "09700000101", "page": "contact"});
        demo(ok).check_made_up().unwrap();
        for (bad, want) in [
            (json!({"name": "مریم", "phone": "09700000101"}), "name"),
            (
                json!({"name": "مریم نمونه", "phone": "09121234567"}),
                "phone",
            ),
            (json!({"who": {"name": "x"}}), "name"),
        ] {
            let err = demo(bad).check_made_up().unwrap_err().to_string();
            assert!(err.contains(want) && err.contains("`a`"), "{err}");
            assert!(!err.contains("0912"), "the value is not echoed: {err}");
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
