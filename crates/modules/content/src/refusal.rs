//! Why a draft cannot start, in words. `content.draft.start` answers with
//! these at once: a run that may not call the model ends without telling
//! anyone.

use karb_core::sdk::{CommandError, FieldErrors};

/// Drafts a site may ask for in one month, unless it sets another number.
pub const DEFAULT_MONTHLY_DRAFTS: u32 = 10;

/// The reasons, in the order they are checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRefusal {
    AiOff,
    WorkflowOff,
    MonthlyCap { cap: u32 },
    WalletShort,
}

fn persian_number(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| {
            c.to_digit(10)
                .and_then(|d| char::from_u32('۰' as u32 + d))
                .unwrap_or(c)
        })
        .collect()
}

impl StartRefusal {
    pub fn code(self) -> &'static str {
        match self {
            StartRefusal::AiOff => "content.draft.ai_off",
            StartRefusal::WorkflowOff => "content.draft.workflow_off",
            StartRefusal::MonthlyCap { .. } => "content.draft.monthly_cap",
            StartRefusal::WalletShort => "content.draft.wallet_short",
        }
    }

    pub fn message(self) -> String {
        match self {
            StartRefusal::AiOff => {
                "دستیار هوشمند این سایت خاموش است. اول آن را در تنظیمات روشن کنید.".to_owned()
            }
            StartRefusal::WorkflowOff => {
                "نوشتن پیش‌نویس روی این سایت روشن نشده است. مدیر سایت باید آن را روشن کند."
                    .to_owned()
            }
            StartRefusal::MonthlyCap { cap } => format!(
                "سقف {} پیش‌نویس این ماه پر شده است. از ماه بعد دوباره می‌توانید درخواست کنید.",
                persian_number(cap)
            ),
            StartRefusal::WalletShort => {
                "موجودی کیف پول برای این پیش‌نویس کافی نیست. کیف پول را شارژ کنید و دوباره درخواست کنید."
                    .to_owned()
            }
        }
    }
}

impl From<StartRefusal> for CommandError {
    fn from(r: StartRefusal) -> CommandError {
        CommandError::Invalid(FieldErrors::root(r.code(), r.message()))
    }
}
