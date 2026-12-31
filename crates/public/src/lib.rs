//! The public side of a site, a shared program: always built in, with no
//! switch and no price. It registers through a module's doors and sees the
//! kernel through `karb_core::sdk` alone; it depends on no module.

mod address;
mod robots;

pub use address::url;

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Public;

impl Module for Public {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(robots::Robots);
    }
}
