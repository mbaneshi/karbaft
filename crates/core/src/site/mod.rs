//! The site model: pages built from blocks, blog posts and theme tokens.
//! A kernel module (compile-time like any other) the public renderer reads.

pub mod action;
pub mod change;
pub mod chrome;
pub mod library;
pub mod page;
pub mod post;
mod reads;
pub mod source;
pub use karb_tree::{blocks, composition, expand, layout, node, translatable};

pub use karb_theme::settings as theme;

pub use blocks::{
    Accepts, BlockAsk, BlockData, BlockDef, Catalogue, Layout, ModuleBlock, Owner, Slot, Variant,
    accepts_of, acts_of, all_asks, all_blocks, asks_of, block_def, block_errors, builtin_blocks,
    catalogue_groups, install, is_container, module_block, module_block_catalogue,
    module_block_groups, props_valid, reads_of, remove_module_blocks, style_of, uninstall,
};
pub use chrome::ChromeSettings;
pub use node::{Node, Style};
pub use page::{Band, Block, Page, PageDoc, Section, Spacing, Surface};
pub use post::Post;

use crate::module::{Module, ModuleBuilder};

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
    }
}
