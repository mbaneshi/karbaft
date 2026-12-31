//! The public side of a site, a shared program: always built in, with no
//! switch and no price. It registers through a module's doors and sees the
//! kernel through `karb_core::sdk` alone; it depends on no module.

mod address;
mod hidden;
mod robots;
mod rss;
mod sitemap;
mod xml;

use address::address_of;
pub use address::url;
pub use rss::excerpt_of;
// The head of a page still stands in the server.
pub use xml::day;

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Public;

impl Module for Public {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(robots::Robots);
        m.address(rss::Rss);
        m.address(sitemap::Sitemap);
    }
}
