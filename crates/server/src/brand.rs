//! The site's brand is `karb-brand`; the server says which site it is.

pub use karb_brand::*;
use karb_core::config::{Config, Lane};

/// Read the site's brand and keep it for the life of the process; call it
/// before anything names the product.
pub fn install_for(config: &Config) -> anyhow::Result<()> {
    let foreign = config.lane == Lane::Foreign;
    install(Brand::of_site(&config.data_dir, foreign)?)?;
    karb_modules::install_brand_name(current().in_texts("fa"));
    Ok(())
}
