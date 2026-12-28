//! Every command name (with its permission and autonomy), record type,
//! permission, settings group, job, subscription, block type (with its
//! variants) and style key this build carries, kept in `tests/names.txt` and
//! compared here. All of them are read from the registries the build fills.
//!
//! It does NOT hold: event names, role names, form targets, and permission
//! strings that code checks by hand.
//!
//! These names reach stored data (event-log rows, roles, pack seeds, pending
//! proposals and changesets, page content) and the API, so one that vanishes
//! or changes meaning breaks a site that is already running. A new name is a
//! new line, added by hand; a line that is gone, or whose permission or
//! autonomy changed, fails here. Nothing is renamed by this file: it records
//! the names as they are.
//!
//! The names are today's short ones, kept as a tripwire, not as approval:
//! module-qualified names (ADR 0022) are not settled, and each old name stays
//! listed as the alias it will become.
//!
//! The list is made with the default features plus `mcp`, `charges`,
//! `content` and `channels` (the CI leg of `api_contract`), and without
//! `cad`. A module behind another feature would add lines, so run it with
//! exactly that set. To see the whole list as the build has it,
//! run with `KARB_PRINT_NAMES=1`.
//!
//! # Stored shapes
//!
//! The rule (`docs/architecture/STORED_SHAPES.md`): a release may only write
//! what the release a site can go back to reads, or it must make that release
//! refuse the database. `tests/shapes.txt` holds the shapes of that release,
//! named in its first line. This build's shapes are compared with them:
//! commands' inputs (kept while a proposal, changeset or job waits), records,
//! settings groups, pages and saved pieces, page blocks' props and variants,
//! config keys and migration files.
//!
//! - A line this build adds fails unless listed `+` in
//!   `tests/shapes_allowed.txt`: read by this release, written by none of it.
//! - A line this build no longer has fails unless listed `-` there: data
//!   stored before must still be read.
//! - `~` is an added shape this release can write and the release does not
//!   read, listed with its reason. It is a known gap, not an approval.
//! - A migration file the release does not carry fails on its own, and no
//!   line in that file lifts it.
//!
//! The only-read block style keys are tried against the commands, the
//! assistant's schema and the shipped packs in `only_read.rs`.
//!
//! What it cannot see, so a green run is not proof:
//! - rows written by hand in SQL, outside any listed type (the `currency`
//!   settings row, event payloads, job and outbox state, module side tables);
//! - free JSON (a `Value`: a block's `bind` and `on`, a node's `props`);
//! - a change of meaning, a new unit, a new form inside a string;
//! - rules written in code: stricter validation, a custom deserializer;
//! - config sections more than one level deep, environment variables, files
//!   on disk and their names;
//! - that a `+` line really is written by nothing (the block style keys are
//!   tried in `only_read.rs`);
//! - modules behind a feature this list is not made with.
//!
//! When the release a site can go back to moves, make the list at its tag with
//! this file and `KARB_WRITE_SHAPES=<tag>`, and empty `shapes_allowed.txt`.
#![cfg(all(
    feature = "mcp",
    feature = "shop",
    feature = "appointments",
    feature = "leads",
    feature = "channels",
    feature = "charges",
    feature = "content"
))]

use karb_core::config::Config;
use karb_core::site::blocks::{all_blocks, module_block_catalogue, style_of};
use karb_core::site::node::{STYLE_KEYS, Style};
use karb_core::site::{builtin_blocks, composition::PieceDef, page::PageDoc};
use karb_server::app::build_app;
use schemars::schema_for;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

const MIGRATIONS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../core/migrations");

/// The lines of one JSON Schema: each key, its type, whether it is required,
/// each value of a closed set, each bound. `$ref`s are followed, a type
/// inside itself once.
fn walk(out: &mut BTreeSet<String>, root: &Value, at: &str, v: &Value, inside: &mut Vec<String>) {
    if let Some(name) = v["$ref"].as_str().and_then(|r| r.strip_prefix("#/$defs/")) {
        // The block style sits under every page and piece: listed once, as
        // `page style`.
        if name == "Style" {
            out.insert(format!("{at} -> Style"));
            return;
        }
        if inside.iter().any(|n| n == name) {
            out.insert(format!("{at} : again {name}"));
            return;
        }
        inside.push(name.to_owned());
        walk(out, root, at, &root["$defs"][name], inside);
        inside.pop();
    }
    match &v["type"] {
        Value::String(t) => {
            out.insert(format!("{at} : {t}"));
        }
        Value::Array(all) => {
            for t in all {
                out.insert(format!("{at} : {}", text(t)));
            }
        }
        _ => {}
    }
    for x in v["enum"].as_array().into_iter().flatten() {
        out.insert(format!("{at} = {x}"));
    }
    if let Some(x) = v.get("const") {
        out.insert(format!("{at} = {x}"));
    }
    for bound in [
        "maxLength",
        "minLength",
        "maximum",
        "minimum",
        "maxItems",
        "minItems",
        "pattern",
    ] {
        if let Some(x) = v.get(bound) {
            out.insert(format!("{at} {bound} {x}"));
        }
    }
    if v["additionalProperties"] == false {
        out.insert(format!("{at} closed"));
    }
    for (k, x) in v["properties"].as_object().into_iter().flatten() {
        out.insert(format!("{at}.{k}"));
        walk(out, root, &format!("{at}.{k}"), x, inside);
    }
    for k in v["required"].as_array().into_iter().flatten() {
        out.insert(format!("{at}.{} required", text(k)));
    }
    if v["items"].is_object() {
        walk(out, root, &format!("{at}[]"), &v["items"], inside);
    }
    if v["additionalProperties"].is_object() {
        walk(
            out,
            root,
            &format!("{at}.*"),
            &v["additionalProperties"],
            inside,
        );
    }
    for of in ["oneOf", "anyOf", "allOf"] {
        for x in v[of].as_array().into_iter().flatten() {
            walk(out, root, at, x, inside);
        }
    }
}

fn schema(out: &mut BTreeSet<String>, at: &str, v: &Value) {
    out.insert(at.to_owned());
    walk(out, v, at, v, &mut vec![]);
}

/// The keys a config section takes, as the reader itself names them when it
/// is given one it does not know.
fn config_keys(toml_text: &str) -> Vec<String> {
    let Err(e) = toml::from_str::<Config>(toml_text) else {
        return vec![];
    };
    let Some((_, expected)) = e.message().split_once("unknown field `zz__`, expected ") else {
        return vec![];
    };
    let names = expected.split('`').skip(1).step_by(2);
    names.map(str::to_owned).collect()
}

/// What a stored page may hold from `karb-look`: its types have no schema, so
/// each written form is made from the type and read back. A renamed field or
/// name changes its line; a new variant stops this from compiling.
fn look_shapes(out: &mut BTreeSet<String>) {
    use karb_core::theme::free::*;
    let lch = Lch {
        l: Fixed(50000),
        c: Fixed(1000),
        h: Fixed(9000),
        a: Fixed(500),
    };
    let paint = Colour::Paint(Paint {
        light: lch,
        dark: lch,
    });
    let role = |role| Colour::Role { role };
    let stop = |color| {
        Some(Stop {
            color,
            at: Fixed(5000),
        })
    };
    let gradient = |kind, angle| {
        Free::Gradient(Gradient {
            kind,
            angle,
            stops: Stops([stop(paint), stop(role(Role::TextMuted)), None, None, None]),
        })
    };
    let angle = Angle { deg: Fixed(9000) };
    let mut all = vec![
        Free::Angle(angle),
        Free::Colour(paint),
        gradient(GradientKind::Linear, Some(angle)),
        gradient(GradientKind::Radial, None),
    ];
    let (mut unit, mut named) = (Some(Unit::Px), Some(Role::SurfacePage));
    while let Some(u) = unit {
        all.push(Free::Len(Len {
            len: Fixed(150),
            unit: u,
        }));
        unit = match u {
            Unit::Px => Some(Unit::Rem),
            Unit::Rem => Some(Unit::Percent),
            Unit::Percent => Some(Unit::Vw),
            Unit::Vw => Some(Unit::Svh),
            Unit::Svh => Some(Unit::Ch),
            Unit::Ch => None,
        };
    }
    while let Some(r) = named {
        all.push(Free::Colour(role(r)));
        named = match r {
            Role::SurfacePage => Some(Role::SurfaceRaised),
            Role::SurfaceRaised => Some(Role::SurfaceSunken),
            Role::SurfaceSunken => Some(Role::SurfaceInverse),
            Role::SurfaceInverse => Some(Role::TextDefault),
            Role::TextDefault => Some(Role::TextMuted),
            Role::TextMuted => Some(Role::TextBrand),
            Role::TextBrand => Some(Role::AccentDefault),
            Role::AccentDefault => None,
        };
    }
    for value in all {
        let written = serde_json::to_string(&value).unwrap();
        let read = serde_json::from_str::<Free>(&written);
        let mark = if read.ok() == Some(value) {
            ""
        } else {
            " UNREADABLE"
        };
        out.insert(format!("look free {written}{mark}"));
    }
}

async fn shapes() -> BTreeSet<String> {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let mut out = BTreeSet::new();
    for c in state.commands.list().as_array().unwrap() {
        schema(
            &mut out,
            &format!("input {}", text(&c["name"])),
            &c["input_schema"],
        );
    }
    for m in state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().into_iter().flatten() {
            schema(
                &mut out,
                &format!("record {}", text(&e["type"])),
                &e["schema"],
            );
        }
    }
    for g in state.registry.schemas()["groups"].as_array().unwrap() {
        schema(
            &mut out,
            &format!("setting {}", text(&g["group"])),
            &g["schema"],
        );
    }
    let typed = |s: schemars::Schema| s.to_value();
    schema(&mut out, "page doc", &typed(schema_for!(PageDoc)));
    schema(&mut out, "page style", &typed(schema_for!(Style)));
    schema(&mut out, "piece", &typed(schema_for!(PieceDef)));
    let base = builtin_blocks().into_iter().map(|b| {
        let ids: Vec<Value> = b.variants.iter().map(|v| json!(v.id)).collect();
        (b.type_.to_owned(), b.schema.clone(), ids)
    });
    let module = module_block_catalogue().into_iter().map(|d| {
        let all = d["variants"].as_array().into_iter().flatten();
        let ids = all.map(|v| v["id"].clone()).collect();
        (text(&d["type"]).to_owned(), d["schema"].clone(), ids)
    });
    for (type_, props, variants) in base.chain(module) {
        schema(&mut out, &format!("block {type_}"), &props);
        for v in variants {
            out.insert(format!("block {type_} variant = {v}"));
        }
    }
    for key in config_keys("zz__ = 1") {
        out.insert(format!("config {key}"));
        for inner in config_keys(&format!("[{key}]\nzz__ = 1"))
            .into_iter()
            .chain(config_keys(&format!("[[{key}]]\nzz__ = 1")))
        {
            out.insert(format!("config {key}.{inner}"));
        }
    }
    for file in std::fs::read_dir(MIGRATIONS).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".sql") {
            out.insert(format!("migration {name}"));
        }
    }
    look_shapes(&mut out);
    out
}

fn lines(file: &str) -> Vec<String> {
    let path = format!("{}/tests/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// A listed pattern is a whole line, or a beginning followed by `*`.
fn listed(pattern: &str, line: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(start) => line.starts_with(start),
        None => line == pattern,
    }
}

#[tokio::test]
async fn the_stored_shapes_are_read_by_the_release_a_site_goes_back_to() {
    let now = shapes().await;
    if let Some(tag) = std::env::var_os("KARB_WRITE_SHAPES") {
        let head = format!(
            "# release: {}\n# The stored shapes of that release, made by tests/names_list.rs.\n",
            tag.to_string_lossy()
        );
        let body: String = now.iter().map(|l| format!("{l}\n")).collect();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shapes.txt");
        std::fs::write(path, head + &body).unwrap();
        return;
    }
    let kept: BTreeSet<String> = lines("shapes.txt").into_iter().collect();
    let allowed = lines("shapes_allowed.txt");
    let new: Vec<&String> = now.difference(&kept).collect();
    let gone: Vec<&String> = kept.difference(&now).collect();
    let mut used = BTreeSet::new();
    let mut open = vec![];
    let signed = |sign: &'static str, all: &[&String]| -> Vec<(&str, String)> {
        all.iter().map(|l| (sign, (*l).clone())).collect()
    };
    for (sign, line) in signed("+", &new)
        .into_iter()
        .chain(signed("-", &gone))
        // Held by its own test below.
        .filter(|(_, l)| !l.starts_with("migration "))
    {
        let by = allowed.iter().find(|a| {
            // `~` also answers an added line: see the file's head.
            let other = a.strip_prefix('~').filter(|_| sign == "+");
            let pattern = a.strip_prefix(sign).or(other).map(str::trim_start);
            pattern.is_some_and(|p| listed(p, &line))
        });
        match by {
            Some(a) => {
                used.insert(a.clone());
            }
            None => open.push(format!("  {sign} {line}")),
        }
    }
    let stale: Vec<&String> = allowed.iter().filter(|a| !used.contains(*a)).collect();
    assert!(
        open.is_empty() && stale.is_empty(),
        "\nstored shapes that differ from the release in tests/shapes.txt \
         (docs/architecture/STORED_SHAPES.md):\n{}\nlisted in shapes_allowed.txt \
         but not a difference:\n{stale:#?}\n",
        open.join("\n"),
    );
}

/// The features `name` turns on, itself included.
fn turned_on(features: &toml::Table, name: &str, out: &mut BTreeSet<String>) {
    if out.insert(name.to_owned()) {
        for inner in features
            .get(name)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            turned_on(features, inner.as_str().unwrap_or_default(), out);
        }
    }
}

/// The `channels` gaps in `shapes_allowed.txt` are allowed for one reason: no
/// customer's build holds the module. A release that would hold it turns this
/// red.
#[test]
fn the_channels_gaps_stand_only_while_no_release_build_holds_channels() {
    let gap = |a: &String| a.starts_with("~ ") && a.contains(" channels");
    if !lines("shapes_allowed.txt").iter().any(gap) {
        return;
    }
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let read = |file: &str| std::fs::read_to_string(format!("{root}/{file}")).unwrap();
    // What a build takes when it names nothing, and what deploy passes when a
    // site's file names nothing.
    let after = |file: &str, mark: &str| -> String {
        let text = read(file);
        let (_, rest) = text
            .split_once(mark)
            .unwrap_or_else(|| panic!("{file}: no `{mark}`"));
        rest.split(['}', '\n']).next().unwrap().to_owned()
    };
    let deployed = [
        after("deploy/Dockerfile", "\nARG FEATURES="),
        after("deploy/deploy.sh", "\nfeatures=${FEATURES-"),
    ];
    let manifest: toml::Table = toml::from_str(&read("crates/server/Cargo.toml")).unwrap();
    let features = manifest["features"].as_table().unwrap();
    let mut built = BTreeSet::new();
    for name in ["default"]
        .into_iter()
        .chain(deployed.iter().flat_map(|d| d.split(',')))
    {
        turned_on(features, name, &mut built);
    }
    assert!(
        !built.contains("channels"),
        "\nthe channels module is now in a release build, and shapes_allowed.txt allows its \
         records and commands only while it is in none: the release a site goes back to does \
         not read them (docs/architecture/STORED_SHAPES.md).\n"
    );
}

#[test]
fn no_migration_that_the_release_does_not_carry() {
    let kept: BTreeSet<String> = lines("shapes.txt").into_iter().collect();
    let new: Vec<String> = std::fs::read_dir(MIGRATIONS)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".sql") && !kept.contains(&format!("migration {n}")))
        .collect();
    assert!(
        new.is_empty(),
        "\nnew migration files: {new:?}\nThe release in tests/shapes.txt then refuses the \
         database: the only way back from this build is the copy made before the upgrade, and \
         everything done since that copy is lost (docs/architecture/STORED_SHAPES.md).\n"
    );
}

#[tokio::test]
async fn the_names_of_this_build_are_the_listed_ones() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let mut now = BTreeSet::new();
    for c in state.commands.list().as_array().unwrap() {
        now.insert(format!(
            "command {} {} {}",
            text(&c["name"]),
            text(&c["permission"]),
            text(&c["autonomy"])
        ));
    }
    for m in state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().into_iter().flatten() {
            now.insert(format!("entity {} {}", text(&m["id"]), text(&e["type"])));
        }
    }
    // Permissions: those the commands ask for, the visitor's intake ones, and
    // `<type>:read` of every record type (what the module list checks).
    for c in state.commands.list().as_array().unwrap() {
        now.insert(format!("permission {}", text(&c["permission"])));
    }
    for p in state.modules.intake_perms() {
        now.insert(format!("permission {p}"));
    }
    for m in state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().into_iter().flatten() {
            now.insert(format!("permission {}:read", text(&e["type"])));
        }
    }
    for g in state.registry.schemas()["groups"].as_array().unwrap() {
        now.insert(format!("settings {}", text(&g["group"])));
    }
    for (module, j) in state.modules.jobs() {
        now.insert(format!("job {module} {} {}", j.name, j.command));
    }
    for (module, s) in state.modules.subscriptions() {
        now.insert(format!(
            "subscription {module} {} {} {}",
            s.name, s.event, s.command
        ));
    }
    // Block types (built in, then the modules'), their variants, and the style
    // keys: every key one can name, and each block type's own.
    let mut blocks: Vec<(String, Vec<String>)> = all_blocks()
        .iter()
        .map(|b| {
            let v = b.variants.iter().map(|v| v.id.to_owned()).collect();
            (b.type_.to_owned(), v)
        })
        .collect();
    for b in module_block_catalogue() {
        let v = b["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| text(&v["id"]).to_owned())
            .collect();
        blocks.push((text(&b["type"]).to_owned(), v));
    }
    // One line per block type, per variant and per own style key, so an added
    // variant or key is one "+" and any "-" is a name that really went.
    for (type_, variants) in blocks {
        now.insert(format!("block {type_}"));
        for v in variants {
            now.insert(format!("variant {type_} {v}"));
        }
        for k in style_of(&type_).unwrap_or_default() {
            now.insert(format!("blockstyle {type_} {k}"));
        }
    }
    for k in STYLE_KEYS {
        now.insert(format!("style {k}"));
    }
    if std::env::var_os("KARB_PRINT_NAMES").is_some() {
        for line in &now {
            println!("{line}");
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/names.txt");
    let kept: BTreeSet<String> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let gone: Vec<_> = kept.difference(&now).collect();
    let new: Vec<_> = now.difference(&kept).collect();
    assert!(
        gone.is_empty() && new.is_empty(),
        "\nlisted but gone or changed (a stored name must keep resolving):\n{}\n\
         new, not listed (add the line to crates/server/tests/names.txt):\n{}\n",
        gone.iter()
            .map(|l| format!("  - {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
        new.iter()
            .map(|l| format!("  + {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
}
