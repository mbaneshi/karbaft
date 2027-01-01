//! The public side of a site, a shared program: always built in, with no
//! switch and no price. It registers through a module's doors and sees the
//! kernel through `karb_core::sdk` alone; it depends on no module.

mod address;
pub mod around;
mod blog;
pub mod chrome;
pub mod draw;
mod frame;
mod head;
mod hidden;
mod look;
pub mod notice;
mod page_head;
pub mod phone_bar;
mod post_fields;
pub mod render;
mod robots;
mod rss;
pub mod sample;
mod sitemap;
mod static_files;
mod switcher;
pub mod visitor;
mod whats_new;
mod xml;

use address::address_of;
pub use address::url;
pub use blog::{blog_html, home_html, post_html};
pub use frame::{Frame, Phone, frame};
pub use look::{Look, look};
pub use page_head::{PageHead, page_head, takes_head};
pub use post_fields::ready_fields;
pub use rss::excerpt_of;
pub use static_files::{STATIC_CACHE, ThemeFile, static_etag, theme_file};
pub use switcher::{About, Alt, Switcher, switcher};
pub use whats_new::Fills;

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Public {
    pub notes: Fills,
}

impl Module for Public {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(robots::Robots);
        m.address(rss::Rss);
        m.address(sitemap::Sitemap);
        m.address(whats_new::WhatsNew(self.notes));
    }
}
