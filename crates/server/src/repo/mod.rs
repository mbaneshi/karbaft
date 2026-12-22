//! A cell's repository (#808, ADR 0808): the site's declarative state as
//! text files, one object per file.
//!
//! The database stays the truth. [`export`] reads it through the stores and
//! gives a [`Tree`]; [`read_dir`] turns such a directory back into a
//! [`Pack`], so a repository is also a pack; [`import`] turns the difference
//! between a tree and the site into one changeset a person approves. Nothing
//! here writes a store directly.
//!
//! Layout (format 1):
//!
//! ```text
//! cell.json               format, pack id and version, enabled modules
//! theme.json              the theme (always present)
//! settings/<group>.json   site, chrome, languages, brain, layout: saved ones only
//! pages/<slug>.json       one page each
//! posts/<slug>.json       one post each
//! pieces/<type>@<n>.json  one piece version each
//! ```

mod import;
mod snapshot;

pub use import::{ImportReport, REPO_ACTOR, import};
pub use snapshot::{Snapshot, snapshot};

use crate::app::AppState;
use crate::pack::Pack;
use anyhow::{Context as _, anyhow, bail};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// The layout's version, in `cell.json`.
pub const FORMAT: u32 = 1;
/// The file that marks a directory as a cell's repository.
pub const CELL_FILE: &str = "cell.json";
/// The pack id of an exported cell: fixed, so two cells with the same state
/// export the same bytes.
pub const CELL_PACK_ID: &str = "cell";

/// Settings groups written to the repository. Each is a field of [`Pack`].
pub const EXPORTED_GROUPS: &[&str] = &["brain", "chrome", "languages", "layout", "site", "theme"];
/// Settings groups that never leave the database: `notify` holds a phone
/// number and a chat id, `ai` and `control_room` are the operator's wiring.
/// A test fails when a registered group is on neither list.
pub const NOT_EXPORTED_GROUPS: &[&str] = &["ai", "control_room", "notify"];
/// Fields of the `site` group that name a stored file of this one site.
const SITE_LOCAL_FIELDS: &[&str] = &["logo_file", "favicon_file"];

/// Path (with `/`) to bytes. Sorted, so two equal states give equal trees.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree(pub BTreeMap<String, Vec<u8>>);

/// What [`write`] did to a directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changed {
    pub written: Vec<String>,
    pub removed: Vec<String>,
}

impl Changed {
    pub fn is_empty(&self) -> bool {
        self.written.is_empty() && self.removed.is_empty()
    }
}

/// The site's declarative state as a tree of files.
pub async fn export(state: &AppState) -> anyhow::Result<Tree> {
    to_tree(&snapshot(state).await?.pack)
}

/// `v` with every object's keys sorted, at any depth.
fn sorted(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let mut out = Map::new();
            for k in keys {
                out.insert(k.clone(), sorted(&m[k]));
            }
            Value::Object(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// The one way a file is written: sorted keys, two-space indent, a final
/// newline.
pub fn canonical(v: &Value) -> anyhow::Result<Vec<u8>> {
    let mut out = serde_json::to_vec_pretty(&sorted(v))?;
    out.push(b'\n');
    Ok(out)
}

/// A slug or piece type as a file name: `[a-z0-9_-]`, never empty.
fn file_stem(kind: &str, name: &str) -> anyhow::Result<String> {
    let ok = !name.is_empty()
        && name.len() <= 120
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if !ok {
        bail!("{kind} {name:?} cannot be a file name");
    }
    Ok(name.to_owned())
}

/// A pack as the files of a repository. The pack's `plans`, `seed` and
/// `directions` have no place in the layout and are refused.
pub fn to_tree(pack: &Pack) -> anyhow::Result<Tree> {
    if !pack.plans.is_empty() || !pack.seed.is_empty() || !pack.directions.is_empty() {
        bail!("a repository holds no plans, seed rows or directions");
    }
    let mut files = BTreeMap::new();
    let mut put = |path: String, v: Value| -> anyhow::Result<()> {
        if files.insert(path.clone(), canonical(&v)?).is_some() {
            bail!("two objects map to {path}");
        }
        Ok(())
    };
    put(
        CELL_FILE.into(),
        json!({
            "format": FORMAT,
            "id": pack.id,
            "version": pack.version,
            "modules": pack.modules,
        }),
    )?;
    put("theme.json".into(), serde_json::to_value(&pack.theme)?)?;
    let groups = [
        ("site", pack.site.as_ref().map(serde_json::to_value)),
        ("chrome", pack.chrome.as_ref().map(serde_json::to_value)),
        (
            "languages",
            pack.languages.as_ref().map(serde_json::to_value),
        ),
        ("brain", pack.brain.as_ref().map(serde_json::to_value)),
        ("layout", pack.layout.map(|on| Ok(json!({"enabled": on})))),
    ];
    for (group, value) in groups {
        if let Some(value) = value.transpose()? {
            put(format!("settings/{group}.json"), value)?;
        }
    }
    for page in &pack.pages {
        let stem = file_stem("page", &page.slug)?;
        put(format!("pages/{stem}.json"), serde_json::to_value(page)?)?;
    }
    for post in &pack.posts {
        let v = serde_json::to_value(post)?;
        let stem = file_stem("post", v["slug"].as_str().unwrap_or(""))?;
        put(format!("posts/{stem}.json"), v)?;
    }
    for piece in &pack.compositions {
        let stem = file_stem("piece", piece["type"].as_str().unwrap_or(""))?;
        let version = piece["version"]
            .as_u64()
            .ok_or_else(|| anyhow!("piece {stem} has no version"))?;
        put(format!("pieces/{stem}@{version}.json"), piece.clone())?;
    }
    Ok(Tree(files))
}

fn parse(tree: &Tree, path: &str) -> anyhow::Result<Option<Value>> {
    tree.0
        .get(path)
        .map(|bytes| serde_json::from_slice(bytes).with_context(|| format!("parsing {path}")))
        .transpose()
}

/// The files under `dir/` in the tree, parsed, in path order.
fn parse_under(tree: &Tree, dir: &str) -> anyhow::Result<Vec<Value>> {
    let prefix = format!("{dir}/");
    tree.0
        .keys()
        .filter(|p| p.starts_with(&prefix) && p.ends_with(".json"))
        .map(|p| parse(tree, p).map(|v| v.unwrap_or(Value::Null)))
        .collect()
}

/// The pack a tree describes. A file outside the layout is refused, so a
/// typo in a path never passes as "nothing changed".
pub fn from_tree(tree: &Tree) -> anyhow::Result<Pack> {
    let cell = parse(tree, CELL_FILE)?.ok_or_else(|| anyhow!("no {CELL_FILE}"))?;
    let format = cell["format"].as_u64();
    if format != Some(u64::from(FORMAT)) {
        bail!("{CELL_FILE}: format {format:?} is not {FORMAT}");
    }
    for path in tree.0.keys() {
        let known = path == CELL_FILE
            || path == "theme.json"
            || ["settings/", "pages/", "posts/", "pieces/"]
                .iter()
                .any(|d| path.starts_with(d) && path.ends_with(".json"));
        if !known {
            bail!("{path} is not part of a repository (format {FORMAT})");
        }
    }
    let theme = parse(tree, "theme.json")?.ok_or_else(|| anyhow!("no theme.json"))?;
    let mut pack = json!({
        "id": cell["id"],
        "version": cell["version"],
        "theme": theme,
        "pages": parse_under(tree, "pages")?,
        "posts": parse_under(tree, "posts")?,
    });
    if !cell["modules"].is_null() {
        pack["modules"] = cell["modules"].clone();
    }
    let pieces = parse_under(tree, "pieces")?;
    if !pieces.is_empty() {
        pack["compositions"] = Value::Array(pieces);
    }
    for path in tree.0.keys().filter(|p| p.starts_with("settings/")) {
        let group = path
            .trim_start_matches("settings/")
            .trim_end_matches(".json");
        let value = parse(tree, path)?.unwrap_or(Value::Null);
        match group {
            "site" | "chrome" | "languages" | "brain" => pack[group] = value,
            "layout" => pack["layout"] = value["enabled"].clone(),
            other => bail!("settings/{other}.json: {other} is not an exported group"),
        }
    }
    serde_json::from_value(pack).context("reading the repository as a pack")
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> anyhow::Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        // `.git` and the committer's own folder are not state.
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_dir() {
            walk(root, &path, out)?;
        } else {
            let rel = path
                .strip_prefix(root)?
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.insert(
                rel,
                std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?,
            );
        }
    }
    Ok(())
}

/// The tree a directory holds. Names that start with a dot are skipped.
pub fn read_tree(dir: &Path) -> anyhow::Result<Tree> {
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out)?;
    Ok(Tree(out))
}

/// A repository directory as a pack: how `karb pack apply` reads one.
pub fn read_dir(dir: &Path) -> anyhow::Result<Pack> {
    let mut pack = from_tree(&read_tree(dir)?)?;
    pack.dir = Some(dir.to_path_buf());
    Ok(pack)
}

/// Makes `dir` hold exactly `tree`: writes files whose bytes differ, removes
/// files the tree no longer has, and leaves names that start with a dot.
pub fn write(tree: &Tree, dir: &Path) -> anyhow::Result<Changed> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let have = read_tree(dir)?;
    let mut changed = Changed::default();
    for (path, bytes) in &tree.0 {
        if have.0.get(path) == Some(bytes) {
            continue;
        }
        let file = dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&file, bytes).with_context(|| format!("writing {}", file.display()))?;
        changed.written.push(path.clone());
    }
    for path in have.0.keys().filter(|p| !tree.0.contains_key(*p)) {
        std::fs::remove_file(dir.join(path))?;
        changed.removed.push(path.clone());
    }
    Ok(changed)
}

/// The paths where two trees differ, each with `+` (only in `to`), `-`
/// (only in `from`) or `~` (changed).
pub fn diff(from: &Tree, to: &Tree) -> Vec<String> {
    let mut out = Vec::new();
    for (path, bytes) in &to.0 {
        match from.0.get(path) {
            None => out.push(format!("+ {path}")),
            Some(old) if old != bytes => out.push(format!("~ {path}")),
            Some(_) => {}
        }
    }
    for path in from.0.keys().filter(|p| !to.0.contains_key(*p)) {
        out.push(format!("- {path}"));
    }
    out.sort_by(|a, b| a[2..].cmp(&b[2..]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_sorts_keys_at_every_depth_and_ends_with_a_newline() {
        let a = canonical(&json!({"b": {"z": 1, "a": [{"y": 1, "x": 2}]}, "a": 1})).unwrap();
        let text = String::from_utf8(a).unwrap();
        assert!(text.ends_with("}\n"));
        let order: Vec<usize> = ["\"a\": 1", "\"b\"", "\"a\": [", "\"x\"", "\"y\"", "\"z\""]
            .iter()
            .map(|k| text.find(k).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{text}");
    }

    #[test]
    fn a_file_outside_the_layout_is_refused() {
        let mut tree = Tree::default();
        tree.0.insert(
            CELL_FILE.into(),
            canonical(&json!({"format": 1, "id": "cell", "version": 1})).unwrap(),
        );
        tree.0.insert("page/home.json".into(), b"{}\n".to_vec());
        let e = from_tree(&tree).unwrap_err().to_string();
        assert!(e.contains("page/home.json"), "{e}");
    }

    #[test]
    fn a_slug_that_is_not_a_file_name_is_refused() {
        assert!(file_stem("page", "../x").is_err());
        assert!(file_stem("page", "").is_err());
        assert_eq!(file_stem("page", "about-us").unwrap(), "about-us");
    }
}
