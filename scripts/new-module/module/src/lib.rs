//! A made-up module with one record. It exists only for `scripts/new-module-check`.

use karb_core::sdk::{Entity, Module, ModuleBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The module's id.
pub const ID: &str = "toybox";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["title"], "x-icon" = "question", "x-description" = "یادداشت آزمایشی."))]
pub struct ToyNote {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
}

impl Entity for ToyNote {
    const TYPE: &'static str = "toy_note";
    const LABEL: &'static str = "یادداشت آزمایشی";
    const LABEL_PLURAL: &'static str = "یادداشت‌های آزمایشی";
    const TITLE_FIELD: &'static str = "title";
}

pub struct Toybox;

impl Module for Toybox {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<ToyNote>();
    }
}
