//! What an address gives back, or why not.

use crate::command::CommandError;
use serde_json::Value;
use std::time::Duration;

/// What the module gives back; the kernel draws the page and sets the headers.
#[derive(Debug)]
pub enum Answer {
    /// A template of the module in the site's frame; `path` is what the
    /// template is told the page's address is.
    Page {
        template: &'static str,
        data: Value,
        path: &'static str,
    },
    /// The data of a [`Address::page`], drawn with what a visitor's page holds.
    Published { template: &'static str, data: Value },
    /// To another site; only from an address that `leaves_site`.
    Leave(String),
    /// A status and a JSON body.
    Data { status: u16, body: Value },
    /// A file to keep: always a download, never shown as part of the site.
    File {
        name: String,
        content_type: String,
        bytes: Vec<u8>,
    },
    /// Plain text, UTF-8.
    Text(String),
}

/// Why there is no answer; the kernel turns it into the same page or error
/// everywhere.
#[derive(Debug)]
pub enum Refuse {
    /// The site's "not found" page.
    NotFound,
    /// A command's refusal, answered as the area answers it.
    Command(CommandError),
    /// Something broke; the text is logged, never shown.
    Failed(String),
    /// Too many calls; try again after this long.
    Full(Duration),
}

impl From<CommandError> for Refuse {
    fn from(e: CommandError) -> Refuse {
        Refuse::Command(e)
    }
}
