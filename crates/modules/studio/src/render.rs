//! The renderer port: a page of a paged composition becomes a PNG.
//!
//! There is one way to draw a page, [`PageRenderer::render_page`]. A preview
//! shows its result and an export stores its result ([`render_all`] calls it
//! once per page), so the two cannot differ. A renderer reads nothing but
//! the composition: no file, no address, no network.

use crate::{Brand, Composition, Issue};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// Only a paged composition (a poster, a carousel) is drawn as stills.
    NotPaged,
    NoCanvas,
    CanvasTooLarge {
        max: u32,
    },
    /// Both sides are allowed, but together they hold too many pixels.
    CanvasTooManyPixels {
        max: u64,
    },
    NoSuchPage {
        page: u32,
        pages: u32,
    },
    /// A prop the renderer reads holds a value it refuses.
    Presentation(Vec<Issue>),
    /// The page holds content this renderer does not draw yet.
    Unsupported {
        what: &'static str,
    },
    /// The page's text has `count` different characters the font has no
    /// shape for. They would be drawn as nothing, so the page is not drawn.
    Uncovered {
        count: usize,
    },
    /// The page holds more than one page draws: more `what` than `max`.
    Budget {
        what: &'static str,
        max: usize,
    },
    /// The text of this page does not fit inside it at its size. It would
    /// be cut off, so the page is not drawn.
    Overflow {
        page: u32,
    },
    /// The words of a template slot do not fit, or (`uncovered`) hold a
    /// character the fonts have no shape for.
    Slot {
        slot: String,
        uncovered: bool,
    },
    /// The site's name or address cannot be drawn on a template page.
    Site {
        what: &'static str,
    },
    /// The drawing library failed at this step.
    Engine(&'static str),
}

impl RenderError {
    /// A stable code, for the API and the dashboard's wording.
    pub fn code(&self) -> &'static str {
        match self {
            RenderError::NotPaged => "studio.render.not_paged",
            RenderError::NoCanvas => "studio.render.no_canvas",
            RenderError::CanvasTooLarge { .. } | RenderError::CanvasTooManyPixels { .. } => {
                "studio.render.canvas_too_large"
            }
            RenderError::NoSuchPage { .. } => "studio.render.no_such_page",
            RenderError::Presentation(_) => "studio.render.props",
            RenderError::Unsupported { .. } => "studio.render.unsupported",
            RenderError::Uncovered { .. } => "studio.render.uncovered",
            RenderError::Budget { .. } => "studio.render.page_budget",
            RenderError::Overflow { .. } => "studio.render.overflow",
            RenderError::Slot {
                uncovered: false, ..
            } => "studio.render.slot_overflow",
            RenderError::Slot {
                uncovered: true, ..
            } => "studio.render.slot_uncovered",
            RenderError::Site { .. } => "studio.render.site",
            RenderError::Engine(_) => "studio.render.failed",
        }
    }
}

/// Never holds the text of a page: counts, sizes and codes only.
impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::NotPaged => write!(f, "only a paged composition is drawn as images"),
            RenderError::NoCanvas => write!(f, "the composition has no canvas"),
            RenderError::CanvasTooLarge { max } => {
                write!(f, "a side of the canvas is above {max} pixels")
            }
            RenderError::CanvasTooManyPixels { max } => {
                write!(f, "the canvas holds more than {max} pixels")
            }
            RenderError::NoSuchPage { page, pages } => {
                write!(f, "page {page} does not exist; there are {pages}")
            }
            RenderError::Presentation(issues) => {
                write!(f, "{} presentation value(s) are refused", issues.len())
            }
            RenderError::Unsupported { what } => write!(f, "{what} items are not drawn yet"),
            RenderError::Uncovered { count } => {
                write!(f, "{count} character(s) have no shape in the font")
            }
            RenderError::Budget { what, max } => {
                write!(f, "a page draws at most {max} {what}")
            }
            RenderError::Overflow { page } => {
                write!(f, "the text of page {page} does not fit inside the page")
            }
            RenderError::Slot {
                slot,
                uncovered: false,
            } => write!(f, "the words of slot {slot:?} do not fit"),
            RenderError::Slot { slot, .. } => {
                write!(
                    f,
                    "slot {slot:?} has a character with no shape in the fonts"
                )
            }
            RenderError::Site { what } => {
                write!(f, "the site's {what} cannot be drawn on this page")
            }
            RenderError::Engine(step) => write!(f, "the renderer failed at {step}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Draws pages. Implementations are pure: the same composition and page
/// give the same PNG.
pub trait PageRenderer: Send + Sync {
    /// Page `page` (from 0) as PNG bytes, at the canvas size. A template
    /// page takes its look from `brand`; a plain page does not read it.
    fn render_site_page(
        &self,
        composition: &Composition,
        page: u32,
        brand: &Brand,
    ) -> Result<Vec<u8>, RenderError>;

    /// [`Self::render_site_page`] with the neutral [`Brand`].
    fn render_page(&self, composition: &Composition, page: u32) -> Result<Vec<u8>, RenderError> {
        self.render_site_page(composition, page, &Brand::default())
    }
}

/// Changes when the same composition would be drawn differently by a new
/// build (a layout rule, a default size, the font). A cached picture is
/// good for one version of a record and one revision of the renderer.
pub const RENDER_REVISION: u32 = 3;

/// Every page, in order, each through [`PageRenderer::render_page`]. All or
/// nothing: one page that cannot be drawn refuses the whole export. It holds
/// every picture in memory; a caller that stores them draws page by page.
pub fn render_all(
    renderer: &dyn PageRenderer,
    composition: &Composition,
) -> Result<Vec<Vec<u8>>, RenderError> {
    let pages = composition.page_count();
    if pages == 0 {
        // Reports the real reason first (not paged, no canvas), else "no page 0".
        composition.page_look(0)?;
    }
    (0..pages)
        .map(|page| renderer.render_page(composition, page))
        .collect()
}

impl Composition {
    /// The tag of one page's picture: a hash of everything the page draws (not
    /// of the record's version) and the renderer's revision.
    pub fn page_tag(&self, page: u32, brand: &Brand) -> Result<String, RenderError> {
        let hash: String = Sha256::digest(self.page_stamp(page, brand)?)
            .iter()
            .take(16)
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(format!("\"r{RENDER_REVISION}-{hash}\""))
    }
}
