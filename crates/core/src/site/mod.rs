//! The kernel's half of the site model: how a page is stored, what modules
//! declare for blocks, and `karb-tree`'s names. The pages, posts and pieces as
//! a module (`site`) are `karb-site`'s.

pub mod action;
pub mod page;
pub mod source;
pub use karb_tree::{blocks, composition, expand, layout, node, questions, translatable};

pub use karb_theme::settings as theme;

pub use blocks::{
    Accepts, BlockAsk, BlockData, BlockDef, Catalogue, Layout, ModuleBlock, Owner, Slot, Variant,
    accepts_of, acts_of, all_asks, all_blocks, asks_of, block_def, block_errors, builtin_blocks,
    catalogue_groups, install, is_container, module_block, module_block_catalogue,
    module_block_groups, props_valid, reads_of, remove_module_blocks, style_of, uninstall,
};
pub use node::{Node, Style};
pub use page::{Band, Block, Page, PageDoc, Section, Spacing, Surface};
