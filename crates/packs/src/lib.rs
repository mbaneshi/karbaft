//! Packs and samples: what `karb pack` and `karb home` do to a site. The
//! `karb` binary keeps the commands and opens the site; this holds the work.
//! It never depends on the server: what it needs of an open site is [`Site`],
//! which the program hands over as a [`Host`].

use anyhow::Context;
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

/// The name that shipped packs put where they say `{brand}`. The host says it
/// once, before it reads a pack; the same name again is fine, another one is
/// an error.
pub fn install_brand_name(name: &str) -> anyhow::Result<()> {
    let held = BRAND.get_or_init(|| name.to_owned());
    anyhow::ensure!(held == name, "the packs already have another brand's name");
    Ok(())
}

fn fill_brand(text: &str) -> anyhow::Result<String> {
    named(text, BRAND.get().map(String::as_str))
}

/// There is no name to fall back on: a pack read too early would put one
/// brand's name on another brand's site.
fn named(text: &str, brand: Option<&str>) -> anyhow::Result<String> {
    let name = brand.context("a pack was read before the site's brand")?;
    Ok(text.replace("{brand}", name))
}

/// A made-up brand for this crate's own tests.
#[cfg(test)]
pub(crate) fn test_brand() {
    install_brand_name("نامِ ساختگی").unwrap();
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pack_read_before_the_brand_is_an_error() {
        let early = super::named("از {brand}", None).unwrap_err();
        assert_eq!(early.to_string(), "a pack was read before the site's brand");
        assert_eq!(super::named("از {brand}", Some("الف")).unwrap(), "از الف");
        super::test_brand();
        super::test_brand();
        assert!(super::install_brand_name("نامی دیگر").is_err());
    }
}
