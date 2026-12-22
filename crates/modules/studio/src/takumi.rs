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

/// The page as a node tree. Every value written into a class was checked by
/// `page_look` (a colour is `#` and six hex digits, a size is a number), and
/// the text goes in as text, never as a class.
fn node(look: &PageLook<'_>) -> Result<Node, RenderError> {
    let tw = |classes: String| classes.parse().map_err(|_| RenderError::Engine("style"));
    let pad = look.width * 8 / 100;
    let gap = look.width * 3 / 100;
    let mut texts = Vec::with_capacity(look.texts.len());
    for t in &look.texts {
        let align = match t.align {
            Align::Start => "text-start",
            Align::Center => "text-center",
            Align::End => "text-end",
        };
        let weight = match t.role {
            Role::Title => "font-bold",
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
        let image =
            takumi::render(options(node(&look)?)).map_err(|_| RenderError::Engine("paint"))?;
        let mut png = Vec::new();
        takumi::write_image(&image, &mut png, OutputFormat::Png)
            .map_err(|_| RenderError::Engine("encode"))?;
        Ok(png)
    }
}
