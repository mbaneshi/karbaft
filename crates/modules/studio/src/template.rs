//! Templates: versioned data shipped in the binary. A template declares the
//! canvas sizes, the named slots, where everything sits and the furniture
//! around it; the words come from the document and the look from the site
//! ([`Brand`](crate::Brand)). A published version never changes (a test pins
//! its bytes); a new look is a new version.
//!
//! A page made from a template is one item whose content is
//! `{"type": "template", "template": "tip@1/body", "slots": {...}}`. The
//! props it reads are `ground` (`page`, `primary`, `accent`), `drawing` (a
//! drawing's name or `none`) and `page_number` (true or false).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::{Brand, Composition, Content, Issue, Item, Placement, RenderError};

/// The bytes of `tip@1`: the document and its drawings.
pub const TIP_1: &str = include_str!("../templates/tip@1.json");
pub const TIP_1_DRAWINGS: [(&str, &str); 5] = [
    ("message", include_str!("../templates/tip@1/message.svg")),
    ("booking", include_str!("../templates/tip@1/booking.svg")),
    ("waiting", include_str!("../templates/tip@1/waiting.svg")),
    ("tooth", include_str!("../templates/tip@1/tooth.svg")),
    ("checkup", include_str!("../templates/tip@1/checkup.svg")),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Template {
    pub id: String,
    pub version: u32,
    pub drawings: Vec<String>,
    pub default_drawing: String,
    pub canvases: Vec<CanvasSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CanvasSpec {
    pub width: u32,
    pub height: u32,
    pub layouts: BTreeMap<String, Layout>,
}

/// `[left, top, width, height]` in canvas pixels.
pub(crate) type Rect = [u32; 4];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layout {
    pub slots: Vec<SlotSpec>,
    pub drawing: Option<Rect>,
    pub mark: Option<Rect>,
    pub number: Option<Rect>,
    pub rule: Option<Rect>,
    pub site: Option<SiteBlock>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SiteBlock {
    pub logo: Rect,
    pub name: Rect,
    pub address: Rect,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotSpec {
    pub name: String,
    #[serde(rename = "box")]
    pub rect: Rect,
    pub role: FontRole,
    pub size: u32,
    pub leading: f32,
    pub tone: Tone,
    pub align: SlotAlign,
    pub valign: SlotAlign,
    pub box_without_drawing: Option<Rect>,
    pub size_without_drawing: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FontRole {
    Heading,
    Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Tone {
    Title,
    Ink,
    Muted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SlotAlign {
    Start,
    Center,
    End,
}

static TIP: LazyLock<Template> =
    LazyLock::new(|| serde_json::from_str(TIP_1).expect("the shipped template parses"));

/// The template and layout `tip@1/cover` names.
fn find(name: &str) -> Option<(&'static Template, &str)> {
    let (id, layout) = name.split_once('/')?;
    let t: &'static Template = &TIP;
    (id == format!("{}@{}", t.id, t.version)).then_some((t, layout))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GroundName {
    Page,
    Primary,
    Accent,
}

/// One template page, checked and ready to draw.
#[derive(Debug)]
pub(crate) struct TemplatePage<'a> {
    pub layout: &'static Layout,
    pub width: u32,
    pub height: u32,
    /// The slots to draw: spec (boxes already chosen) and words.
    pub slots: Vec<(SlotSpec, &'a str)>,
    pub ground: GroundName,
    /// The drawing's SVG.
    pub drawing: Option<&'static str>,
    /// `(page from 1, pages)` when the page shows its number.
    pub number: Option<(u32, u32)>,
}

fn issue(code: &'static str, at: String, message: String) -> Issue {
    Issue { code, at, message }
}

/// Props of a plain item that would do nothing on a template page.
const PLAIN_PROPS: [&str; 5] = ["background", "color", "size", "align", "role"];

impl Composition {
    /// The template item of a page, with its path in the document.
    fn template_item(&self, page: u32) -> Option<(String, &Item)> {
        self.tracks.iter().enumerate().find_map(|(t, track)| {
            track.items.iter().enumerate().find_map(|(i, item)| {
                (item.at == Placement::Page { page }
                    && matches!(item.content, Content::Template { .. }))
                .then(|| (format!("tracks[{t}].items[{i}]"), item))
            })
        })
    }

    /// Page `page` as a template page: `None` when no template item is on
    /// it; else the page, or every rule it breaks. Whether the words fit is
    /// not asked here.
    pub(crate) fn template_page(&self, page: u32) -> Option<Result<TemplatePage<'_>, Vec<Issue>>> {
        let (at, item) = self.template_item(page)?;
        Some(self.resolve(page, at, item))
    }

    fn resolve<'a>(
        &self,
        page: u32,
        at: String,
        item: &'a Item,
    ) -> Result<TemplatePage<'a>, Vec<Issue>> {
        let Content::Template { template, slots } = &item.content else {
            unreachable!("template_item gives template items only");
        };
        let refuse = |code, key: &str, message: String| {
            Err(vec![issue(code, format!("{at}.{key}"), message)])
        };
        let others = self
            .items()
            .filter(|(_, i)| i.at == item.at && i.id != item.id)
            .any(|(_, i)| !matches!(&i.content, Content::Text { text } if text.trim().is_empty()));
        if others {
            return refuse(
                "studio.template.mixed",
                "content",
                format!("page {} holds a template and something else", page + 1),
            );
        }
        let Some((t, layout_name)) = find(template) else {
            return refuse(
                "studio.template.unknown",
                "content.template",
                "this build has no such template".into(),
            );
        };
        let Some(canvas) = self.canvas.and_then(|c| {
            t.canvases
                .iter()
                .find(|s| (s.width, s.height) == (c.width, c.height))
        }) else {
            let sizes: Vec<String> = t
                .canvases
                .iter()
                .map(|s| format!("{}x{}", s.width, s.height))
                .collect();
            return refuse(
                "studio.template.canvas",
                "content.template",
                format!("the template is drawn at {}", sizes.join(" or ")),
            );
        };
        let Some(layout) = canvas.layouts.get(layout_name) else {
            return refuse(
                "studio.template.unknown",
                "content.template",
                "the template has no such page".into(),
            );
        };

        let mut out = Vec::new();
        let mut bad = |code, key: String, message: String| {
            out.push(issue(code, format!("{at}.{key}"), message));
        };
        for name in slots.keys() {
            if !layout.slots.iter().any(|s| &s.name == name) {
                bad(
                    "studio.slot.unknown",
                    format!("content.slots.{name}"),
                    format!("page {} has no slot {name:?}", page + 1),
                );
            }
        }
        for key in PLAIN_PROPS {
            if item.props.contains_key(key) {
                bad(
                    "studio.template.prop",
                    format!("props.{key}"),
                    format!("the template decides {key}; remove it"),
                );
            }
        }
        let ground = match item.props.get("ground").map(|v| v.as_str()) {
            None | Some(Some("page")) => GroundName::Page,
            Some(Some("primary")) => GroundName::Primary,
            Some(Some("accent")) => GroundName::Accent,
            Some(_) => {
                bad(
                    "studio.template.ground",
                    "props.ground".into(),
                    "ground is page, primary or accent".into(),
                );
                GroundName::Page
            }
        };
        let chosen = item.props.get("drawing").map(|v| v.as_str());
        let drawing = match (layout.drawing, chosen) {
            (_, Some(Some("none"))) | (None, None) => None,
            (Some(_), None) => Some(t.default_drawing.as_str()),
            (Some(_), Some(Some(name))) if t.drawings.iter().any(|d| d == name) => Some(name),
            _ => {
                bad(
                    "studio.template.drawing",
                    "props.drawing".into(),
                    if layout.drawing.is_none() {
                        "this page has no place for a drawing".into()
                    } else {
                        format!("a drawing is one of {} or none", t.drawings.join(", "))
                    },
                );
                None
            }
        };
        let drawing = drawing.and_then(|name| {
            TIP_1_DRAWINGS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, svg)| *svg)
        });
        let number = match item.props.get("page_number").map(|v| v.as_bool()) {
            None => layout.number.is_some(),
            Some(Some(false)) => false,
            Some(Some(true)) if layout.number.is_some() => true,
            Some(_) => {
                bad(
                    "studio.template.page_number",
                    "props.page_number".into(),
                    if layout.number.is_none() {
                        "this page shows no number".into()
                    } else {
                        "page_number is true or false".into()
                    },
                );
                false
            }
        };
        if !out.is_empty() {
            return Err(out);
        }

        let slots = layout
            .slots
            .iter()
            .filter_map(|spec| {
                let text = slots.get(&spec.name)?.as_str();
                if text.trim().is_empty() {
                    return None;
                }
                let mut spec = spec.clone();
                if drawing.is_none() {
                    spec.rect = spec.box_without_drawing.unwrap_or(spec.rect);
                    spec.size = spec.size_without_drawing.unwrap_or(spec.size);
                }
                Some((spec, text))
            })
            .collect();
        Ok(TemplatePage {
            layout,
            width: canvas.width,
            height: canvas.height,
            slots,
            ground,
            drawing,
            number: number.then(|| (page + 1, self.page_count())),
        })
    }

    /// Everything page `page`'s picture is made from, for a cache tag: equal
    /// strings mean equal pictures (at one renderer revision). The site's
    /// look counts on a template page only.
    pub fn page_stamp(&self, page: u32, brand: &Brand) -> Result<String, RenderError> {
        let Some((_, item)) = self.template_item(page) else {
            let look = self.page_look(page)?;
            return Ok(format!(
                "{:?}",
                (look.width, look.height, look.background, &look.texts)
            ));
        };
        self.still(page)?;
        Ok(format!(
            "{:?}",
            (
                self.canvas,
                page,
                self.page_count(),
                &item.content,
                &item.props,
                brand
            )
        ))
    }

    /// True when some page is made from a template, so drawing needs the
    /// site's look.
    pub fn uses_template(&self) -> bool {
        self.items()
            .any(|(_, i)| matches!(i.content, Content::Template { .. }))
    }

    /// Every broken rule of the template pages, the words that do not fit
    /// among them. Each names its slot.
    pub(crate) fn template_issues(&self) -> Vec<Issue> {
        let mut out = Vec::new();
        for page in 0..self.page_count().min(crate::limits::PAGES) {
            match self.template_page(page) {
                None => {}
                Some(Err(issues)) => out.extend(issues),
                Some(Ok(look)) => {
                    for (spec, text) in &look.slots {
                        if let Some((code, why)) = refused(spec, text) {
                            out.push(issue(
                                code,
                                format!("pages[{page}].slots.{}", spec.name),
                                format!("slot {:?} on page {}: {why}", spec.name, page + 1),
                            ));
                        }
                    }
                }
            }
        }
        out
    }
}

/// Why a slot's words cannot be drawn. Without the renderer nothing can be
/// measured, and drawing is where it would be refused.
fn refused(spec: &SlotSpec, text: &str) -> Option<(&'static str, &'static str)> {
    #[cfg(feature = "takumi")]
    {
        crate::takumi::slot_refusal(spec, text)
    }
    #[cfg(not(feature = "takumi"))]
    {
        let _ = (spec, text);
        None
    }
}
