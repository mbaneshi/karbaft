//! What a site stored, as a library beside the kernel: its pages, posts,
//! pieces and translations, and the changes an agent proposes to them with
//! their approval ([`changeset`]). The module `site` ([`SiteModule`]). How a
//! page is stored stays the kernel's (`karb_core::site::page`).
//!
//! Its SQL stands in `store/`. The tables `changeset` and `translation` are its
//! own to write (their migrations stay where they were, and the kernel's
//! retention still deletes old change sets). The records (`site_page`,
//! `site_post`, `site_composition`) are only read by SQL here, and written
//! through the kernel.

mod addresses;
pub mod change;
pub mod changeset;
mod changeset_op;
pub mod language;
pub mod library;
pub mod post;
pub mod posts_source;
mod reads;
mod store;
pub mod translation;
pub mod translation_view;

pub use post::Post;
pub use store::stored;

use karb_core::module::{Module, ModuleBuilder};
use karb_core::site::Page;

pub struct SiteModule;

impl Module for SiteModule {
    fn manifest(&self) -> &'static str {
        include_str!("module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Page>();
        m.entity::<Post>();
        m.entity::<library::Composition>();
        m.store_commands(change::commands);
        m.store_commands(library::commands);
        reads::register(m);
        addresses::register(m);
    }
}
