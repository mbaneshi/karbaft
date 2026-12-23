//! Frequently asked questions: the module that proves the engine, a whole
//! content type declared with no change to kernel, server or dashboard.

use karb_core::sdk::{Entity, Module, ModuleBuilder, PublicRule};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["question", "answer", "published"],
    "x-icon" = "question",
    "x-description" = "پرسش‌های متداول و پاسخ‌هایشان."
))]
pub struct FaqItem {
    #[schemars(
        length(min = 1, max = 300),
        extend("x-label" = "پرسش", "x-widget" = "text", "x-agent" = true)
    )]
    pub question: String,
    #[schemars(extend("x-label" = "پاسخ", "x-widget" = "textarea", "x-agent" = true))]
    pub answer: String,
    /// Kept for the list's order; not something to type by hand, so off the form.
    #[schemars(extend("x-label" = "ترتیب", "x-hidden" = true))]
    pub position: i64,
    #[schemars(extend("x-label" = "منتشر شود", "x-agent" = true))]
    pub published: bool,
}

impl Entity for FaqItem {
    const TYPE: &'static str = "faq_item";
    const LABEL: &'static str = "پرسش";
    const LABEL_PLURAL: &'static str = "پرسش‌های متداول";
    const TITLE_FIELD: &'static str = "question";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &[],
        fields: &["question", "answer"],
    });
    const AUDIT_VALUES: &'static [&'static str] = &["question", "answer", "position", "published"];
    /// The assistant may propose a new or changed question; the owner decides.
    const AGENT_PROPOSES: bool = true;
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
