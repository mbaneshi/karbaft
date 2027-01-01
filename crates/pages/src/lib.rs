//! The page builder and the look of a site, a shared program: always built in,
//! with no switch and no price. It sees the kernel through `karb_core::sdk`
//! alone and depends on no module.

mod frame;
mod look;
pub mod settings;
mod verdict;

pub use verdict::theme_verdict;

use karb_core::sdk::{Module, ModuleBuilder};
use settings::chrome::ChromeSettings;
use settings::header::HeaderSettings;
use settings::phone::PhoneSettings;
use settings::site::SiteSettings;
use settings::theme::ThemeGroup;

pub struct Pages;

impl Module for Pages {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.settings::<SiteSettings>();
        m.settings::<ThemeGroup>();
        m.settings::<ChromeSettings>();
        m.settings::<PhoneSettings>();
        m.settings::<HeaderSettings>();
        m.named_read(look::read());
        m.named_read(frame::read());
    }
}
