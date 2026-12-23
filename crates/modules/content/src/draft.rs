//! STAND-IN until the writer's own `draft.rs` joins: replace this whole file.

use karb_core::sdk::{CommandError, FieldErrors};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub title: String,
    pub body: String,
    /// `type:id`.
    #[serde(default)]
    pub sources: Vec<String>,
}

pub const CARD_NOTE: &str = "پیش‌نویس نویسندهٔ محتوا؛ پیش از تأیید بخوانید.";

pub fn check(input: Draft) -> Result<Draft, CommandError> {
    let (title, body) = (input.title.trim(), input.body.trim());
    if title.is_empty() || title.chars().count() > 200 || body.is_empty() {
        return Err(CommandError::Invalid(FieldErrors {
            messages: [("/title".to_owned(), "عنوان یا متن خالی است.".to_owned())].into(),
            codes: [("/title".to_owned(), "invalid".to_owned())].into(),
        }));
    }
    Ok(Draft {
        title: title.to_owned(),
        body: body.to_owned(),
        sources: input.sources.clone(),
    })
}
