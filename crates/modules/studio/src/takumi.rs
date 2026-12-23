//! The in-process adapter of [`PageRenderer`]: the `takumi` crate with the
//! vendored Vazirmatn and nothing else. No system font, no fallback font, no
//! image source, no network.

use std::sync::OnceLock;

use takumi::prelude::{
    Direction, FontResource, Fonts, Node, OutputFormat, RenderOptions, Viewport,
};

use crate::present::{Align, PageLook, Role};
use crate::{Composition, PageRenderer, RenderError};

/// The one font: the file the default theme already ships.
const VAZIRMATN: &[u8] = include_bytes!("../../../../themes/default/static/vazirmatn.woff2");

pub struct TakumiRenderer {
    fonts: Fonts,
}

impl Default for TakumiRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TakumiRenderer {
    pub fn new() -> TakumiRenderer {
        let mut fonts = Fonts::default();
        fonts
            .register(FontResource::new(VAZIRMATN.to_vec()))
            .expect("the vendored font loads");
        TakumiRenderer { fonts }
    }

    /// One renderer for the process: the font is read once.
    pub fn shared() -> &'static TakumiRenderer {
        static SHARED: OnceLock<TakumiRenderer> = OnceLock::new();
        SHARED.get_or_init(TakumiRenderer::new)
    }
}

/// Space around the text and between two texts, in canvas pixels.
fn spacing(look: &PageLook<'_>) -> (u32, u32) {
    (look.width * 8 / 100, look.width * 3 / 100)
}

/// The page as a node tree. Every value written into a class was checked by
/// `page_look` (a colour is `#` and six hex digits, a size is a number), and
/// the text goes in as text, never as a class.
fn node(look: &PageLook<'_>) -> Result<Node, RenderError> {
    let tw = |classes: String| classes.parse().map_err(|_| RenderError::Engine("style"));
    let (pad, gap) = spacing(look);
    let mut texts = Vec::with_capacity(look.texts.len());
    for t in &look.texts {
        let align = match t.align {
            Align::Start => "text-start",
            Align::Center => "text-center",
            Align::End => "text-end",
        };
        // A title's lines are balanced, so its last word is not left alone.
        let weight = match t.role {
            Role::Title => "font-bold text-balance",
            Role::Body => "font-normal",
        };
        texts.push(Node::text(t.text.to_owned()).with_tw(tw(format!(
            "w-full whitespace-pre-wrap leading-[1.6] text-[{}px] text-[{}] {align} {weight}",
            t.size, t.color
        ))?));
    }
    Ok(Node::container(texts)
        .with_tw(tw(format!(
            "flex flex-col justify-center w-full h-full p-[{pad}px] gap-[{gap}px] bg-[{}]",
            look.background
        ))?)
        .with_dir(Direction::Rtl))
}

impl PageRenderer for TakumiRenderer {
    fn render_page(&self, composition: &Composition, page: u32) -> Result<Vec<u8>, RenderError> {
        let look = composition.page_look(page)?;
        let options = |node| {
            RenderOptions::builder()
                .viewport(Viewport::new((look.width, look.height)))
                .node(node)
                .fonts(&self.fonts)
                .build()
        };
        // A character the font lacks is drawn as nothing, without an error:
        // ask first, and refuse with a count.
        let mut missing = takumi::uncovered_characters(options(node(&look)?))
            .map_err(|_| RenderError::Engine("layout"))?;
        missing.sort_unstable();
        missing.dedup();
        if !missing.is_empty() {
            return Err(RenderError::Uncovered {
                count: missing.len(),
            });
        }
        // Text that does not fit would be cut at the edge of the page: measure
        // first. Too tall: the texts and the gaps between them need more than
        // the height inside the padding. Too wide: a run that cannot break
        // is wider than its line.
        let measured =
            takumi::measure(options(node(&look)?)).map_err(|_| RenderError::Engine("measure"))?;
        let (pad, gap) = spacing(&look);
        let room = look.height.saturating_sub(2 * pad) as f32;
        let texts = &measured.children;
        let needed: f32 = texts.iter().map(|t| t.height).sum::<f32>()
            + (gap as f32) * texts.len().saturating_sub(1) as f32;
        let too_wide = texts
            .iter()
            .any(|t| t.runs.iter().any(|run| run.width > t.width + 0.5));
        if needed > room + 0.5 || too_wide {
            return Err(RenderError::Overflow { page: look.page });
        }
        let image =
            takumi::render(options(node(&look)?)).map_err(|_| RenderError::Engine("paint"))?;
        let mut png = Vec::new();
        takumi::write_image(&image, &mut png, OutputFormat::Png)
            .map_err(|_| RenderError::Engine("encode"))?;
        Ok(png)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::present::TextLook;

    /// The text of the last line of a title drawn on a portrait page.
    fn last_line(text: &str) -> String {
        let look = PageLook {
            page: 0,
            width: 1080,
            height: 1350,
            background: "#ffffff",
            texts: vec![TextLook {
                text,
                role: Role::Title,
                size: 72,
                color: "#111827",
                align: Align::Start,
            }],
        };
        let options = RenderOptions::builder()
            .viewport(Viewport::new((look.width, look.height)))
            .node(node(&look).unwrap())
            .fonts(&TakumiRenderer::shared().fonts)
            .build();
        let measured = takumi::measure(options).unwrap();
        let runs = &measured.children[0].runs;
        let bottom = runs.iter().map(|r| r.y).fold(0.0, f32::max);
        let last = runs.iter().filter(|r| r.y == bottom);
        last.map(|r| r.text.as_str()).collect()
    }

    /// Filled line by line, this title leaves «می‌کنند» alone on its third.
    #[test]
    fn a_title_does_not_leave_its_last_word_alone() {
        let title = "چرا مشتری‌ها نوبت اینترنتی را بیشتر دوست دارند و استفاده می‌کنند";
        let line = last_line(title);
        assert!(line.trim().contains(' '), "{line:?}");
    }
}
