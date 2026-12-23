//! The site model: pages built from blocks, blog posts and theme tokens.
//! A kernel module (compile-time like any other) the public renderer reads.

pub mod action;
pub mod blocks;
pub mod change;
pub mod chrome;
pub mod composition;
pub mod expand;
pub mod footer;
pub mod layout;
pub mod library;
pub mod node;
pub mod page;
pub mod post;
pub mod source;
pub mod theme;
pub mod translatable;

pub use blocks::{
    Accepts, BlockData, BlockDef, Catalogue, Layout, ModuleBlock, Owner, Slot, Variant, accepts_of,
    acts_of, all_blocks, block_def, block_errors, builtin_blocks, catalogue_groups, install,
    is_container, module_block, module_block_catalogue, module_block_groups, props_valid, reads_of,
    remove_module_blocks, style_of, uninstall,
};
pub use chrome::ChromeSettings;
pub use footer::FooterSettings;
pub use node::{Node, Style};
pub use page::{Band, Block, Page, PageDoc, Section, Spacing, Surface};
pub use post::Post;

use crate::module::{Module, ModuleBuilder};

/// Slugs are `^[a-z0-9-]{1,60}$`.
pub(crate) fn slug_ok(slug: &str) -> bool {
    (1..=60).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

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
    }
}
