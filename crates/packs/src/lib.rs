//! Packs and samples: what `karb pack` and `karb home` do to a site. The
//! `karb` binary keeps the commands and opens the site; this holds the work.
//! It never depends on the server: what it needs of an open site is [`Site`],
//! which the program hands over as a [`Host`].

use karb_core::clock::Clock;
use karb_core::command::Commands;
use karb_core::entity::EntityStore;
use karb_core::ids::IdGen;
use karb_core::module::ModuleRegistry;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::storage::Storage;
use karb_core::text::Lang;
use sqlx::SqlitePool;
use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

pub mod home;
mod home_links;
pub mod opening;
pub mod pack;
pub mod pack_demo;
pub mod pack_demo_remove;
pub mod recipe;
pub mod sample_site;
pub mod sample_text;

/// An open site, as far as packs need one.
#[derive(Clone)]
pub struct Site {
    pub pool: SqlitePool,
    /// Connections that cannot write.
    pub read_pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub registry: Arc<Registry>,
    pub modules: Arc<ModuleRegistry>,
    pub commands: Arc<Commands>,
    pub entities: EntityStore,
    pub storage: Storage,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
    pub data_dir: PathBuf,
    pub base_url: url::Url,
    /// The module a booking block needs.
    pub booking_module: &'static str,
    /// This site is the control room.
    pub control_room: bool,
}

/// The program that opened the site.
pub trait Host: Sync {
    fn site(&self) -> Site;
    /// The enabled languages a visitor can already read the site in.
    fn ready_languages(&self) -> impl Future<Output = Vec<Lang>> + Send;
    /// A settings group whose type the packs may not name (`brain`, `phone`):
    /// the value as that type writes it, or why it is none.
    fn shaped(&self, group: &str, value: serde_json::Value) -> anyhow::Result<serde_json::Value>;
    /// A language that was switched off after it had translations.
    fn retired(&self, lang: Lang) -> impl Future<Output = bool> + Send;
}

/// The language of a code, as the kernel spells it.
fn language(code: &str) -> Option<Lang> {
    serde_json::from_value(code.into()).ok()
}

static BRAND: OnceLock<String> = OnceLock::new();

/// Our own brand, which a site of the Iran lane shows by default.
const BUILT_IN: &str = include_str!("../../../brand/karbaft/brand.toml");

/// The name that shipped packs put where they say `{brand}`. The server calls
/// it once, when it reads the site's brand. Another name already in use is an
/// error: a pack was filled before the brand was read.
pub fn install_brand_name(name: &str) -> anyhow::Result<()> {
    let held = BRAND.get_or_init(|| name.to_owned());
    anyhow::ensure!(held == name, "a pack was read before the site's brand");
    Ok(())
}

fn fill_brand(text: &str) -> String {
    let name = BRAND.get_or_init(|| {
        let fa = |l: &str| Some(l.strip_prefix("fa = \"")?.strip_suffix('"')?.to_owned());
        let name = BUILT_IN.lines().find_map(fa);
        name.expect("the built-in brand has a Persian name")
    });
    text.replace("{brand}", name)
}
