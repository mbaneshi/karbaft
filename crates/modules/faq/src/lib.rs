//! Frequently asked questions: the module that proves the engine, a whole
//! content type declared with no change to kernel, server or dashboard.

use ground_core::entity::Entity;
use ground_core::module::{Module, ModuleBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FaqItem {
    #[schemars(
        length(min = 1, max = 300),
        extend("x-label" = "پرسش", "x-widget" = "text")
    )]
    pub question: String,
    #[schemars(extend("x-label" = "پاسخ", "x-widget" = "text"))]
    pub answer: String,
    #[schemars(extend("x-label" = "ترتیب"))]
    pub position: i64,
    #[schemars(extend("x-label" = "منتشر شود"))]
    pub published: bool,
}

impl Entity for FaqItem {
    const TYPE: &'static str = "faq_item";
    const LABEL: &'static str = "پرسش";
    const LABEL_PLURAL: &'static str = "پرسش‌های متداول";
    const TITLE_FIELD: &'static str = "question";
    const AUDIT_VALUES: &'static [&'static str] = &["question", "answer", "position", "published"];
}

pub struct Faq;

impl Module for Faq {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<FaqItem>();
    }
}
