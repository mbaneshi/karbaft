//! The site's brand (`karb-brand`), and what only the server can do with it:
//! read its config's two values and tell the modules and the packs the name.

pub use karb_brand::*;
use karb_core::config::{Config, Lane};

/// Read the site's brand and keep it for the life of the process. Call it
/// before anything names the product; a second call for the same brand is
/// fine.
pub fn install_for(config: &Config) -> anyhow::Result<()> {
    install(Brand::of_site(
        &config.data_dir,
        config.lane == Lane::Foreign,
    )?)?;
    karb_modules::install_brand_name(current().in_texts("fa"));
    karb_packs::install_brand_name(current().in_texts("fa"))
}

/// Where no site is open: our own brand, said aloud, so that a pack can be
/// read. A site that is opened after this must have the same brand.
pub fn install_own() -> anyhow::Result<()> {
    install(Brand::built_in())?;
    karb_packs::install_brand_name(current().in_texts("fa"))
}

/// A release note with our name in it; `None` under a brand of its own.
pub(crate) fn note(text: &str) -> Option<String> {
    let brand = current();
    brand.is_built_in().then(|| brand.fill(text, "fa"))
}
