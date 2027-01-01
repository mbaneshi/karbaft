//! The site's assistant, with what its doors in `karb-assistant` are handed.

use karb_engine::{Assistant, brief_today::Reader, desk::Desk};

/// Kept as long as the site: the assistant's part holds the two only weakly,
/// since what is in them leads back to the parts.
#[derive(Clone)]
pub struct Held {
    pub assistant: Assistant,
    pub desk: Desk,
    pub brief: Reader,
}

impl std::ops::Deref for Held {
    type Target = Assistant;

    fn deref(&self) -> &Assistant {
        &self.assistant
    }
}
