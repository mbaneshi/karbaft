//! Cad: mounts the built drawing editor at `/cad/` (ADR 0027). It declares no
//! entities; the app talks to the engine through the HTTP API.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

use karb_core::sdk::{AppMount, Module, ModuleBuilder};

pub struct Cad;

impl Module for Cad {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.app_mount(AppMount { prefix: "cad" });
    }
}
