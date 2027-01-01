//! What an address gives back, or why not.

use crate::command::CommandError;
use serde_json::Value;
use std::time::Duration;

/// What the module gives back; the kernel draws the page and sets the headers.
#[derive(Debug)]
pub enum Answer {
    /// A template of the module in the site's frame; `path` is what the
    /// template is told the page's address is. `status` is one of
    /// [`page_status`]; another is a fault.
    Page {
        status: u16,
        template: &'static str,
        data: Value,
        path: &'static str,
    },
    /// The data of a [`Address::page`], drawn with what a visitor's page holds.
    Published { template: &'static str, data: Value },
    /// 303 to a path of this site, without a language before it: a page asked
    /// for in one leads on in it. Anything that would leave the site is a
    /// fault.
    Go(String),
    /// To another site; only from an address that `leaves_site`. After a GET
    /// 302, and the other site is not told from where; `keep`: for how many
    /// seconds the answer may be kept, by the caller's browser alone where the
    /// address is for one person. After a send 303 and no more.
    Leave { to: String, keep: Option<u32> },
    /// A status and a JSON body.
    Data { status: u16, body: Value },
    /// A file to keep: always a download, never shown as part of the site.
    File {
        name: String,
        content_type: String,
        bytes: Vec<u8>,
    },
    /// Text in UTF-8 of a type [`text_type`] knows; another is a fault.
    /// With `keep` a reader may keep it for so many seconds and then ask
    /// whether it changed: the kernel makes the tag and answers. Not for a
    /// person's text.
    Text {
        content_type: &'static str,
        body: String,
        keep: Option<u32>,
    },
    /// A picture of a type [`picture_type`] knows, to be shown. A browser asks
    /// again each time with `tag` ([`Request::holds`](super::Request::holds)).
    Picture {
        content_type: &'static str,
        bytes: Vec<u8>,
        tag: String,
    },
    /// The browser still holds the picture of this tag.
    Held(String),
}

/// The closed list of what [`Answer::Picture`] may be: none that can run.
pub fn picture_type(content_type: &str) -> bool {
    ["image/jpeg", "image/png", "image/webp"].contains(&content_type)
}

/// What a page may say of itself: it is there, or why it is not. A short list:
/// others mean something to a browser (407 asks for a proxy's password, 408
/// to send again). 401 is for a [`super::Who::MaybeMember`] address alone. Too many calls is [`Refuse::FullPage`], which knows how long to
/// wait; a redirect is [`Answer::Go`].
pub fn page_status(status: u16) -> bool {
    matches!(status, 200 | 400 | 403 | 404 | 409 | 410 | 422 | 503)
}

/// The closed list of what [`Answer::Text`] may be, as it is sent.
pub fn text_type(content_type: &str) -> Option<&'static str> {
    match content_type {
        "text/plain" => Some("text/plain; charset=utf-8"),
        "application/xml" => Some("application/xml; charset=utf-8"),
        "application/rss+xml" => Some("application/rss+xml; charset=utf-8"),
        _ => None,
    }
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
    /// The same, said on a page of the module's own.
    FullPage {
        wait: Duration,
        template: &'static str,
        data: Value,
    },
    /// The module's own refusal of an API call: a problem with this status,
    /// code and text.
    Said {
        status: u16,
        code: &'static str,
        text: String,
    },
}

impl From<CommandError> for Refuse {
    fn from(e: CommandError) -> Refuse {
        Refuse::Command(e)
    }
}
