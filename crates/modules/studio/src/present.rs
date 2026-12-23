//! Presentation: the small set of `props` the renderer reads, and what a
//! page looks like once they are read.
//!
//! `props` stay free-form in the document (D8). The renderer reads five keys
//! and ignores the rest; a key it reads must hold a value it accepts, so a
//! prop can never smuggle in an address or a style rule.
//!
//! | Key | On | Value |
//! |---|---|---|
//! | `background` | any item of the page; the lowest track that has one wins | `#rrggbb` |
//! | `role` | a text item | `title` or `body` (default `body`) |
//! | `color` | a text item | `#rrggbb` |
//! | `size` | a text item | whole pixels, 8 to 512 |
//! | `align` | a text item | `start`, `center` or `end`; start is the right-hand side |

use crate::{Composition, Content, Issue, Item, Kind, Placement, RenderError};

/// The largest side the renderer draws. The document allows more
/// (`limits::CANVAS_SIDE`); a still for a phone screen never needs it, and
/// the picture is held in memory whole.
pub const MAX_RENDER_SIDE: u32 = 4096;

/// The most pixels the renderer draws in one picture: the size of a phone
/// story (1080 by 1920), so a post, a portrait and a story all fit. A picture
/// is held in memory whole, several bytes a pixel, inside the site's memory
/// limit.
pub const MAX_RENDER_PIXELS: u64 = 1080 * 1920;

/// The most text items one page draws.
pub const MAX_TEXTS_PER_PAGE: usize = 8;
/// The most characters one page draws, over all its texts. A still read on
/// a phone holds far fewer; the limit bounds what one render lays out.
pub const MAX_CHARS_PER_PAGE: usize = 2000;

pub const DEFAULT_BACKGROUND: &str = "#ffffff";
pub const DEFAULT_COLOR: &str = "#111827";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Title,
    Body,
}

impl Role {
    /// Text size in canvas pixels when the item sets none.
    pub const fn default_size(self) -> u32 {
        match self {
            Role::Title => 72,
            Role::Body => 40,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// One text as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLook<'a> {
    pub text: &'a str,
    pub role: Role,
    pub size: u32,
    /// `#rrggbb`, checked.
    pub color: &'a str,
    pub align: Align,
}

/// What a page asks of the renderer beyond its budget, if anything.
fn over_budget(texts: usize, chars: usize) -> Option<(&'static str, usize)> {
    if texts > MAX_TEXTS_PER_PAGE {
        Some(("texts", MAX_TEXTS_PER_PAGE))
    } else if chars > MAX_CHARS_PER_PAGE {
        Some(("characters", MAX_CHARS_PER_PAGE))
    } else {
        None
    }
}

/// One page as it is drawn: a background, then its titles, then its bodies,
/// from top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLook<'a> {
    pub page: u32,
    pub width: u32,
    pub height: u32,
    /// `#rrggbb`, checked.
    pub background: &'a str,
    pub texts: Vec<TextLook<'a>>,
}

fn is_color(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

fn color<'a>(item: &'a Item, key: &str, at: &str, out: &mut Vec<Issue>) -> Option<&'a str> {
    let value = item.props.get(key)?;
    match value.as_str().filter(|s| is_color(s)) {
        Some(s) => Some(s),
        None => {
            out.push(Issue {
                code: "studio.props.color",
                at: format!("{at}.props.{key}"),
                message: "a colour is written #rrggbb".into(),
            });
            None
        }
    }
}

/// What the renderer reads from one item's props; every refused value is
/// added to `out`.
fn read<'a>(item: &'a Item, at: &str, out: &mut Vec<Issue>) -> (Option<&'a str>, TextLook<'a>) {
    let background = color(item, "background", at, out);
    let ink = color(item, "color", at, out);
    let mut bad = |key: &str, code: &'static str, message: &str| {
        out.push(Issue {
            code,
            at: format!("{at}.props.{key}"),
            message: message.into(),
        });
    };
    let size = item.props.get("size").and_then(|v| {
        let n = v.as_u64().filter(|n| (8..=512).contains(n));
        if n.is_none() {
            bad(
                "size",
                "studio.props.size",
                "a text size is 8 to 512 pixels",
            );
        }
        n
    });
    let align = match item.props.get("align").map(|v| v.as_str()) {
        None | Some(Some("start")) => Align::Start,
        Some(Some("center")) => Align::Center,
        Some(Some("end")) => Align::End,
        Some(_) => {
            bad(
                "align",
                "studio.props.align",
                "align is start, center or end",
            );
            Align::Start
        }
    };
    let role = match item.props.get("role").map(|v| v.as_str()) {
        None | Some(Some("body")) => Role::Body,
        Some(Some("title")) => Role::Title,
        Some(_) => {
            bad("role", "studio.props.role", "role is title or body");
            Role::Body
        }
    };
    let text = match &item.content {
        Content::Text { text } => text.as_str(),
        _ => "",
    };
    let look = TextLook {
        text,
        role,
        size: size.map_or(role.default_size(), |n| n as u32),
        color: ink.unwrap_or(DEFAULT_COLOR),
        align,
    };
    (background, look)
}

impl Composition {
    /// Every prop the renderer reads that holds a value it refuses, across
    /// the whole document. Empty for a composition that can be drawn as far
    /// as its props go.
    pub fn presentation_issues(&self) -> Vec<Issue> {
        let mut out = Vec::new();
        for (t, track) in self.tracks.iter().enumerate() {
            for (i, item) in track.items.iter().enumerate() {
                // A template page reads its own props (`template.rs`).
                if !matches!(item.content, Content::Template { .. }) {
                    read(item, &format!("tracks[{t}].items[{i}]"), &mut out);
                }
            }
        }
        out.extend(self.template_issues());
        // Each page's budget: the texts it holds and their characters.
        let mut pages: std::collections::BTreeMap<u32, (usize, usize)> = Default::default();
        for (_, item) in self.items() {
            if let (Placement::Page { page }, Content::Text { text }) = (item.at, &item.content)
                && !text.trim().is_empty()
            {
                let sum = pages.entry(page).or_default();
                sum.0 += 1;
                sum.1 += text.chars().count();
            }
        }
        for (page, (texts, chars)) in pages {
            if let Some((what, max)) = over_budget(texts, chars) {
                out.push(Issue {
                    code: "studio.page.budget",
                    at: format!("pages[{page}]"),
                    message: format!("a page draws at most {max} {what}"),
                });
            }
        }
        out
    }

    /// The canvas of still `page`, or why there is no such picture.
    pub(crate) fn still(&self, page: u32) -> Result<crate::Canvas, RenderError> {
        if self.kind != Kind::Paged {
            return Err(RenderError::NotPaged);
        }
        let canvas = self.canvas.ok_or(RenderError::NoCanvas)?;
        if canvas.width > MAX_RENDER_SIDE || canvas.height > MAX_RENDER_SIDE {
            return Err(RenderError::CanvasTooLarge {
                max: MAX_RENDER_SIDE,
            });
        }
        if u64::from(canvas.width) * u64::from(canvas.height) > MAX_RENDER_PIXELS {
            return Err(RenderError::CanvasTooManyPixels {
                max: MAX_RENDER_PIXELS,
            });
        }
        let pages = self.page_count();
        if page >= pages {
            return Err(RenderError::NoSuchPage { page, pages });
        }
        Ok(canvas)
    }

    /// What page `page` looks like, or why it cannot be drawn.
    pub fn page_look(&self, page: u32) -> Result<PageLook<'_>, RenderError> {
        let canvas = self.still(page)?;
        let mut issues = Vec::new();
        let mut background = None;
        let mut texts = Vec::new();
        for (t, track) in self.tracks.iter().enumerate() {
            for (i, item) in track.items.iter().enumerate() {
                if item.at != (Placement::Page { page }) {
                    continue;
                }
                let (bg, look) = read(item, &format!("tracks[{t}].items[{i}]"), &mut issues);
                background = background.or(bg);
                match &item.content {
                    Content::Text { .. } => texts.push(look),
                    Content::Media { .. } => {
                        return Err(RenderError::Unsupported { what: "media" });
                    }
                    Content::Template { .. } => {
                        return Err(RenderError::Unsupported { what: "template" });
                    }
                }
            }
        }
        if !issues.is_empty() {
            return Err(RenderError::Presentation(issues));
        }
        texts.retain(|t| !t.text.trim().is_empty());
        let chars = texts.iter().map(|t| t.text.chars().count()).sum();
        if let Some((what, max)) = over_budget(texts.len(), chars) {
            return Err(RenderError::Budget { what, max });
        }
        // Titles above bodies; inside each, the order of the tracks.
        texts.sort_by_key(|t| t.role != Role::Title);
        Ok(PageLook {
            page,
            width: canvas.width,
            height: canvas.height,
            background: background.unwrap_or(DEFAULT_BACKGROUND),
            texts,
        })
    }
}
