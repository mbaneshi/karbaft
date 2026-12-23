//! STAND-IN until the writer's own `refusal.rs` joins: replace this whole file.

use karb_core::sdk::{CommandError, FieldErrors};

/// Why a draft was not started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRefusal {
    AiOff,
    WorkflowOff,
    MonthlyCap,
    Wallet,
    Subject,
}

impl From<StartRefusal> for CommandError {
    fn from(r: StartRefusal) -> CommandError {
        let (code, words) = match r {
            StartRefusal::AiOff => ("content.ai_off", "هوش مصنوعی خاموش است."),
            StartRefusal::WorkflowOff => ("content.workflow_off", "نویسندهٔ محتوا خاموش است."),
            StartRefusal::MonthlyCap => ("content.monthly_cap", "سقف پیش‌نویس این ماه پر شده است."),
            StartRefusal::Wallet => ("content.wallet", "موجودی کیف پول کافی نیست."),
            StartRefusal::Subject => ("content.subject", "این مورد را نمی‌توان موضوع نوشته کرد."),
        };
        CommandError::Invalid(FieldErrors {
            messages: [("/".to_owned(), words.to_owned())].into(),
            codes: [("/".to_owned(), code.to_owned())].into(),
        })
    }
}
