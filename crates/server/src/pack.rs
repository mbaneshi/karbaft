//! Starter packs: a theme, pages, posts and plans that seed a new site.
//!
//! Packs seed, the dashboard owns. `apply` only adds what is missing: a page
//! or post whose slug already exists is kept as the owner left it, and the
//! pack theme is applied only while the `theme` settings group has never
//! been saved (version 0); once anyone saves a theme, even one equal to the
//! defaults, it is the owner's and is kept. Plans are seeded **archived**
//! (not for sale), whatever the pack says: a price is money, so the owner
//! reviews it and puts the plan on sale in the dashboard. Every write goes through
//! `Commands::run` as the system actor, so it lands in the event log.
//!
//! **Media.** A pack applied from a directory may ship images in `media/`.
//! A string prop that is exactly `media/<file>`, or a markdown image or link
//! `](media/<file>)` inside a string, is uploaded as site media when the item
//! that uses it is added, and rewritten to `/media/<id>`. Each file uploads
//! once per apply; items already on the site are kept as they are, so a
//! second apply uploads nothing. Seed rows may use `media/<file>` too (a
//! share image, a logo): it becomes `/media/<id>`, or the bare `<id>` where
//! the type's schema says the field holds a file id (the `image_file` widget
//! with a pattern: a product's photo, the site's logo and tab icon). Missing
//! files fail before any write.
//!
//! **Vars.** `{{business_name}}`, `{{city}}` and the contact keys
//! ([`VAR_KEYS`]) in any string of the pack are
//! filled from [`PackVars`] before anything else, in one pass: a value is
//! never expanded again, so a name holding `{{city}}`, quotes or `$(…)` lands
//! verbatim. A missing value fills with nothing, so a pack must read well
//! either way; `{{business_name|text}}` fills with `text` instead when the
//! value is missing or blank (the fallback is the pack's own text, copied
//! as it is). A member whose whole value is `{{key?}}` is taken out when
//! the value is missing, for a field that may not be empty (a map link). A
//! list item whose `href` is such a member is taken out whole (a footer link).
//! Any other `{{…}}` is left as it is. A pack without its own
//! `site` settings is given the site name from a non-blank `business_name`
//! (#336), so a demo's header carries the business's name.

use crate::app::AppState;
use anyhow::{Context, anyhow, bail};
use karb_core::site::acts_of;
use karb_core::{
    agent::Brain,
    auth::Actor,
    clock::to_db,
    ctx::Ctx,
    notify::NotifySettings,
    settings::{SettingsGroup, languages::Languages, site::SiteSettings},
    site::{ChromeSettings, Page, Post, theme::ThemeSettings},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub id: String,
    pub version: u32,
    /// v1 themes (`primary`, `accent`, `radius`, `scale`) are upgraded.
    #[serde(deserialize_with = "theme_any_version")]
    pub theme: ThemeSettings,
    #[serde(default)]
    pub brain: Option<Brain>,
    /// The modules the business uses (module ids, e.g. `appointments`,
    /// `leads`). The first apply, on a site with no theme yet, enables
    /// exactly these and disables the rest; a later apply only switches on a
    /// listed module that is off. `None` leaves every module as it is (see
    /// the module notes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modules: Option<Vec<String>>,
    /// The site's base language and extra languages (ADR 0028); seeded first,
    /// because the language decides how every later text is saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Languages>,
    /// Site name and tagline; seeded only on a site that never set them.
    #[serde(default)]
    pub site: Option<SiteSettings>,
    /// Header, menu and footer; seeded only on a site that never set them.
    #[serde(default)]
    pub chrome: Option<ChromeSettings>,
    /// What a visitor on a phone gets on top of the page, the folded menu
    /// for one. Seeded on a new site only: a pack applied again never
    /// changes the header of a site at work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<crate::phone_ui::PhoneSettings>,
    pub pages: Vec<Page>,
    pub posts: Vec<Post>,
    /// Posts written in one of the site's extra languages, by language
    /// (ADR 0028): `{"fa": [...]}` on a site whose base is English. Such a
    /// post has no base-language version: it is listed and served only under
    /// its own language (`/fa/blog/<slug>`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub posts_in: BTreeMap<String, Vec<Post>>,
    /// Plans for `/plans`, added by slug when missing, always archived.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<PackPlan>,
    /// Rows of any entity type, added after posts and plans (see
    /// [`SeedRow`]); this is how an industry pack ships its booking setup.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seed: Vec<SeedRow>,
    /// A demonstration pack: it is applied only with its demo data
    /// (`karb pack apply --demo`), never on its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub demo_only: bool,
    /// Loads through a module's import command, run once each, after the
    /// seed rows (see [`crate::pack_demo`]); for data with no record type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<crate::pack_demo::PackImport>,
    /// Pieces (UI primitives stage 5c), each a version: checked as one
    /// batch before anything is written, added when missing, never a pin
    /// moved on a page that exists.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compositions: Vec<Value>,
    /// The page builder's switch, seeded only on a site that never set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<bool>,
    /// Other looks the same pack can be applied in (see [`Direction`]); the
    /// pack as written is the direction `default`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub directions: Vec<Direction>,
    /// The directory the pack was loaded from: `media/<file>` references
    /// resolve against it. `None` for built-in packs.
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

/// The id of the direction every pack has: the pack as it is written.
pub const DEFAULT_DIRECTION: &str = "default";
const DEFAULT_DIRECTION_LABEL: &str = "پیش‌فرض";

/// Another look for the same pack, as data: a whole theme, and for some
/// blocks another variant. The words, pictures, pages and seed rows stay the
/// pack's. One is chosen when the pack is applied (`--direction <id>`) and,
/// like the rest of a pack, only lands on a site that has no theme and no
/// such page yet.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Direction {
    /// `^[a-z][a-z0-9-]{1,30}$`, unique in the pack, never `default`.
    pub id: String,
    /// The name a person chooses it by, in Persian.
    pub label: String,
    /// One line on how it looks.
    #[serde(default)]
    pub about: String,
    /// The theme in place of the pack's.
    #[serde(deserialize_with = "theme_any_version")]
    pub theme: ThemeSettings,
    /// Page slug → block id → variant. Each must name a block the pack has.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variants: BTreeMap<String, BTreeMap<String, String>>,
}

/// One choice of direction, as `karb pack directions` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DirectionChoice {
    pub id: String,
    pub label: String,
    pub about: String,
}

/// The directions a pack can be applied in, `default` first.
pub fn directions(pack: &Pack) -> Vec<DirectionChoice> {
    let mut out = vec![DirectionChoice {
        id: DEFAULT_DIRECTION.to_owned(),
        label: DEFAULT_DIRECTION_LABEL.to_owned(),
        about: String::new(),
    }];
    out.extend(pack.directions.iter().map(|d| DirectionChoice {
        id: d.id.clone(),
        label: d.label.clone(),
        about: d.about.clone(),
    }));
    out
}

fn direction_id_ok(id: &str) -> bool {
    let b = id.as_bytes();
    (2..=31).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
        && id != DEFAULT_DIRECTION
}

/// Sets `variant` on the block `id` anywhere under `node`; whether it was found.
fn set_variant(node: &mut Value, id: &str, variant: &str) -> bool {
    match node {
        Value::Object(o) => {
            if o.get("id").and_then(Value::as_str) == Some(id) && o.contains_key("type") {
                o.insert("variant".to_owned(), Value::String(variant.to_owned()));
                return true;
            }
            o.values_mut().any(|v| set_variant(v, id, variant))
        }
        Value::Array(a) => a.iter_mut().any(|v| set_variant(v, id, variant)),
        _ => false,
    }
}

/// The pack in one of its directions: `None` or `default` is the pack as
/// written. An unknown id is refused with the choices; so is a direction
/// that names a page or block the pack does not have. The variants
/// themselves are checked where every page is, when the pack is applied.
pub fn directed(pack: &Pack, id: Option<&str>) -> anyhow::Result<Pack> {
    let mut seen = BTreeSet::new();
    for d in &pack.directions {
        anyhow::ensure!(
            direction_id_ok(&d.id) && seen.insert(d.id.as_str()),
            "pack {}: direction id {:?} is not a new lowercase id",
            pack.id,
            d.id
        );
        anyhow::ensure!(
            !d.label.trim().is_empty(),
            "pack {}: direction {} has no label",
            pack.id,
            d.id
        );
    }
    let id = id.unwrap_or(DEFAULT_DIRECTION);
    if id == DEFAULT_DIRECTION {
        return Ok(pack.clone());
    }
    let Some(dir) = pack.directions.iter().find(|d| d.id == id) else {
        bail!(
            "pack {} has no direction {id:?}; it has: {}",
            pack.id,
            directions(pack)
                .iter()
                .map(|d| d.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    };
    let mut v = serde_json::to_value(pack)?;
    v["theme"] = serde_json::to_value(&dir.theme)?;
    for (slug, blocks) in &dir.variants {
        let page = v["pages"]
            .as_array_mut()
            .and_then(|pages| pages.iter_mut().find(|p| p["slug"] == slug.as_str()))
            .ok_or_else(|| anyhow!("direction {id}: the pack has no page {slug:?}"))?;
        for (block, variant) in blocks {
            anyhow::ensure!(
                set_variant(page, block, variant),
                "direction {id}: page {slug} has no block {block:?}"
            );
        }
    }
    let mut out: Pack = serde_json::from_value(v).context("applying the direction")?;
    out.dir.clone_from(&pack.dir);
    Ok(out)
}

/// A plan in a pack: what `plans.save` takes, minus `active` (seeded plans
/// are never on sale until the owner says so) and the edit fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackPlan {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub price_rial: i64,
    pub duration_days: i64,
    #[serde(default)]
    pub quotas: std::collections::BTreeMap<String, i64>,
    #[serde(default)]
    pub position: i64,
}

/// One row of an entity type, seeded through `<type>.create`.
///
/// `key` names the row inside the pack. Any string in `data` that is exactly
/// `"@<key>"` becomes the id of the row seeded (or found) under that key,
/// which must come earlier in the list.
///
/// **Identity.** Each `(pack id, key)` is recorded in the `pack_seed` ledger
/// with the row it made or found. A key in the ledger is "already there":
/// its row is kept as the owner left it (edits included), and if the owner
/// deleted it, it is not brought back (nor is a new row that refers to it).
/// Only for a key the ledger does not know yet (a site seeded before the
/// ledger existed) is a row "already there" when an existing row of the same
/// type has an equal value for every key present in `data` (after `@key`
/// resolution; a `null` equals a missing field); keep seed `data` to what
/// identifies the row.
///
/// Types that hold personal data (a retention rule or intake fields, e.g.
/// bookings and leads) cannot be seeded.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedRow {
    #[serde(rename = "type")]
    pub type_: String,
    pub key: String,
    pub data: Value,
    /// Only for a new site: the row is added when, before this apply, the pack
    /// had never seeded this site and no type the pack seeds held a row. A row
    /// that switches something on (a way to pay or to deliver) is marked so,
    /// and a later apply never turns it on for a business already at work.
    #[serde(default)]
    pub new_site_only: bool,
}

fn theme_any_version<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ThemeSettings, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    serde_json::from_value(ThemeSettings::upgrade_value(v)).map_err(serde::de::Error::custom)
}

/// One line of the plan: `kind` is `theme`, a settings group, `page`,
/// `post`, `plan` or `media` (a file uploaded from the pack).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackChange {
    Added { kind: String, slug: String },
    Kept { kind: String, slug: String },
}

impl std::fmt::Display for PackChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackChange::Added { kind, slug } => write!(f, "+ {kind} {slug}"),
            PackChange::Kept { kind, slug } => write!(f, "= {kind} {slug}"),
        }
    }
}

/// Generic starter packs only (box 1, FD-24): a customer's own pack, ours
/// included, lives outside the binary and is applied by path.
const PACKS: &[(&str, &str)] = &[(
    "professional",
    include_str!("../../../packs/professional/pack.json"),
)];

/// Names of the built-in packs.
pub fn names() -> Vec<&'static str> {
    PACKS.iter().map(|(n, _)| *n).collect()
}

/// A built-in pack by name; `None` if there is no such pack.
pub fn by_name(name: &str) -> Option<Pack> {
    let (_, text) = PACKS.iter().find(|(n, _)| *n == name)?;
    refuse_unread_style(text).expect("built-in pack styles read");
    let text = crate::brand::current().fill(text, "fa");
    Some(serde_json::from_str(&text).expect("built-in pack parses"))
}

/// The system actor of an export's apply (see [`crate::home_apply`]): it may
/// write what an export carries and nothing else.
pub(crate) fn system_ctx(state: &AppState) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = ["settings:write", "modules:write", "translation:write"]
        .map(String::from)
        .to_vec();
    actor.perms.extend(
        crate::home::RECORD_TYPES
            .iter()
            .map(|t| format!("{t}:write")),
    );
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// The system actor with a one-off grant of exactly what seeding needs.
fn seeder(state: &AppState, pack: &Pack) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = [
        "page:write",
        "post:write",
        "settings:write",
        "plans:write",
        "modules:write",
    ]
    .map(String::from)
    .to_vec();
    actor
        .perms
        .extend(pack.seed.iter().map(|r| format!("{}:write", r.type_)));
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

pub(crate) async fn slug_exists(state: &AppState, table: &str, slug: &str) -> anyhow::Result<bool> {
    // `table` is one of two literals below, never input.
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE json_extract(data, '$.slug') = ?");
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(slug)
        .fetch_one(&state.pool)
        .await?;
    Ok(n > 0)
}

pub(crate) async fn run(
    state: &AppState,
    ctx: &Ctx,
    name: &str,
    input: serde_json::Value,
) -> anyhow::Result<()> {
    state
        .commands
        .run(ctx, name, input)
        .await
        .map_err(|e| anyhow!("{name}: {e}"))?;
    Ok(())
}

/// The kernel's own module: always on, never a pack's to switch.
const KERNEL_MODULE: &str = "site";
/// The control room's module: never a pack's to choose (see the module notes).
pub const FLEET_MODULE: &str = "fleet";

/// Every module id of this build, in registry order.
fn module_ids(state: &AppState) -> Vec<String> {
    state
        .modules
        .list()
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|m| m["id"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Whether `module` is sold on this site and not yet unlocked here.
pub(crate) fn locked(state: &AppState, module: &str) -> bool {
    let list = state.modules.list();
    list.as_array().is_some_and(|a| {
        a.iter()
            .any(|m| m["id"] == module && m.get("locked").is_some())
    })
}

/// Whether the pack counts on `module`. On a fresh site, as the pack's list
/// says when it has one. On a seeded site the list only adds: what is on
/// stays on. Without a list, as the site has it, or will once it is unlocked.
/// The kernel and the control room's module are never the pack's to switch.
fn will_enable(state: &AppState, pack: &Pack, fresh: bool, module: &str) -> bool {
    match &pack.modules {
        Some(list) if module != KERNEL_MODULE && module != FLEET_MODULE => {
            list.iter().any(|m| m == module) || (!fresh && state.modules.is_enabled(module))
        }
        _ => state.modules.is_enabled(module) || locked(state, module),
    }
}

/// A site no pack and no person has given a theme yet: the first apply.
/// The theme is the mark because every pack carries one and it is saved
/// once (see the top of this file); it is read before this apply saves it.
pub(crate) async fn is_fresh(state: &AppState) -> anyhow::Result<bool> {
    let (_, version) = state
        .settings
        .get(ThemeSettings::GROUP)
        .await
        .map_err(|e| anyhow!("reading theme settings: {e}"))?;
    Ok(version == 0)
}

/// The pack's module list names modules of this build, each once, and
/// neither the kernel nor the control room. Checked before any write.
fn check_modules(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    let Some(list) = &pack.modules else {
        return Ok(());
    };
    let known = module_ids(state);
    let mut seen = BTreeSet::new();
    for m in list {
        anyhow::ensure!(
            m != FLEET_MODULE && m != KERNEL_MODULE,
            "pack may not list module `{m}`: it is not a business's to switch"
        );
        anyhow::ensure!(
            known.contains(m),
            "pack needs module {m}, which this build does not have"
        );
        anyhow::ensure!(seen.insert(m.as_str()), "module `{m}` is listed twice");
    }
    Ok(())
}

/// The pack's module list (see the module notes), one `module` change per
/// module. On a fresh site the modules are switched to the list: `<id> on`
/// or `<id> off`. On a seeded site the dashboard owns the switches: a
/// listed module that is off is switched on, and a module that is on but
/// not listed is kept, reported as `<id> on (not in the pack's list)`. On
/// either, a module the site has not unlocked stays off, and the change
/// says so.
pub(crate) async fn switch_modules(
    state: &AppState,
    ctx: &Ctx,
    list: Option<&[String]>,
    fresh: bool,
    dry_run: bool,
    out: &mut Vec<PackChange>,
) -> anyhow::Result<()> {
    let Some(list) = list else {
        return Ok(());
    };
    let control_room = state.config.control_room.is_some();
    for id in module_ids(state) {
        if id == KERNEL_MODULE || (id == FLEET_MODULE && control_room) {
            continue;
        }
        let listed = id != FLEET_MODULE && list.contains(&id);
        let on = state.modules.is_enabled(&id);
        // The control room's module is never left on for a business.
        if !fresh && on && !listed && id != FLEET_MODULE {
            out.push(PackChange::Kept {
                kind: "module".into(),
                slug: format!("{id} on (not in the pack's list)"),
            });
            continue;
        }
        let want = listed;
        let slug = format!("{id} {}", if want { "on" } else { "off" });
        if on == want {
            out.push(PackChange::Kept {
                kind: "module".into(),
                slug,
            });
            continue;
        }
        if want && locked(state, &id) {
            out.push(PackChange::Kept {
                kind: "module".into(),
                slug: format!("{id} off (not unlocked: unlock it on the features page)"),
            });
            continue;
        }
        if !dry_run {
            let input = json!({"module": id, "enabled": want});
            run(state, ctx, "modules.set_enabled", input).await?;
        }
        out.push(PackChange::Added {
            kind: "module".into(),
            slug,
        });
    }
    Ok(())
}

/// Every form block must target an enabled intake entity in this build, or
/// it would render and silently store nothing (for example the professional
/// pack in a build without the leads module). Likewise a booking block needs
/// the appointments module. Checked before any write.
fn check_form_targets(state: &AppState, pack: &Pack, fresh: bool) -> anyhow::Result<()> {
    let accepts = |target: &str| {
        state
            .modules
            .entity(target)
            .is_some_and(|d| d.is_intake() && will_enable(state, pack, fresh, &d.module))
    };
    let bookings = will_enable(state, pack, fresh, crate::booking::MODULE);
    for page in &pack.pages {
        let doc = serde_json::to_value(page)?;
        let mut stack = vec![&doc];
        while let Some(v) = stack.pop() {
            match v {
                serde_json::Value::Object(o) => {
                    if o.get("type").and_then(|t| t.as_str()) == Some("booking") && !bookings {
                        return Err(anyhow!(
                            "page `{}`: booking block needs the `appointments` module, which this build \
                             does not have enabled; remove the block or build with that module",
                            page.slug
                        ));
                    }
                    let acts = o.get("type").and_then(|t| t.as_str()).and_then(acts_of);
                    if let Some(acts) = acts {
                        let target = o
                            .get("props")
                            .and_then(|p| p.get(acts.target_prop))
                            .and_then(|t| t.as_str())
                            .unwrap_or("");
                        if !accepts(target) {
                            return Err(anyhow!(
                                "page `{}`: form block targets `{target}`, which this build cannot accept \
                                 (no enabled intake entity of that type); remove the form or build with that module",
                                page.slug
                            ));
                        }
                    }
                    stack.extend(o.values());
                }
                serde_json::Value::Array(a) => stack.extend(a.iter()),
                _ => {}
            }
        }
    }
    Ok(())
}

const MEDIA_PREFIX: &str = "media/";

fn media_name_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')
}

/// The file name of a whole-string `media/<file>` reference.
fn whole_ref(s: &str) -> Option<&str> {
    let name = s.strip_prefix(MEDIA_PREFIX)?;
    let ok = !name.is_empty()
        && name.len() <= 120
        && !name.starts_with('.')
        && name.bytes().all(media_name_char);
    ok.then_some(name)
}

/// Every media file a string refers to: the whole string, or each markdown
/// `](media/<file>` inside it.
fn refs_in(s: &str) -> Vec<&str> {
    if let Some(n) = whole_ref(s) {
        return vec![n];
    }
    let needle = "](media/";
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find(needle) {
        let tail = &rest[i + needle.len()..];
        let end = tail
            .bytes()
            .position(|b| !media_name_char(b))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        if !name.is_empty() && !name.starts_with('.') {
            out.push(name);
        }
        rest = &tail[end..];
    }
    out
}

fn collect_refs(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::String(s) => out.extend(refs_in(s).into_iter().map(str::to_owned)),
        Value::Array(a) => a.iter().for_each(|x| collect_refs(x, out)),
        Value::Object(o) => o.values().for_each(|x| collect_refs(x, out)),
        _ => {}
    }
}

fn rewrite_refs(v: &mut Value, urls: &BTreeMap<String, String>) {
    match v {
        Value::String(s) => {
            if let Some(url) = whole_ref(s).and_then(|n| urls.get(n)) {
                *s = url.clone();
                return;
            }
            for (name, url) in urls {
                let from = format!("](media/{name}");
                if s.contains(&from) {
                    // Only whole names: `](media/a.jpg` must not match `a.jpg.png`.
                    let mut outs = String::with_capacity(s.len());
                    let mut rest = s.as_str();
                    while let Some(i) = rest.find(&from) {
                        let after = &rest[i + from.len()..];
                        let whole = after.bytes().next().is_none_or(|b| !media_name_char(b));
                        outs.push_str(&rest[..i]);
                        outs.push_str(if whole { "](" } else { "](media/" });
                        outs.push_str(if whole { url } else { name });
                        rest = after;
                    }
                    outs.push_str(rest);
                    *s = outs;
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rewrite_refs(x, urls)),
        Value::Object(o) => o.values_mut().for_each(|x| rewrite_refs(x, urls)),
        _ => {}
    }
}

/// The address a stored file is rewritten to.
const MEDIA_URL: &str = "/media/";

/// The part of `schema` that `at` points to, following a `$ref` into the
/// root's `$defs`.
fn deref<'a>(root: &'a Value, at: &'a Value) -> &'a Value {
    let mut at = at;
    // A chain of references ends; the bound only guards a schema that loops.
    for _ in 0..8 {
        let Some(name) = at
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|r| r.strip_prefix("#/$defs/"))
        else {
            break;
        };
        match root.get("$defs").and_then(|d| d.get(name)) {
            Some(next) => at = next,
            None => break,
        }
    }
    at
}

/// A field that holds the id of a stored file, not its address: the
/// `image_file` widget with a pattern (a product's photo, the site's logo).
fn holds_file_id(schema: &Value) -> bool {
    schema.get("x-widget").and_then(Value::as_str) == Some("image_file")
        && schema.get("pattern").is_some()
}

/// Walks `value` beside its type's schema and, where a field holds a file
/// id, writes the id in place of the `/media/<id>` that [`rewrite_refs`]
/// left there. Every other field keeps the address.
fn file_ids(value: &mut Value, root: &Value, schema: &Value) {
    let schema = deref(root, schema);
    for key in ["anyOf", "oneOf", "allOf"] {
        for alt in schema
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            file_ids(value, root, alt);
        }
    }
    match value {
        Value::String(s) => {
            if holds_file_id(schema)
                && let Some(id) = s.strip_prefix(MEDIA_URL)
            {
                *s = id.to_owned();
            }
        }
        Value::Array(items) => {
            if let Some(item) = schema.get("items") {
                items.iter_mut().for_each(|x| file_ids(x, root, item));
            }
        }
        Value::Object(fields) => {
            if let Some(props) = schema.get("properties").and_then(Value::as_object) {
                for (name, x) in fields {
                    if let Some(prop) = props.get(name) {
                        file_ids(x, root, prop);
                    }
                }
            }
        }
        _ => {}
    }
}

/// The schema of one settings group, as the dashboard's form reads it.
fn settings_schema(state: &AppState, group: &str) -> Option<Value> {
    let all = state.registry.schemas();
    all["groups"]
        .as_array()?
        .iter()
        .find(|g| g["group"] == group)
        .map(|g| g["schema"].clone())
}

fn content_type(name: &str) -> &'static str {
    match name
        .rsplit('.')
        .next()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("avif") => "image/avif",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

/// Every `media/` file the pack refers to must exist in its directory.
/// Checked before any write.
fn check_media(pack: &Pack) -> anyhow::Result<()> {
    let mut refs = BTreeSet::new();
    collect_refs(&serde_json::to_value(pack)?, &mut refs);
    if refs.is_empty() {
        return Ok(());
    }
    let Some(dir) = &pack.dir else {
        return Err(anyhow!(
            "pack refers to media ({}) but was not loaded from a directory",
            refs.into_iter().collect::<Vec<_>>().join(", ")
        ));
    };
    let missing: Vec<String> = refs
        .into_iter()
        .filter(|n| !dir.join("media").join(n).is_file())
        .collect();
    if !missing.is_empty() {
        return Err(anyhow!(
            "pack media missing from {}: {}",
            dir.join("media").display(),
            missing.join(", ")
        ));
    }
    Ok(())
}

/// Uploads (once per apply) the media an item refers to and rewrites its
/// references to `/media/<id>`, or to the bare id where the item's `schema`
/// says the field holds one. In a dry run it only reports the uploads.
struct Media<'a> {
    dir: Option<&'a Path>,
    urls: BTreeMap<String, String>,
}

impl Media<'_> {
    async fn resolve(
        &mut self,
        state: &AppState,
        ctx: &Ctx,
        value: &mut Value,
        schema: Option<&Value>,
        dry_run: bool,
        out: &mut Vec<PackChange>,
    ) -> anyhow::Result<()> {
        let mut refs = BTreeSet::new();
        collect_refs(value, &mut refs);
        for name in refs {
            if self.urls.contains_key(&name) {
                continue;
            }
            let url = if dry_run {
                format!("{MEDIA_PREFIX}{name}")
            } else {
                let dir = self
                    .dir
                    .ok_or_else(|| anyhow!("pack media without a directory"))?;
                let path = dir.join("media").join(&name);
                let bytes =
                    std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
                let f = state
                    .files
                    .storage
                    .put_small(
                        ctx,
                        karb_core::storage::SITE_SUBJECT,
                        karb_core::storage::Kind::Media,
                        &name,
                        content_type(&name),
                        bytes,
                    )
                    .await
                    .map_err(|e| anyhow!("uploading media/{name}: {e}"))?;
                format!("{MEDIA_URL}{}", f.id)
            };
            out.push(PackChange::Added {
                kind: "media".into(),
                slug: name.clone(),
            });
            self.urls.insert(name, url);
        }
        if !dry_run {
            rewrite_refs(value, &self.urls);
            if let Some(schema) = schema {
                file_ids(value, schema, schema);
            }
        }
        Ok(())
    }
}

/// The longest value a var may hold, in characters.
pub const MAX_VAR_CHARS: usize = 100;
/// The largest vars file read, in bytes (the job runner's limit too).
pub const MAX_VARS_FILE: u64 = 2048;

/// What a site's pack is filled with (RFC §10): what a person typed about
/// the business, so each is data, never code. Each is one line with no
/// control characters, at most as long as [`VAR_KEYS`] says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackVars {
    pub business_name: Option<String>,
    pub city: Option<String>,
    /// Landline, as the visitor reads it: digits, `+`, `-` and spaces.
    pub phone: Option<String>,
    /// Mobile, in the same form.
    pub mobile: Option<String>,
    /// The owner's own mobile when the pages print another number (the shop's,
    /// given as `mobile` and `phone`): told of requests, never printed.
    pub owner_mobile: Option<String>,
    pub address: Option<String>,
    /// A link to a map service; `https://` only.
    pub map_link: Option<String>,
    /// The page's address, `https://instagram.com/<name>`; the file may give
    /// the name alone.
    pub instagram: Option<String>,
    /// Working hours in one line, e.g. «شنبه تا چهارشنبه ۹ تا ۱۷».
    pub hours: Option<String>,
    pub tagline: Option<String>,
    /// Opening hours a program can read (see [`crate::opening`]).
    pub open: Option<String>,
    /// A link to the Bale chat (see [`bale_value`]).
    pub bale: Option<String>,
    /// When the business is closed besides Fridays, as a sentence.
    pub holidays: Option<String>,
    /// `provider_1` … `provider_9`: the names of the pack's providers.
    pub providers: [Option<String>; 9],
    /// A medical practice's council registration number. A pack reads it as
    /// `council_line`, the whole sentence, so nothing shows without it.
    pub council_number: Option<String>,
}

/// The keys of a vars file and the longest value each may hold, in
/// characters. A pack also reads `phone_tel` and `mobile_tel`: the number
/// with only its digits and a leading `+`, for a `tel:` or `sms:` link.
pub const VAR_KEYS: &[(&str, usize)] = &[
    ("business_name", MAX_VAR_CHARS),
    ("city", MAX_VAR_CHARS),
    ("phone", 20),
    ("mobile", 20),
    ("owner_mobile", 20),
    ("address", 200),
    ("map_link", 300),
    ("instagram", MAX_VAR_CHARS),
    ("hours", 80),
    ("tagline", MAX_VAR_CHARS),
    ("council_number", 20),
];

/// A Bale chat as a link: an `https://` link, or a name or `@name`, which
/// is `https://ble.ir/<name>`.
fn bale_value(v: &str) -> Option<String> {
    let v = v.trim();
    if v.starts_with("https://") {
        return map_value(v);
    }
    let name = v.strip_prefix('@').unwrap_or(v);
    let ok = (3..=32).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    ok.then(|| format!("https://ble.ir/{name}"))
}

/// The keys only a details file may hold: the control room's form does not
/// send them yet.
pub const FILE_KEYS: &[(&str, usize)] = &[
    ("open", 200),
    ("bale", 100),
    ("holidays", 120),
    ("provider_1", 60),
    ("provider_2", 60),
    ("provider_3", 60),
    ("provider_4", 60),
    ("provider_5", 60),
    ("provider_6", 60),
    ("provider_7", 60),
    ("provider_8", 60),
    ("provider_9", 60),
];

/// `provider_3` as its place, 2.
fn provider_place(key: &str) -> Option<usize> {
    let n: usize = key.strip_prefix("provider_")?.parse().ok()?;
    (1..=9).contains(&n).then(|| n - 1)
}

/// A phone number as a contact block takes it: Persian and Arabic digits
/// become Latin ones; then 4 to 20 digits, `+`, `-` or spaces.
fn phone_value(v: &str) -> Option<String> {
    let v: String = v
        .trim()
        .chars()
        .map(|c| match c {
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            c => c,
        })
        .collect();
    let ok = (4..=20).contains(&v.len())
        && v.bytes().any(|b| b.is_ascii_digit())
        && v.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b' '));
    ok.then_some(v)
}

/// An Instagram page as a link: a name, `@name` or the page's address.
fn instagram_value(v: &str) -> Option<String> {
    let v = v.trim();
    let name = ["https://www.instagram.com/", "https://instagram.com/"]
        .iter()
        .find_map(|p| v.strip_prefix(p))
        .map(|rest| rest.trim_end_matches('/'))
        .unwrap_or_else(|| v.strip_prefix('@').unwrap_or(v));
    let ok = (1..=30).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_'));
    ok.then(|| format!("https://instagram.com/{name}"))
}

/// A link to a map: `https://`, with no space or quote in it.
fn map_value(v: &str) -> Option<String> {
    let v = v.trim();
    let ok = v.len() > "https://".len()
        && v.starts_with("https://")
        && !v
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>'));
    ok.then(|| v.to_owned())
}

impl PackVars {
    fn slot(&mut self, key: &str) -> Option<&mut Option<String>> {
        Some(match key {
            "business_name" => &mut self.business_name,
            "city" => &mut self.city,
            "phone" => &mut self.phone,
            "mobile" => &mut self.mobile,
            "owner_mobile" => &mut self.owner_mobile,
            "address" => &mut self.address,
            "map_link" => &mut self.map_link,
            "instagram" => &mut self.instagram,
            "hours" => &mut self.hours,
            "tagline" => &mut self.tagline,
            "open" => &mut self.open,
            "bale" => &mut self.bale,
            "holidays" => &mut self.holidays,
            "council_number" => &mut self.council_number,
            _ => &mut self.providers[provider_place(key)?],
        })
    }

    /// Reads `key=value` lines (the keys of [`VAR_KEYS`]); anything else, a
    /// repeated key, an over-long or control-character value, or a phone,
    /// map link or Instagram name of the wrong form, refuses the whole
    /// file. The value is everything after the first `=`. A refusal names
    /// the line and the key, never the value.
    pub fn from_file(path: &Path) -> anyhow::Result<PackVars> {
        let len = std::fs::metadata(path)
            .with_context(|| format!("reading {}", path.display()))?
            .len();
        anyhow::ensure!(len <= MAX_VARS_FILE, "vars file over {MAX_VARS_FILE} bytes");
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::from_text(&text)
    }

    /// The same lines and the same refusals as [`PackVars::from_file`],
    /// from text already in memory (a recipe's `business` part).
    pub fn from_text(text: &str) -> anyhow::Result<PackVars> {
        let mut vars = PackVars::default();
        for (n, line) in text.split_terminator('\n').enumerate() {
            let n = n + 1;
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| anyhow!("vars line {n}: not key=value"))?;
            let Some(&(_, max)) = VAR_KEYS.iter().chain(FILE_KEYS).find(|(k, _)| *k == key) else {
                anyhow::bail!("vars line {n}: unknown key {key:?}");
            };
            anyhow::ensure!(
                value.chars().count() <= max,
                "vars line {n}: {key} is over {max} characters"
            );
            anyhow::ensure!(
                !value.chars().any(char::is_control),
                "vars line {n}: {key} holds a control character"
            );
            // A blank value is the same as none; the forms are for a value.
            let value = if value.trim().is_empty() {
                value.to_owned()
            } else {
                match key {
                    "phone" | "mobile" | "owner_mobile" => phone_value(value).ok_or_else(|| {
                        anyhow!("vars line {n}: {key} takes 4 to 20 digits, +, - and spaces")
                    })?,
                    "map_link" => map_value(value)
                        .ok_or_else(|| anyhow!("vars line {n}: {key} takes an https:// link"))?,
                    "bale" => bale_value(value).ok_or_else(|| {
                        anyhow!(
                            "vars line {n}: {key} takes a chat name (@name) or an https:// link"
                        )
                    })?,
                    "open" => {
                        anyhow::ensure!(
                            crate::opening::parse(value).is_some(),
                            "vars line {n}: {key} takes days and hours, such as \
                             sat-wed 09:00-13:00,16:00-20:00; thu 09:00-12:00"
                        );
                        value.to_owned()
                    }
                    "instagram" => instagram_value(value).ok_or_else(|| {
                        anyhow!("vars line {n}: {key} takes a page name or its instagram.com link")
                    })?,
                    _ => value.to_owned(),
                }
            };
            let slot = vars.slot(key).expect("a key of the two lists");
            anyhow::ensure!(slot.is_none(), "vars line {n}: {key} given twice");
            *slot = Some(value);
        }
        Ok(vars)
    }

    /// The value of a key a pack may name, non-blank; `None` for a missing
    /// or blank value. `Err` for a key that is not a var.
    fn get(&self, key: &str) -> Result<Option<String>, ()> {
        let tel = |v: &Option<String>| {
            v.as_deref().map(|v| {
                v.chars()
                    .enumerate()
                    .filter(|(i, c)| c.is_ascii_digit() || (*i == 0 && *c == '+'))
                    .map(|(_, c)| c)
                    .collect::<String>()
            })
        };
        let value = match key {
            "business_name" => self.business_name.clone(),
            "city" => self.city.clone(),
            "phone" => self.phone.clone(),
            "mobile" => self.mobile.clone(),
            "address" => self.address.clone(),
            "map_link" => self.map_link.clone(),
            "instagram" => self.instagram.clone(),
            // The sentence on the page follows from `open` unless one is given.
            "hours" => self
                .hours
                .clone()
                .filter(|v| !v.trim().is_empty())
                .or_else(|| Some(crate::opening::sentence(&self.spans()?))),
            "tagline" => self.tagline.clone(),
            "bale" => self.bale.clone(),
            "holidays" => self.holidays.clone(),
            "council_number" => self.council_number.clone(),
            "council_line" => self
                .council_number
                .as_deref()
                .filter(|v| !v.trim().is_empty())
                .map(|v| format!("شمارهٔ نظام پزشکی: {v}")),
            "phone_tel" => tel(&self.phone),
            "mobile_tel" => tel(&self.mobile),
            _ => return Err(()),
        };
        Ok(value.filter(|v| !v.trim().is_empty()))
    }

    fn spans(&self) -> Option<Vec<crate::opening::Span>> {
        crate::opening::parse(self.open.as_deref()?)
    }

    /// `key` or `key|fallback`: the value, or the fallback (empty for a bare
    /// key) when the value is missing or blank. `None` for an unknown key.
    fn value(&self, inner: &str) -> Option<String> {
        let (key, fallback) = inner.split_once('|').unwrap_or((inner, ""));
        let value = self.get(key).ok()?;
        Some(value.unwrap_or_else(|| fallback.to_owned()))
    }

    /// `s` is exactly `{{key?}}` for a known key with no value: the member
    /// that holds it is taken out.
    fn drops(&self, s: &str) -> bool {
        s.strip_prefix("{{")
            .and_then(|r| r.strip_suffix("?}}"))
            .is_some_and(|key| self.get(key) == Ok(None))
    }

    /// `{{key?}}` with a value reads as `{{key}}`.
    fn optional<'a>(&self, inner: &'a str) -> &'a str {
        match inner.strip_suffix('?') {
            Some(key) if self.get(key).is_ok() => key,
            _ => inner,
        }
    }

    /// One pass over `s`: each known placeholder becomes its value, which is
    /// copied out and never scanned again.
    fn fill_str(&self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(i) = rest.find("{{") {
            out.push_str(&rest[..i]);
            let after = &rest[i + 2..];
            match after
                .find("}}")
                .and_then(|j| Some((j, self.value(self.optional(&after[..j]))?)))
            {
                Some((j, value)) => {
                    out.push_str(&value);
                    rest = &after[j + 2..];
                }
                None => {
                    out.push_str("{{");
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    fn fill_value(&self, v: &mut Value) {
        match v {
            Value::String(s) if s.contains("{{") => *s = self.fill_str(s),
            Value::Array(a) => {
                // A link with nowhere to go is no link: an item whose
                // `href` is a missing `{{key?}}` goes as a whole.
                a.retain(|x| !x["href"].as_str().is_some_and(|s| self.drops(s)));
                a.iter_mut().for_each(|x| self.fill_value(x));
            }
            Value::Object(o) => {
                o.retain(|_, x| !matches!(x, Value::String(s) if self.drops(s)));
                o.values_mut().for_each(|x| self.fill_value(x));
            }
            _ => {}
        }
    }
}

/// Takes the pack's sample booking hours out, for a customer's site whose
/// hours nobody gave: a visitor must not book a time the pack made up.
/// Returns whether it had any.
pub fn without_sample_hours(pack: &mut Pack) -> bool {
    let before = pack.seed.len();
    pack.seed.retain(|row| row.type_ != "availability_rule");
    pack.seed.len() != before
}

/// Gives the pack's booking setup the business's own people and hours from
/// `vars`, and returns a line for each thing the person delivering should
/// know. Refused, with nothing written, when a name is for a provider the
/// pack does not have.
pub fn arrange(pack: &mut Pack, vars: &PackVars) -> anyhow::Result<Vec<String>> {
    let mut notes = Vec::new();
    let named = vars
        .providers
        .iter()
        .any(|p| p.as_deref().is_some_and(|name| !name.trim().is_empty()));
    let spans = vars.spans();
    let keys: Vec<String> = pack
        .seed
        .iter()
        .filter(|r| r.type_ == "provider")
        .map(|r| r.key.clone())
        .collect();
    if keys.is_empty() {
        if named || spans.is_some() {
            notes.push("this pack has no booking: open and provider_N are not used".into());
        }
        return Ok(notes);
    }
    if named {
        let past = vars.providers.iter().skip(keys.len()).any(|p| p.is_some());
        anyhow::ensure!(!past, "the pack has only {} providers", keys.len());
        let mut left_out = Vec::new();
        let mut names = vars.providers.iter();
        for row in pack.seed.iter_mut().filter(|r| r.type_ == "provider") {
            match names.next().and_then(Option::as_deref).map(str::trim) {
                Some(name) if !name.is_empty() => row.data["name"] = json!(name),
                _ => left_out.push(row.key.clone()),
            }
        }
        remove_providers(pack, &left_out, &mut notes);
    }
    if let Some(spans) = spans {
        pack.seed.retain(|r| r.type_ != "availability_rule");
        let providers: Vec<String> = pack
            .seed
            .iter()
            .filter(|r| r.type_ == "provider")
            .map(|r| r.key.clone())
            .collect();
        for provider in providers {
            for s in &spans {
                let day = crate::opening::DAYS[s.day];
                let (start, end) = (crate::opening::clock(s.start), crate::opening::clock(s.end));
                pack.seed.push(SeedRow {
                    type_: "availability_rule".into(),
                    key: format!("{provider}-{day}-{}", start.replace(':', "")),
                    data: json!({"provider": format!("@{provider}"), "weekday": day,
                                 "start": start, "end": end}),
                    new_site_only: false,
                });
            }
        }
    }
    Ok(notes)
}

/// Takes out these providers with what points at them, and then each service
/// that nobody left offers, saying which by name.
fn remove_providers(pack: &mut Pack, gone: &[String], notes: &mut Vec<String>) {
    let refs: Vec<String> = gone.iter().map(|k| format!("@{k}")).collect();
    let of_gone = |r: &SeedRow| {
        r.data["provider"]
            .as_str()
            .is_some_and(|p| refs.iter().any(|g| g == p))
    };
    let offered = |rows: &[SeedRow]| -> std::collections::BTreeSet<String> {
        rows.iter()
            .filter(|r| r.type_ == "provider_service")
            .filter_map(|r| r.data["service"].as_str().map(str::to_owned))
            .collect()
    };
    let before = offered(&pack.seed);
    pack.seed
        .retain(|r| !(r.type_ == "provider" && gone.contains(&r.key)) && !of_gone(r));
    let after = offered(&pack.seed);
    pack.seed.retain(|r| {
        let at = format!("@{}", r.key);
        let orphan = r.type_ == "service" && before.contains(&at) && !after.contains(&at);
        if orphan {
            notes.push(format!(
                "{}: nobody offers it, left out of booking; a page may still name it",
                r.data["name"].as_str().unwrap_or(&r.key)
            ));
        }
        !orphan
    });
}

/// A line for each string of the site that still says it is a sample, with
/// where it is, for the person who delivers the site.
pub async fn sample_strings(state: &AppState) -> anyhow::Result<Vec<String>> {
    fn walk(v: &Value, at: &str, out: &mut Vec<String>) {
        match v {
            // A long text is shown by the lines that hold the mark.
            Value::String(s) => out.extend(
                s.lines()
                    .filter(|line| crate::sample_text::is_sample_text(line))
                    .map(|line| format!("  {at}: {}", line.trim())),
            ),
            Value::Array(a) => a.iter().for_each(|x| walk(x, at, out)),
            Value::Object(o) => o.values().for_each(|x| walk(x, at, out)),
            _ => {}
        }
    }
    // The site's own tables, then the rows the booking and shop modules give
    // for theirs (a build without a module gives none), in this order.
    let mut rows: Vec<(&str, String)> = Vec::new();
    for (table, what) in [("site_page", "page"), ("site_post", "post")] {
        let there: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?)",
        )
        .bind(table)
        .fetch_one(&state.pool)
        .await?;
        if !there {
            continue;
        }
        let own: Vec<String> =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT data FROM {table}")))
                .fetch_all(&state.pool)
                .await?;
        rows.extend(own.into_iter().map(|data| (what, data)));
    }
    rows.extend(crate::booking_facts::sample_rows(&state.pool).await?);
    rows.extend(crate::shop_facts::sample_rows(&state.pool).await?);
    let mut out = Vec::new();
    for (what, row) in rows {
        let data: Value = serde_json::from_str(&row)?;
        let name = ["slug", "name", "title"]
            .iter()
            .find_map(|k| data[*k].as_str())
            .unwrap_or("");
        walk(&data, &format!("{what} {name}"), &mut out);
    }
    let groups: Vec<(String, String)> =
        sqlx::query_as(r#"SELECT "group", value FROM settings ORDER BY "group""#)
            .fetch_all(&state.pool)
            .await?;
    for (group, value) in groups {
        walk(
            &serde_json::from_str(&value)?,
            &format!("settings {group}"),
            &mut out,
        );
    }
    Ok(out)
}

/// The pack with every string filled from `vars` (see the module notes).
pub fn fill(pack: &Pack, vars: &PackVars) -> anyhow::Result<Pack> {
    let mut v = serde_json::to_value(pack)?;
    vars.fill_value(&mut v);
    if vars.owner_mobile.is_some() {
        print_the_number_once(&mut v);
    }
    let mut filled: Pack = serde_json::from_value(v).context("filling pack vars")?;
    filled.dir.clone_from(&pack.dir);
    Ok(filled)
}

/// A contact block with the shop's number in both places shows it once.
fn print_the_number_once(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(print_the_number_once),
        Value::Object(o) => {
            if o.get("phone").is_some_and(|p| Some(p) == o.get("mobile")) {
                o.remove("mobile");
            }
            o.values_mut().for_each(print_the_number_once);
        }
        _ => {}
    }
}

/// Tells a new customer site to send its requests to the owner's mobile, the
/// number the setup link goes to: whoever holds it can already open the whole
/// site. Only while the alerts were never saved, so a number the owner set is
/// kept. Returns the line for the person delivering, with the middle digits
/// hidden; nothing when nothing was set.
pub async fn owner_alerts(state: &AppState, vars: &PackVars) -> anyhow::Result<Option<String>> {
    let owner = vars.owner_mobile.as_deref().or(vars.mobile.as_deref());
    let Some(mobile) = owner.map(str::trim) else {
        return Ok(None);
    };
    let settings = NotifySettings {
        bale_chat_id: None,
        sms_phone: Some(mobile.to_owned()),
    };
    let (_, version) = state
        .settings
        .get(NotifySettings::GROUP)
        .await
        .map_err(|e| anyhow!("reading alert settings: {e}"))?;
    // A number that takes no SMS (a landline given as the mobile) is left.
    if version != 0 || settings.check_in(state.config.country).is_err() {
        return Ok(None);
    }
    let ctx = system_ctx(state);
    let input = json!({"group": NotifySettings::GROUP, "value": settings, "version": 0});
    run(state, &ctx, "settings.update", input).await?;
    let n: Vec<char> = mobile.chars().collect();
    let shown = format!(
        "{}...{}",
        n[..4].iter().collect::<String>(),
        n[n.len() - 3..].iter().collect::<String>()
    );
    Ok(Some(if state.config.sms.is_empty() {
        format!("requests will be told to {shown} once SMS is connected")
    } else {
        format!("requests are told to {shown}")
    }))
}

/// What a dry run shows of the filled text: `  <kind> <slug>: <text>` for
/// each string of a page, a post or the `site`, `chrome` and `brain`
/// settings that held a placeholder, filled from `vars`. A member taken out
/// for a missing `{{key?}}` is not listed.
pub fn preview(pack: &Pack, vars: &PackVars) -> anyhow::Result<Vec<String>> {
    fn walk(vars: &PackVars, v: &Value, head: &str, out: &mut Vec<String>) {
        match v {
            Value::String(s) if s.contains("{{") && !vars.drops(s) => {
                let filled = vars.fill_str(s);
                if filled != *s {
                    out.push(format!("  {head}: {filled}"));
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(vars, x, head, out)),
            Value::Object(o) => o.values().for_each(|x| walk(vars, x, head, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for page in &pack.pages {
        let head = format!("page {}", page.slug);
        walk(vars, &serde_json::to_value(page)?, &head, &mut out);
    }
    for post in &pack.posts {
        let head = format!("post {}", post.slug);
        walk(vars, &serde_json::to_value(post)?, &head, &mut out);
    }
    for (head, value) in [
        ("site site", serde_json::to_value(&pack.site)?),
        ("chrome chrome", serde_json::to_value(&pack.chrome)?),
        ("phone phone", serde_json::to_value(&pack.phone)?),
        ("brain brain", serde_json::to_value(&pack.brain)?),
    ] {
        walk(vars, &value, head, &mut out);
    }
    Ok(out)
}

/// The site settings a pack seeds: its own `site`, or, for a pack without
/// one (the professional pack), just the name from a non-blank
/// `business_name` (#336). That is the demo path (`--vars` from the job
/// runner), so a demo's header carries the business name; a plain apply
/// without vars leaves the name for the owner's first-run checklist, where
/// a pack's name counts as a sample to review either way (#365).
fn site_settings(pack: &Pack, vars: &PackVars) -> Option<SiteSettings> {
    if let Some(site) = &pack.site {
        return Some(site.clone());
    }
    let name = vars.business_name.as_deref().map(str::trim)?;
    (!name.is_empty()).then(|| SiteSettings {
        name: name.to_owned(),
        ..SiteSettings::default()
    })
}

/// A pack that names a base language other than the site's is refused once
/// the site has pages or posts (ADR 0028): text saved earlier keeps the rule
/// of the old base, and seeding the pack's text under the old one would alter
/// it for good. A site with no content yet takes any base.
async fn check_base_language(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    let Some(want) = pack.languages.as_ref().map(|l| l.base) else {
        return Ok(());
    };
    let have = state.settings.base_lang().await?;
    if want == have {
        return Ok(());
    }
    let rows: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM site_page) + (SELECT COUNT(*) FROM site_post)",
    )
    .fetch_one(&state.pool)
    .await?;
    if rows > 0 {
        bail!(
            "the pack's base language is {} but this site's is {} and it already has content; \
             changing a site's base language is not supported",
            want.as_str(),
            have.as_str()
        );
    }
    Ok(())
}

/// A language of `posts_in` must be one of the site's extra languages, as the
/// site has them or as this pack sets them. Checked before any write.
async fn check_post_languages(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    if pack.posts_in.is_empty() {
        return Ok(());
    }
    let have: Languages = state.settings.get_typed().await.unwrap_or_default();
    for code in pack.posts_in.keys() {
        let lang = language_of(code)?;
        let on = have.enabled.contains(&lang)
            || pack
                .languages
                .as_ref()
                .is_some_and(|l| l.enabled.contains(&lang));
        if !on {
            bail!("the pack has posts in {code}, which is not one of this site's extra languages");
        }
    }
    Ok(())
}

/// The language a `posts_in` key names (`fa`, `ar` or `en`).
fn language_of(code: &str) -> anyhow::Result<karb_core::text::Lang> {
    serde_json::from_value(Value::String(code.to_owned()))
        .map_err(|_| anyhow!("posts_in: `{code}` is not a language (fa, ar or en)"))
}

/// Adds what the site lacks; with `dry_run`, writes nothing and reports
/// what would be added or kept. Returns one change per theme, page and post.
/// The pack is filled from `vars` first ([`fill`]).
pub async fn apply(
    state: &AppState,
    pack: &Pack,
    vars: &PackVars,
    dry_run: bool,
) -> anyhow::Result<Vec<PackChange>> {
    anyhow::ensure!(
        !pack.demo_only,
        "pack `{}` is a demonstration: apply it with --demo",
        pack.id
    );
    let pack = &fill(pack, vars)?;
    check_modules(state, pack)?;
    let fresh = is_fresh(state).await?;
    check_form_targets(state, pack, fresh)?;
    check_media(pack)?;
    check_seed(state, pack, fresh)?;
    crate::pack_demo::check_imports(state, pack)?;
    check_base_language(state, pack).await?;
    check_post_languages(state, pack).await?;
    let ctx = seeder(state, pack);
    let pieces = check_compositions(state, &ctx, pack).await?;
    let mut out = Vec::new();
    let mut media = Media {
        dir: pack.dir.as_deref(),
        urls: BTreeMap::new(),
    };

    // First: the checks above and the seed below assume the pack's modules.
    switch_modules(
        state,
        &ctx,
        pack.modules.as_deref(),
        fresh,
        dry_run,
        &mut out,
    )
    .await?;

    if let Some(languages) = &pack.languages {
        let group = Languages::GROUP;
        let (_, version) = state
            .settings
            .get(group)
            .await
            .map_err(|e| anyhow!("reading languages settings: {e}"))?;
        if version == 0 {
            if !dry_run {
                let input = json!({"group": group, "value": languages, "version": 0});
                run(state, &ctx, "settings.update", input).await?;
            }
            out.push(PackChange::Added {
                kind: "languages".into(),
                slug: group.into(),
            });
        } else {
            out.push(PackChange::Kept {
                kind: "languages".into(),
                slug: group.into(),
            });
        }
    }

    let group = ThemeSettings::GROUP;
    let (_, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow!("reading theme settings: {e}"))?;
    let theme = group.to_owned();
    if version == 0 {
        if !dry_run {
            let input = json!({"group": group, "value": pack.theme, "version": 0});
            run(state, &ctx, "settings.update", input).await?;
        }
        out.push(PackChange::Added {
            kind: "theme".into(),
            slug: theme,
        });
    } else {
        out.push(PackChange::Kept {
            kind: "theme".into(),
            slug: theme,
        });
    }

    let groups = [
        (
            "site",
            SiteSettings::GROUP,
            site_settings(pack, vars).as_ref().map(serde_json::to_value),
        ),
        (
            "brain",
            Brain::GROUP,
            pack.brain.as_ref().map(serde_json::to_value),
        ),
        (
            "chrome",
            ChromeSettings::GROUP,
            pack.chrome.as_ref().map(serde_json::to_value),
        ),
        (
            "phone",
            crate::phone_ui::PhoneSettings::GROUP,
            pack.phone.as_ref().map(serde_json::to_value),
        ),
    ];
    for (kind, group, value) in groups {
        let Some(mut value) = value.transpose()? else {
            continue;
        };
        let (_, version) = state
            .settings
            .get(group)
            .await
            .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
        // The phone settings change how a header looks, so a site at work
        // keeps its own even when it never saved them.
        if version == 0 && (fresh || kind != "phone") {
            let schema = settings_schema(state, group);
            media
                .resolve(state, &ctx, &mut value, schema.as_ref(), dry_run, &mut out)
                .await?;
            if !dry_run {
                let input = json!({"group": group, "value": value, "version": 0});
                run(state, &ctx, "settings.update", input).await?;
            }
            out.push(PackChange::Added {
                kind: kind.into(),
                slug: group.into(),
            });
        } else {
            out.push(PackChange::Kept {
                kind: kind.into(),
                slug: group.into(),
            });
        }
    }

    if let Some(on) = pack.layout {
        let (_, version) = state
            .settings
            .get("layout")
            .await
            .map_err(|e| anyhow!("reading layout settings: {e}"))?;
        let kind = "layout".to_owned();
        if version == 0 {
            if !dry_run {
                let input = json!({"group": "layout", "value": {"enabled": on}, "version": 0});
                run(state, &ctx, "settings.update", input).await?;
            }
            out.push(PackChange::Added {
                kind,
                slug: "layout".into(),
            });
        } else {
            out.push(PackChange::Kept {
                kind,
                slug: "layout".into(),
            });
        }
    }

    if !pieces.is_empty() {
        let mut tx = karb_core::db::begin_write_in(&state.pool).await?;
        let done = karb_core::site::library::install_batch(&mut tx, &ctx, &pieces, !dry_run)
            .await
            .map_err(|e| pieces_error(&pieces, e))?;
        tx.commit().await?;
        karb_core::site::library::sync(&mut *state.pool.acquire().await?).await?;
        for (t, v, added) in done {
            let (kind, slug) = ("piece".to_owned(), format!("{t}@{v}"));
            out.push(match added {
                true => PackChange::Added { kind, slug },
                false => PackChange::Kept { kind, slug },
            });
        }
    }

    for page in &pack.pages {
        let change = if slug_exists(state, "site_page", &page.slug).await? {
            PackChange::Kept {
                kind: "page".into(),
                slug: page.slug.clone(),
            }
        } else {
            let mut data = serde_json::to_value(page)?;
            media
                .resolve(state, &ctx, &mut data, None, dry_run, &mut out)
                .await?;
            if !dry_run {
                run(state, &ctx, "page.create", json!({ "data": data })).await?;
            }
            PackChange::Added {
                kind: "page".into(),
                slug: page.slug.clone(),
            }
        };
        out.push(change);
    }

    // Base-language posts, then the posts written in an extra language (saved
    // with that language, so they are listed only under it).
    let mut in_language = vec![];
    for (code, posts) in &pack.posts_in {
        let lang = language_of(code)?;
        in_language.extend(posts.iter().map(move |p| (Some(lang), p)));
    }
    for (lang, post) in pack.posts.iter().map(|p| (None, p)).chain(in_language) {
        let ctx = Ctx {
            lang,
            ..ctx.clone()
        };
        let change = if slug_exists(state, "site_post", &post.slug).await? {
            PackChange::Kept {
                kind: "post".into(),
                slug: post.slug.clone(),
            }
        } else {
            let mut post = post.clone();
            // A published post without a date is dated when it is seeded.
            if post.published && post.published_at.is_none() {
                post.published_at = Some(to_db(state.clock.now()));
            }
            let mut data = serde_json::to_value(&post)?;
            media
                .resolve(state, &ctx, &mut data, None, dry_run, &mut out)
                .await?;
            if !dry_run {
                run(state, &ctx, "post.create", json!({ "data": data })).await?;
            }
            PackChange::Added {
                kind: "post".into(),
                slug: post.slug.clone(),
            }
        };
        out.push(change);
    }

    for plan in &pack.plans {
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plan WHERE slug = ?")
            .bind(&plan.slug)
            .fetch_one(&state.pool)
            .await?;
        let change = if exists > 0 {
            PackChange::Kept {
                kind: "plan".into(),
                slug: plan.slug.clone(),
            }
        } else {
            if !dry_run {
                let mut input = serde_json::to_value(plan)?;
                input["active"] = json!(false);
                run(state, &ctx, "plans.save", input).await?;
            }
            PackChange::Added {
                kind: "plan".into(),
                slug: plan.slug.clone(),
            }
        };
        out.push(change);
    }

    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    // Keys whose row the owner deleted: not re-made, nor what refers to them.
    let mut gone: BTreeSet<String> = BTreeSet::new();
    // Asked before the first row is made.
    let new_site = pack.seed.iter().any(|r| r.new_site_only) && is_new_site(state, pack).await?;
    for row in &pack.seed {
        let def = state
            .modules
            .entity(&row.type_)
            .ok_or_else(|| anyhow!("seed `{}`: unknown entity type", row.key))?;
        let slug = format!("{} {}", row.type_, row.key);
        let kept = PackChange::Kept {
            kind: "seed".into(),
            slug: slug.clone(),
        };
        // Added by a later apply, once the module is unlocked.
        if locked(state, &def.module) {
            gone.insert(row.key.clone());
            out.push(PackChange::Kept {
                kind: "seed".into(),
                slug: format!("{slug} (not added: {} is not unlocked)", def.module),
            });
            continue;
        }
        if seed_keys_in(&row.data).iter().any(|k| gone.contains(*k)) {
            gone.insert(row.key.clone());
            out.push(kept);
            continue;
        }
        if let Some(id) = ledger_get(state, &pack.id, &row.key).await? {
            if row_exists(state, &def.table, &id).await? {
                ids.insert(row.key.clone(), id);
            } else {
                gone.insert(row.key.clone());
            }
            out.push(kept);
            continue;
        }
        if row.new_site_only && !new_site {
            out.push(kept);
            continue;
        }
        let mut data = row.data.clone();
        resolve_keys(&mut data, &ids, &row.key)?;
        media
            .resolve(state, &ctx, &mut data, Some(&def.schema), dry_run, &mut out)
            .await?;
        let (id, change) = match find_seeded(state, &def.table, &data).await? {
            Some(id) => {
                if !dry_run {
                    ledger_put(state, &pack.id, &row.key, &row.type_, &id).await?;
                }
                (id, "=")
            }
            None if dry_run => (format!("@new:{}", row.key), "+"),
            None => {
                let name = format!("{}.create", row.type_);
                let made = state
                    .commands
                    .run(&ctx, &name, json!({ "data": data }))
                    .await
                    .map_err(|e| anyhow!("{name} (seed `{}`): {e}", row.key))?;
                let id = made["id"]
                    .as_str()
                    .ok_or_else(|| anyhow!("{name} returned no id"))?
                    .to_owned();
                ledger_put(state, &pack.id, &row.key, &row.type_, &id).await?;
                (id, "+")
            }
        };
        ids.insert(row.key.clone(), id);
        out.push(if change == "+" {
            PackChange::Added {
                kind: "seed".into(),
                slug,
            }
        } else {
            kept
        });
    }
    crate::pack_demo::apply_imports(state, pack, dry_run, &mut out).await?;
    Ok(out)
}

/// Whether this pack has never seeded the site and none of the types it seeds
/// holds a row.
async fn is_new_site(state: &AppState, pack: &Pack) -> anyhow::Result<bool> {
    let seeded: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pack_seed WHERE pack_id = ?")
        .bind(&pack.id)
        .fetch_one(&state.pool)
        .await?;
    if seeded > 0 {
        return Ok(false);
    }
    let tables: BTreeSet<String> = pack
        .seed
        .iter()
        .filter_map(|r| state.modules.entity(&r.type_))
        .map(|def| def.table.clone())
        .collect();
    for table in tables {
        // `table` comes from the module registry, never from the pack.
        let sql = format!("SELECT COUNT(*) FROM {table}");
        // A module the pack is only about to switch on has no rows yet.
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE name = ?")
            .bind(&table)
            .fetch_one(&state.pool)
            .await?;
        if exists == 0 {
            continue;
        }
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&state.pool)
            .await?;
        if n > 0 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The `@key` names a seed row's data refers to.
pub(crate) fn seed_keys_in(v: &Value) -> Vec<&str> {
    match v {
        Value::String(s) => s.strip_prefix('@').into_iter().collect(),
        Value::Array(a) => a.iter().flat_map(seed_keys_in).collect(),
        Value::Object(o) => o.values().flat_map(seed_keys_in).collect(),
        _ => Vec::new(),
    }
}

/// The row a pack's seed key made or found earlier (`pack_seed`).
pub(crate) async fn ledger_get(
    state: &AppState,
    pack: &str,
    key: &str,
) -> anyhow::Result<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT entity_id FROM pack_seed WHERE pack_id = ? AND key = ?")
            .bind(pack)
            .bind(key)
            .fetch_optional(&state.pool)
            .await?,
    )
}

pub(crate) async fn ledger_put(
    state: &AppState,
    pack: &str,
    key: &str,
    type_: &str,
    id: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO pack_seed (pack_id, key, entity_type, entity_id) VALUES (?, ?, ?, ?)",
    )
    .bind(pack)
    .bind(key)
    .bind(type_)
    .bind(id)
    .execute(&state.pool)
    .await?;
    Ok(())
}

pub(crate) async fn row_exists(state: &AppState, table: &str, id: &str) -> anyhow::Result<bool> {
    // `table` comes from the module registry, never from the pack.
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE id = ?");
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    Ok(n > 0)
}

/// Every seed row names a known entity type of an enabled module, keys are
/// unique, and each `@key` names an earlier row. Checked before any write.
/// The pack's pieces, read and checked as one batch against the library
/// (`library::install_batch` without writing); the error names each piece.
async fn check_compositions(
    state: &AppState,
    ctx: &Ctx,
    pack: &Pack,
) -> anyhow::Result<Vec<karb_core::site::composition::PieceDef>> {
    let mut pieces = vec![];
    for (i, v) in pack.compositions.iter().enumerate() {
        let p = serde_json::from_value(v.clone())
            .map_err(|e| anyhow!("pack piece {i} ({}): {e}", v["type"]))?;
        pieces.push(p);
    }
    if !pieces.is_empty() {
        let mut conn = state.pool.acquire().await?;
        karb_core::site::library::install_batch(&mut conn, ctx, &pieces, false)
            .await
            .map_err(|e| pieces_error(&pieces, e))?;
    }
    Ok(pieces)
}

/// A refusal of a pack's pieces, naming each piece and pointer.
fn pieces_error(
    pieces: &[karb_core::site::composition::PieceDef],
    e: karb_core::command::CommandError,
) -> anyhow::Error {
    let karb_core::command::CommandError::Invalid(f) = e else {
        return anyhow!("pack pieces: {e}");
    };
    let lines: Vec<String> = f
        .codes
        .iter()
        .map(|(ptr, code)| {
            let rest = ptr.strip_prefix("/compositions/").unwrap_or(ptr);
            let (i, at) = rest.split_once('/').unwrap_or((rest, ""));
            let name = i.parse::<usize>().ok().and_then(|i| pieces.get(i));
            let name = name.map_or("?".to_owned(), |p| format!("{}@{}", p.type_, p.version));
            format!("piece {name}: /{at} {code}")
        })
        .collect();
    anyhow!("pack pieces refused: {}", lines.join("; "))
}

fn check_seed(state: &AppState, pack: &Pack, fresh: bool) -> anyhow::Result<()> {
    let mut seen = BTreeSet::new();
    for row in &pack.seed {
        let def = state.modules.entity(&row.type_).ok_or_else(|| {
            anyhow!(
                "pack needs module: no module of this build has entity type `{}` (seed `{}`)",
                row.type_,
                row.key
            )
        })?;
        if !will_enable(state, pack, fresh, &def.module) {
            return Err(anyhow!("pack needs module {}", def.module));
        }
        if def.retention_days.is_some() || !def.intake_fields.is_empty() {
            return Err(anyhow!("pack may not seed personal data: {}", row.type_));
        }
        if !row.data.is_object() {
            return Err(anyhow!("seed `{}`: data must be an object", row.key));
        }
        if !seen.insert(row.key.as_str()) {
            return Err(anyhow!("seed key `{}` is used twice", row.key));
        }
        let known: BTreeMap<String, String> = pack
            .seed
            .iter()
            .take_while(|r| r.key != row.key)
            .map(|r| (r.key.clone(), String::new()))
            .collect();
        resolve_keys(&mut row.data.clone(), &known, &row.key)?;
    }
    Ok(())
}

/// Replaces each string that is exactly `@<key>` with that key's id.
pub(crate) fn resolve_keys(
    v: &mut Value,
    ids: &BTreeMap<String, String>,
    row: &str,
) -> anyhow::Result<()> {
    match v {
        Value::String(s) => {
            if let Some(key) = s.strip_prefix('@') {
                let id = ids
                    .get(key)
                    .ok_or_else(|| anyhow!("seed `{row}`: `@{key}` names no earlier seed row"))?;
                *s = id.clone();
            }
        }
        Value::Array(a) => {
            for x in a {
                resolve_keys(x, ids, row)?;
            }
        }
        Value::Object(o) => {
            for x in o.values_mut() {
                resolve_keys(x, ids, row)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The id of a row of `table` whose data equals `want` on every key of
/// `want` (a `null` equals a missing field).
async fn find_seeded(
    state: &AppState,
    table: &str,
    want: &Value,
) -> anyhow::Result<Option<String>> {
    let Some(want) = want.as_object() else {
        return Ok(None);
    };
    // `table` comes from the module registry, never from the pack.
    let sql = format!("SELECT id, data FROM {table} ORDER BY created_at, id");
    let rows: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(&state.pool)
        .await?;
    for (id, data) in rows {
        let have: Value = serde_json::from_str(&data)?;
        let same = want
            .iter()
            .all(|(k, v)| have.get(k).unwrap_or(&Value::Null) == v);
        if same {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// A pack from a directory holding `pack.json`, or from that file itself.
pub fn from_path(path: &Path) -> anyhow::Result<Pack> {
    let file = if path.is_dir() {
        path.join("pack.json")
    } else {
        path.to_path_buf()
    };
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    refuse_unread_style(&text).with_context(|| format!("checking {}", file.display()))?;
    let text = crate::brand::current().fill(&text, "fa");
    let mut pack: Pack =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
    pack.dir = file.parent().map(Path::to_path_buf);
    Ok(pack)
}

/// Refuses a pack whose pages hold a style key this version cannot read
/// (#670 package 1), before anything is written: a pack is authored, so an
/// unknown style word is named with its place, as an unknown block type is.
fn refuse_unread_style(text: &str) -> anyhow::Result<()> {
    let Ok(pack) = serde_json::from_str::<serde_json::Value>(text) else {
        return Ok(()); // Not JSON: the typed read below says why.
    };
    let mut bad = vec![];
    for (i, page) in pack["pages"].as_array().into_iter().flatten().enumerate() {
        for (at, code) in karb_core::site::node::style_problems(&page["doc"]) {
            let slug = page["slug"].as_str().unwrap_or("");
            bad.push(format!("page {slug}: /pages/{i}{at}: {code}"));
        }
    }
    anyhow::ensure!(
        bad.is_empty(),
        "the pack names a style this version does not have; nothing was written:\n{}",
        bad.join("\n")
    );
    let new: Vec<String> = karb_core::site::node::refuse_place_writes(&pack, &[])
        .into_iter()
        .map(|(at, code)| format!("{at}: {code}"))
        .collect();
    anyhow::ensure!(
        new.is_empty(),
        "span, span_rows and stay are only read in this release, so a pack cannot add them; \
         nothing was written:\n{}",
        new.join("\n")
    );
    Ok(())
}

/// Loads a pack for the CLI: a built-in name, or else a path to a directory
/// with a `pack.json` (or the file itself). A miss lists the built-in names.
pub fn load(name_or_path: &str) -> anyhow::Result<Pack> {
    if let Some(pack) = by_name(name_or_path) {
        return Ok(pack);
    }
    let path = Path::new(name_or_path);
    if path.exists() {
        return from_path(path);
    }
    anyhow::bail!(
        "unknown pack {name_or_path:?}: not a built-in pack ({}) and no such directory",
        names().join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_optional_member_is_taken_out_when_its_value_is_missing() {
        let doc = json!({"props": {"map_href": "{{map_link?}}", "note": "{{city?}}", "x": "{{other?}}"},
            "list": ["{{map_link?}}"], "tel": "tel:{{phone_tel|+980}}"});
        let mut none = doc.clone();
        PackVars::default().fill_value(&mut none);
        // An unknown key and a list item are left as they are.
        assert_eq!(
            none,
            json!({"props": {"x": "{{other?}}"}, "list": [""], "tel": "tel:+980"})
        );
        let mut some = doc;
        PackVars {
            city: Some("شیراز".into()),
            map_link: Some("https://example.org/m".into()),
            phone: Some("+98 71-3234".into()),
            ..Default::default()
        }
        .fill_value(&mut some);
        assert_eq!(
            some,
            json!({"props": {"map_href": "https://example.org/m", "note": "شیراز", "x": "{{other?}}"},
                "list": ["https://example.org/m"], "tel": "tel:+98713234"})
        );
    }

    #[test]
    fn a_direction_changes_the_theme_and_the_named_variants_only() {
        let pack: Pack = serde_json::from_value(json!({
            "id": "t", "version": 1,
            "theme": {"preset": "custom", "primary": "#0F766E", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
            "pages": [{"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [{"blocks": [
                {"id": "h", "type": "hero", "variant": "split", "props": {"title": "سلام"}},
                {"id": "c", "type": "cards", "props": {"items": [{"title": "یک"}]}}
            ]}]}}],
            "posts": [],
            "directions": [{"id": "quiet", "label": "آرام", "theme": {"preset": "custom", "primary": "#1D4E89", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
                "variants": {"home": {"h": "plain"}}}]
        }))
        .unwrap();
        assert_eq!(
            directions(&pack)
                .iter()
                .map(|d| d.id.as_str())
                .collect::<Vec<_>>(),
            ["default", "quiet"]
        );
        // The pack as written, by no id and by `default`.
        for id in [None, Some("default")] {
            let same = directed(&pack, id).unwrap();
            assert_eq!(
                serde_json::to_value(&same).unwrap(),
                serde_json::to_value(&pack).unwrap()
            );
        }
        let quiet = serde_json::to_value(directed(&pack, Some("quiet")).unwrap()).unwrap();
        let before = serde_json::to_value(&pack).unwrap();
        assert_eq!(quiet["theme"]["primary"], "#1D4E89");
        assert_eq!(
            quiet["pages"][0]["doc"]["sections"][0]["blocks"][0]["variant"],
            "plain"
        );
        assert_eq!(
            quiet["pages"][0]["doc"]["sections"][0]["blocks"][1],
            before["pages"][0]["doc"]["sections"][0]["blocks"][1]
        );
        assert_eq!(
            quiet["pages"][0]["doc"]["sections"][0]["blocks"][0]["props"],
            before["pages"][0]["doc"]["sections"][0]["blocks"][0]["props"]
        );

        let err = directed(&pack, Some("loud")).unwrap_err().to_string();
        assert!(err.contains("default, quiet"), "{err}");
        // A direction that names what the pack does not have is refused,
        // whichever direction is asked for.
        for (variants, want) in [
            (json!({"about": {"h": "plain"}}), "no page"),
            (json!({"home": {"x": "plain"}}), "no block"),
        ] {
            let mut v = serde_json::to_value(&pack).unwrap();
            v["directions"][0]["variants"] = variants;
            let bad: Pack = serde_json::from_value(v).unwrap();
            let err = directed(&bad, Some("quiet")).unwrap_err().to_string();
            assert!(err.contains(want), "{err}");
        }
        for id in ["default", "Quiet", "q", "quiet"] {
            let mut v = serde_json::to_value(&pack).unwrap();
            let again = v["directions"][0].clone();
            v["directions"].as_array_mut().unwrap().push(again);
            v["directions"][1]["id"] = json!(id);
            let bad: Pack = serde_json::from_value(v).unwrap();
            assert!(directed(&bad, None).is_err(), "{id} was accepted");
        }
    }

    #[test]
    fn refs_whole_and_markdown_only() {
        assert_eq!(refs_in("media/a.jpg"), vec!["a.jpg"]);
        assert_eq!(
            refs_in("![x](media/a.jpg) [y](media/b-2.png)"),
            vec!["a.jpg", "b-2.png"]
        );
        assert!(refs_in("see media/a.jpg in prose").is_empty());
        assert!(refs_in("media/../secret").is_empty(), "no path tricks");
        assert!(refs_in("media/.hidden").is_empty());
        assert!(refs_in("](media/../x)").is_empty());
    }

    #[test]
    fn fill_is_one_pass() {
        let vars = PackVars {
            business_name: Some("{{city}} $(x)".into()),
            city: Some("شیراز".into()),
            ..Default::default()
        };
        assert_eq!(
            vars.fill_str("{{business_name}}/{{city}}/{{other}}/{{"),
            "{{city}} $(x)/شیراز/{{other}}/{{"
        );
        assert_eq!(PackVars::default().fill_str("a{{city}}b"), "ab");
    }

    #[test]
    fn fill_falls_back_when_missing_or_blank() {
        let none = PackVars::default();
        assert_eq!(
            none.fill_str("{{business_name|دفتر}} در {{city|شهر شما}}"),
            "دفتر در شهر شما"
        );
        let blank = PackVars {
            business_name: Some("  ".into()),
            city: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(blank.fill_str("{{business_name|ما}}/{{city|x}}"), "ما/x");
        let given = PackVars {
            business_name: Some("تابان|{{city|y}}".into()),
            city: Some("شیراز".into()),
            ..Default::default()
        };
        assert_eq!(
            given.fill_str("{{business_name|ما}}/{{city|x}}/{{other|z}}"),
            "تابان|{{city|y}}/شیراز/{{other|z}}"
        );
    }

    #[test]
    fn a_file_id_field_gets_the_bare_id_and_other_fields_keep_the_address() {
        let schema = json!({
            "type": "object",
            "properties": {
                "logo": {"type": ["string", "null"], "pattern": "^[0-9A-Za-z-]{1,64}$", "x-widget": "image_file"},
                "share": {"type": "string", "x-widget": "image_file"},
                "photos": {"type": "array", "items": {"$ref": "#/$defs/Photo"}},
                "cover": {"anyOf": [{"$ref": "#/$defs/Photo"}, {"type": "null"}]},
                "body": {"type": "string"}
            },
            "$defs": {"Photo": {"type": "object", "properties": {
                "image": {"type": "string", "pattern": "^[0-9A-Za-z-]{1,64}$", "x-widget": "image_file"},
                "alt": {"type": "string"}
            }}}
        });
        let mut v = json!({
            "logo": "/media/01A",
            "share": "/media/01B",
            "photos": [{"image": "/media/01C", "alt": "/media/01C"}, {"image": "01D", "alt": ""}],
            "cover": {"image": "/media/01E", "alt": "x"},
            "body": "/media/01F",
            "unknown": "/media/01G"
        });
        file_ids(&mut v, &schema, &schema);
        assert_eq!(v["logo"], "01A");
        assert_eq!(
            v["share"], "/media/01B",
            "no pattern: the field holds an address"
        );
        assert_eq!(v["photos"][0]["image"], "01C");
        assert_eq!(v["photos"][0]["alt"], "/media/01C");
        assert_eq!(v["photos"][1]["image"], "01D", "an id is left as it is");
        assert_eq!(v["cover"]["image"], "01E");
        assert_eq!(v["body"], "/media/01F");
        assert_eq!(v["unknown"], "/media/01G");
    }

    #[test]
    fn rewrite_matches_whole_names_only() {
        let urls: BTreeMap<String, String> = [("a.jpg".to_owned(), "/media/1".to_owned())].into();
        let mut v = json!({"src": "media/a.jpg", "md": "![](media/a.jpg) ![](media/a.jpg.png)"});
        rewrite_refs(&mut v, &urls);
        assert_eq!(v["src"], "/media/1");
        assert_eq!(v["md"], "![](/media/1) ![](media/a.jpg.png)");
    }
}
