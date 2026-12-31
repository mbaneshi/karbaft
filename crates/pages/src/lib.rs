//! The page builder and the look of a site, a shared program: always built in,
//! with no switch and no price. It sees the kernel through `karb_core::sdk`
//! alone and depends on no module.

mod look;
pub mod settings;

use karb_core::sdk::{Module, ModuleBuilder};
use settings::header::HeaderSettings;
use settings::theme::ThemeGroup;

pub struct Pages;

impl Module for Pages {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.settings::<ThemeGroup>();
        m.settings::<HeaderSettings>();
        m.named_read(look::read());
    }
}
