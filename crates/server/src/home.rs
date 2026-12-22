//! The home as a repository: a site's definitions written as files.
//!
//! `export` reads what describes the site (the theme, the settings a pack
//! seeds, the module switches, the pages, posts, plans and pieces, and the
//! media those refer to) and gives it back as a [`Pack`]. `write` puts it in
//! a directory as `pack.json` and `media/`, the form `karb pack apply`
//! already reads: applying an export to a fresh site gives a site that
//! exports the same tree.
//!
//! **Rows stay in the database.** No entity row is exported, so no lead,
//! booking, customer or message can reach the tree; nor does any settings
//! group beyond the ones a pack seeds, so no provider key does either.
//! Translations have their own file (`karb translations import`).
//!
//! **Not everything travels.** The site's logo and tab icon are ids of
//! stored files and are left out; a piece's media reference is kept as
//! stored. Each is reported as a note.
//!
//! **Stable.** Pages and posts are in slug order, plans in position order,
//! pieces in the order they were saved, and a file is rewritten only when
//! its bytes differ: an unchanged site gives an unchanged tree, which is
//! what makes the directory fit for git.
//!
//! **Media.** A `/media/<id>` reference becomes `media/<file>`, named after
//! the stored file's own name. Two different files with one name are told
//! apart by a short hash of their bytes. A reference whose file cannot be
//! read is left as it is and reported.

use crate::app::AppState;
use crate::pack::{self, FLEET_MODULE, KERNEL_MODULE, MEDIA_PREFIX, Pack, PackPlan};
use anyhow::{Context, anyhow};
use karb_core::{
    agent::Brain,
    settings::{SettingsGroup, languages::Languages, site::SiteSettings},
    site::{ChromeSettings, Page, Post, theme::ThemeSettings},
    storage::{Kind, SITE_SUBJECT, Scope, StorageError},
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The largest media file an export carries.
const MAX_MEDIA_BYTES: u64 = 64 * 1024 * 1024;
const MEDIA_URL: &str = "/media/";
const PACK_FILE: &str = "pack.json";
const MEDIA_DIR: &str = "media";

/// A site's definitions, ready to be written.
#[derive(Debug, Clone)]
pub struct HomeExport {
    pub pack: Pack,
    /// File name under `media/`, and its bytes.
    pub media: BTreeMap<String, Vec<u8>>,
    /// What was left out and why, one line each. Never a value.
    pub notes: Vec<String>,
}

impl HomeExport {
    /// `pack.json` as it is written: pretty, with a final newline.
    pub fn pack_json(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string_pretty(&self.pack)? + "\n")
    }
}

/// One file of the tree: written, already the same, or removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeChange {
    Wrote(String),
    Kept(String),
    Removed(String),
}

impl std::fmt::Display for HomeChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HomeChange::Wrote(p) => write!(f, "+ {p}"),
            HomeChange::Kept(p) => write!(f, "= {p}"),
            HomeChange::Removed(p) => write!(f, "- {p}"),
        }
    }
}

fn id_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')
}

/// The media ids a string refers to: the whole string `/media/<id>`, or
/// each markdown `](/media/<id>` inside it. The same two forms a pack's
/// `media/<file>` takes.
fn ids_in(s: &str) -> Vec<&str> {
    if let Some(id) = s.strip_prefix(MEDIA_URL)
        && !id.is_empty()
        && id.bytes().all(id_char)
    {
        return vec![id];
    }
    let needle = "](/media/";
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find(needle) {
        let tail = &rest[i + needle.len()..];
        let end = tail.bytes().position(|b| !id_char(b)).unwrap_or(tail.len());
        if end > 0 {
            out.push(&tail[..end]);
        }
        rest = &tail[end..];
    }
    out
}

/// Every media id under `v`, in the order met, each once.
fn collect_ids(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            for id in ids_in(s) {
                if !out.iter().any(|o| o == id) {
                    out.push(id.to_owned());
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| collect_ids(x, out)),
        Value::Object(o) => o.values().for_each(|x| collect_ids(x, out)),
        _ => {}
    }
}

/// Turns `/media/<id>` into `media/<file>` for every id in `names`.
fn rewrite_ids(v: &mut Value, names: &BTreeMap<String, String>) {
    match v {
        Value::String(s) => {
            if let Some(name) = s.strip_prefix(MEDIA_URL).and_then(|id| names.get(id)) {
                *s = format!("{MEDIA_PREFIX}{name}");
                return;
            }
            let needle = "](/media/";
            if !s.contains(needle) {
                return;
            }
            let mut out = String::with_capacity(s.len());
            let mut rest = s.as_str();
            while let Some(i) = rest.find(needle) {
                let tail = &rest[i + needle.len()..];
                let end = tail.bytes().position(|b| !id_char(b)).unwrap_or(tail.len());
                out.push_str(&rest[..i]);
                match names.get(&tail[..end]) {
                    Some(name) => {
                        out.push_str("](");
                        out.push_str(MEDIA_PREFIX);
                        out.push_str(name);
                    }
                    None => {
                        out.push_str(needle);
                        out.push_str(&tail[..end]);
                    }
                }
                rest = &tail[end..];
            }
            out.push_str(rest);
            *s = out;
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rewrite_ids(x, names)),
        Value::Object(o) => o.values_mut().for_each(|x| rewrite_ids(x, names)),
        _ => {}
    }
}

fn extension_of(content_type: &str) -> &'static str {
    match content_type {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/avif" => "avif",
        "image/svg+xml" => "svg",
        _ => "bin",
    }
}

/// A file name a pack accepts (`[A-Za-z0-9._-]`, no leading dot, at most
/// 120 bytes), made from the stored file's name; it keeps its extension, or
/// gets one from the content type.
fn media_name(filename: &str, content_type: &str) -> String {
    let clean = |s: &str| -> String {
        let s: String = s
            .bytes()
            .map(|b| match pack::media_name_char(b) {
                true => b as char,
                false => '-',
            })
            .collect();
        s.trim_matches(['.', '-']).to_owned()
    };
    let ext_ok =
        |e: &str| (1..=8).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_alphanumeric());
    let (stem, ext) = match filename.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext_ok(ext) => (clean(stem), ext.to_owned()),
        _ => (clean(filename), extension_of(content_type).to_owned()),
    };
    let stem = if stem.is_empty() { "file" } else { &stem };
    let stem = &stem[..stem.len().min(100)];
    format!("{stem}.{ext}")
}

/// `name` with eight hex digits of the bytes' hash before its extension.
fn with_hash(name: &str, bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let hex: String = hash[..4].iter().map(|b| format!("{b:02x}")).collect();
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-{hex}.{ext}"),
        None => format!("{name}-{hex}"),
    }
}

/// A settings group as its type, with the version it is stored at (0 when
/// it was never saved).
async fn group<T: DeserializeOwned>(state: &AppState, name: &str) -> anyhow::Result<(T, i64)> {
    let (value, version) = state
        .settings
        .get(name)
        .await
        .map_err(|e| anyhow!("reading {name} settings: {e}"))?;
    let value = serde_json::from_value(value).with_context(|| format!("{name} settings"))?;
    Ok((value, version))
}

/// The group, when someone has saved it: a group never saved is left out,
/// so applying the export leaves it unset too.
async fn saved<T: DeserializeOwned>(state: &AppState, name: &str) -> anyhow::Result<Option<T>> {
    let (value, version) = group::<T>(state, name).await?;
    Ok((version > 0).then_some(value))
}

async fn rows(state: &AppState, sql: &'static str) -> anyhow::Result<Vec<String>> {
    Ok(sqlx::query_scalar(sql).fetch_all(&state.read_pool).await?)
}

async fn table_exists(state: &AppState, table: &str) -> anyhow::Result<bool> {
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind(table)
            .fetch_one(&state.read_pool)
            .await?;
    Ok(n > 0)
}

/// The blocks a stored page holds, readable or not.
fn blocks_stored(page: Option<&Value>) -> usize {
    let sections = page.and_then(|v| v["doc"]["sections"].as_array());
    sections
        .into_iter()
        .flatten()
        .map(|s| s["blocks"].as_array().map_or(0, Vec::len))
        .sum()
}

fn blocks_of(page: &Page) -> usize {
    page.doc.sections.iter().map(|s| s.blocks.len()).sum()
}

/// The site's definitions as a pack with the id `id`. Runs no command.
pub async fn export(state: &AppState, id: &str) -> anyhow::Result<HomeExport> {
    let mut notes = Vec::new();

    let (theme, _) = state
        .settings
        .get(ThemeSettings::GROUP)
        .await
        .map_err(|e| anyhow!("reading theme settings: {e}"))?;
    let theme: ThemeSettings =
        serde_json::from_value(ThemeSettings::upgrade_value(theme)).context("theme settings")?;
    let layout: Option<Value> = saved(state, "layout").await?;

    // The modules that are on, in registry order; the kernel and the control
    // room's module are never a pack's to list.
    let modules: Vec<String> = pack::module_ids(state)
        .into_iter()
        .filter(|m| m != KERNEL_MODULE && m != FLEET_MODULE && state.modules.is_enabled(m))
        .collect();

    let mut pages = Vec::new();
    let sql = "SELECT data FROM site_page ORDER BY json_extract(data, '$.slug')";
    for (i, data) in rows(state, sql).await?.iter().enumerate() {
        let stored = serde_json::from_str::<Value>(data).ok();
        match stored.as_ref().and_then(Page::lenient) {
            Some(page) => {
                let dropped = blocks_stored(stored.as_ref()) - blocks_of(&page);
                if dropped > 0 {
                    notes.push(format!(
                        "page {i}: {dropped} block(s) do not read; left out"
                    ));
                }
                pages.push(page);
            }
            None => notes.push(format!("page {i}: does not read; left out")),
        }
    }

    let mut posts = Vec::new();
    let sql = "SELECT data FROM site_post ORDER BY json_extract(data, '$.slug')";
    for (i, data) in rows(state, sql).await?.iter().enumerate() {
        match serde_json::from_str::<Post>(data) {
            Ok(post) => posts.push(post),
            Err(_) => notes.push(format!("post {i}: does not read; left out")),
        }
    }

    let plan_rows: Vec<(String, String, String, i64, i64, String, i64)> = sqlx::query_as(
        "SELECT slug, name, description, price_rial, duration_days, quotas, position
         FROM plan ORDER BY position, slug",
    )
    .fetch_all(&state.read_pool)
    .await?;
    let mut plans = Vec::new();
    for (slug, name, description, price_rial, duration_days, quotas, position) in plan_rows {
        let quotas = serde_json::from_str(&quotas).with_context(|| format!("plan {slug}"))?;
        plans.push(PackPlan {
            slug,
            name,
            description,
            price_rial,
            duration_days,
            quotas,
            position,
        });
    }

    let mut compositions = Vec::new();
    if table_exists(state, "site_composition").await? {
        let sql = "SELECT data FROM site_composition ORDER BY id";
        for (i, data) in rows(state, sql).await?.iter().enumerate() {
            match serde_json::from_str::<Value>(data) {
                Ok(v) => compositions.push(v),
                Err(_) => notes.push(format!("piece {i}: does not read; left out")),
            }
        }
    }

    // The logo and the tab icon are the ids of stored files, which mean
    // nothing on another site, and a pack has no way to carry them.
    let mut site = saved::<SiteSettings>(state, SiteSettings::GROUP).await?;
    if let Some(site) = &mut site {
        for (what, file) in [
            ("logo", &mut site.logo_file),
            ("tab icon", &mut site.favicon_file),
        ] {
            if file.take().is_some() {
                notes.push(format!(
                    "site {what}: a stored file's id; not carried, set it again on the other site"
                ));
            }
        }
    }

    let pack = Pack {
        id: id.to_owned(),
        version: 1,
        theme,
        brain: saved::<Brain>(state, Brain::GROUP).await?,
        modules: Some(modules),
        languages: saved::<Languages>(state, Languages::GROUP).await?,
        site,
        chrome: saved::<ChromeSettings>(state, ChromeSettings::GROUP).await?,
        pages,
        posts,
        plans,
        seed: vec![],
        compositions,
        layout: layout.and_then(|v| v["enabled"].as_bool()),
        directions: vec![],
        dir: None,
    };

    // Media: read each file once, name it, and point the references at it.
    // Pieces are left as they are: applying a pack uploads no media for a
    // piece, so a rewritten reference there would point at nothing.
    let mut value = serde_json::to_value(&pack)?;
    let pieces = value.as_object_mut().and_then(|o| o.remove("compositions"));
    let mut in_pieces = Vec::new();
    if let Some(pieces) = &pieces {
        collect_ids(pieces, &mut in_pieces);
    }
    if !in_pieces.is_empty() {
        notes.push(format!(
            "pieces: {} media reference(s) are kept as stored; a pack carries no media for a piece",
            in_pieces.len()
        ));
    }
    let mut ids = Vec::new();
    collect_ids(&value, &mut ids);
    let mut media: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for (i, media_id) in ids.iter().enumerate() {
        let read = state
            .files
            .storage
            .read(media_id, Scope::Subject(SITE_SUBJECT), MAX_MEDIA_BYTES)
            .await;
        // Only what the site itself serves at `/media/<id>`: the site's own
        // files of kind `media`. Anything else stays where it is.
        let (file, bytes) = match read {
            Ok((file, bytes)) if file.kind == Kind::Media => (file, bytes),
            Ok(_) | Err(StorageError::NotFound) => {
                notes.push(format!(
                    "media {i}: not a media file of the site; its reference is kept"
                ));
                continue;
            }
            Err(_) => {
                notes.push(format!("media {i}: cannot be read; its reference is kept"));
                continue;
            }
        };
        // One name, one file, also on a disk that ignores case.
        let mut name = media_name(&file.filename, &file.content_type);
        let taken = |name: &str, media: &BTreeMap<String, Vec<u8>>| {
            media
                .iter()
                .any(|(n, b)| n.eq_ignore_ascii_case(name) && *b != bytes)
        };
        if taken(&name, &media) {
            name = with_hash(&name, &bytes);
        }
        if taken(&name, &media) {
            notes.push(format!(
                "media {i}: its name is taken; its reference is kept"
            ));
            continue;
        }
        media.insert(name.clone(), bytes);
        names.insert(media_id.clone(), name);
    }
    rewrite_ids(&mut value, &names);
    if let (Some(pieces), Some(o)) = (pieces, value.as_object_mut()) {
        o.insert("compositions".into(), pieces);
    }
    let pack: Pack = serde_json::from_value(value).context("the exported pack does not read")?;

    Ok(HomeExport { pack, media, notes })
}

/// The number of the newest event, for a commit to name (0 for an empty log).
pub async fn event_seq(state: &AppState) -> anyhow::Result<i64> {
    let seq: Option<i64> = sqlx::query_scalar("SELECT MAX(seq) FROM event_log")
        .fetch_one(&state.read_pool)
        .await?;
    Ok(seq.unwrap_or(0))
}

fn put(path: &Path, bytes: &[u8], shown: String) -> anyhow::Result<HomeChange> {
    let link = std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
    anyhow::ensure!(!link, "{shown} is a link; not written");
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(HomeChange::Kept(shown));
    }
    std::fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))?;
    Ok(HomeChange::Wrote(shown))
}

/// Writes the export under `dir`: `pack.json`, then `media/`, where a file
/// the export no longer holds is removed. Nothing else in `dir` is touched
/// (a `.git` folder, a README). A directory that already holds other things
/// and no `pack.json` is refused, so an export never lands in the wrong
/// place.
pub fn write(dir: &Path, export: &HomeExport) -> anyhow::Result<Vec<HomeChange>> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let refuse = |why: &str| {
        anyhow!(
            "{} {why}: it is not this home's export; choose an empty directory",
            dir.display()
        )
    };
    let is_link = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    let pack_file = dir.join(PACK_FILE);
    if is_link(&pack_file) || is_link(&dir.join(MEDIA_DIR)) {
        return Err(refuse("holds a link where the export writes"));
    }
    if pack_file.is_file() {
        // Only over an earlier export of the same home: an authored pack
        // (another id, or looks of its own) is never overwritten.
        let old: Option<Value> = std::fs::read_to_string(&pack_file)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok());
        let same = old.is_some_and(|v| {
            v["id"] == export.pack.id.as_str()
                && v.get("directions").is_none()
                && v.get("seed").is_none()
        });
        if !same {
            return Err(refuse("holds another pack"));
        }
    } else {
        let others = std::fs::read_dir(dir)?
            .filter_map(Result::ok)
            .any(|e| e.file_name() != ".git");
        if others {
            return Err(refuse(&format!("holds files and no {PACK_FILE}")));
        }
    }
    let mut out = vec![put(
        &dir.join(PACK_FILE),
        export.pack_json()?.as_bytes(),
        PACK_FILE.to_owned(),
    )?];

    let media_dir = dir.join(MEDIA_DIR);
    if !export.media.is_empty() {
        std::fs::create_dir_all(&media_dir)?;
    }
    for (name, bytes) in &export.media {
        out.push(put(
            &media_dir.join(name),
            bytes,
            format!("{MEDIA_DIR}/{name}"),
        )?);
    }
    if media_dir.is_dir() {
        let mut stale = BTreeSet::new();
        for entry in std::fs::read_dir(&media_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type()?.is_file() && !export.media.contains_key(&name) {
                stale.insert(name);
            }
        }
        for name in stale {
            std::fs::remove_file(media_dir.join(&name))?;
            out.push(HomeChange::Removed(format!("{MEDIA_DIR}/{name}")));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_are_found_whole_and_in_markdown() {
        assert_eq!(ids_in("/media/0199-ab"), vec!["0199-ab"]);
        assert_eq!(
            ids_in("x ![a](/media/a1) y [b](/media/b2) z"),
            vec!["a1", "b2"]
        );
        assert!(ids_in("/media/a?w=640").is_empty());
        assert!(ids_in("https://example.com/media/a").is_empty());
        assert!(ids_in("/media/").is_empty());
    }

    #[test]
    fn references_are_rewritten_and_unknown_ones_kept() {
        let names: BTreeMap<String, String> = [("a1".to_owned(), "logo.png".to_owned())].into();
        let mut v = json!({
            "logo": "/media/a1",
            "other": "/media/zz",
            "text": "![x](/media/a1) and ![y](/media/zz) and ![z](/media/a12)",
        });
        rewrite_ids(&mut v, &names);
        assert_eq!(v["logo"], "media/logo.png");
        assert_eq!(v["other"], "/media/zz");
        assert_eq!(
            v["text"],
            "![x](media/logo.png) and ![y](/media/zz) and ![z](/media/a12)"
        );
    }

    #[test]
    fn a_media_name_is_one_a_pack_accepts() {
        assert_eq!(
            media_name("clinic photo.JPG", "image/jpeg"),
            "clinic-photo.JPG"
        );
        assert_eq!(media_name("عکس.png", "image/png"), "file.png");
        assert_eq!(media_name(".hidden", "image/webp"), "hidden.webp");
        assert_eq!(media_name("", "image/gif"), "file.gif");
        assert_eq!(media_name("a.b.c.webp", "image/webp"), "a.b.c.webp");
        let long = media_name(&"x".repeat(300), "image/png");
        assert!(long.len() <= 120 && long.ends_with(".png"));
    }

    #[test]
    fn a_hash_tells_two_files_with_one_name_apart() {
        let a = with_hash("logo.png", b"one");
        let b = with_hash("logo.png", b"two");
        assert_ne!(a, b);
        assert!(a.starts_with("logo-") && a.ends_with(".png") && a.len() == "logo-.png".len() + 8);
    }
}
