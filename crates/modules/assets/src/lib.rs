//! Assets: what is said about each stored file (title, alt text, tags,
//! source, licence, consent), so it can be found by what it is.
//!
//! The bytes are the kernel's; `object_id` is the only link. Uses the engine
//! only through `karb_core::sdk`. Spec:
//! `docs/superpowers/specs/2026-12-17-asset-library-slice1-design.md`.

pub mod commands;
pub mod normalise;
pub mod store;
pub mod types;

use karb_core::sdk::{Module, ModuleBuilder, SubscriptionDecl};
use std::time::Duration;
pub use types::Asset;

pub struct Assets;

impl Module for Assets {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Asset>();
        m.setup(store::SETUP);
        m.command_with(|db| commands::Ensure { db });
        m.command_with(|db| commands::Search { db });
        m.command_with(|db| commands::BulkUpdate { db });
        m.command_with(|db| commands::SetConsent { db });
        m.command_with(|db| commands::GetConsent { db });
        m.command_with(|db| commands::Get { db });
        m.command_with(|db| commands::Forget { db });
        for (name, event) in [
            ("assets.on_deleted", "storage.deleted"),
            ("assets.on_expired", "storage.expired"),
        ] {
            m.on(SubscriptionDecl {
                name,
                event,
                command: "assets.forget",
                delay: Duration::ZERO,
                perms: &["assets_asset:system"],
            });
        }
    }
}
