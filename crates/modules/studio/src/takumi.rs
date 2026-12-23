//! The in-process adapter of [`PageRenderer`]: the `takumi` crate with the
//! vendored Vazirmatn and nothing else. No system font, no fallback font, no
//! image source, no network.

use std::sync::OnceLock;

use takumi::prelude::{
    Direction, FontOverride, FontResource, Fonts, Node, OutputFormat, RenderOptions, Viewport,
};

use crate::present::{Align, PageLook, Role};
use crate::template::{FontRole, GroundName, Rect, SlotAlign, SlotSpec, TemplatePage, Tone};
use crate::{Brand, Composition, Face, PageRenderer, RenderError};

/// The fonts: the files the default theme already ships, each under the
/// family name the classes below use. The first is the one a plain page and
/// a missing shape fall back to.
const FACES: [(&str, &[u8]); 4] = [
    (
        "vaz",
        include_bytes!("../../../../themes/default/static/vazirmatn.woff2"),
    ),
    (
        "est",
        include_bytes!("../../../../themes/default/static/estedad.woff2"),
    ),
    (
        "mar",
        include_bytes!("../../../../themes/default/static/markazi-text.woff2"),
    ),
    (
        "lal",
        include_bytes!("../../../../themes/default/static/lalezar.woff2"),
    ),
];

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
        for (family, bytes) in FACES {
            let named = FontOverride {
                family_name: Some(family.into()),
                ..Default::default()
            };
            fonts
                .register(FontResource::new(bytes.to_vec()).override_info(named))
                .expect("the vendored font loads");
        }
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
            "w-full font-[vaz] whitespace-pre-wrap leading-[1.6] text-[{}px] text-[{}] {align} {weight}",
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
    fn render_site_page(
        &self,
        composition: &Composition,
        page: u32,
        brand: &Brand,
    ) -> Result<Vec<u8>, RenderError> {
        if composition.template_page(page).is_some() {
            return self.template(composition, page, brand);
        }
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
        self.paint(node(&look)?, look.width, look.height)
    }
}

impl Face {
    fn family(self) -> &'static str {
        match self {
            Face::Vazirmatn => "vaz",
            Face::Estedad => "est",
            Face::Markazi => "mar",
            Face::Lalezar => "lal",
        }
    }

    /// Markazi is small on its square; the site pages enlarge it too.
    fn size(self, nominal: u32) -> u32 {
        match self {
            Face::Markazi => nominal * 5 / 4,
            _ => nominal,
        }
    }
}

/// Every face and weight a site's theme can give a role. Words are accepted
/// only if they fit in all of them, so a change of theme never breaks a
/// saved page.
const HEADING_FACES: [(Face, u16); 4] = [
    (Face::Vazirmatn, 900),
    (Face::Estedad, 900),
    (Face::Markazi, 700),
    (Face::Lalezar, 400),
];
const BODY_FACES: [(Face, u16); 4] = [
    (Face::Vazirmatn, 400),
    (Face::Estedad, 400),
    (Face::Markazi, 400),
    (Face::Lalezar, 400),
];

/// The most characters measured; no slot holds this many.
const SLOT_CHARS: usize = 1500;

fn tw(classes: String) -> Result<takumi::prelude::TailwindValues, RenderError> {
    classes.parse().map_err(|_| RenderError::Engine("style"))
}

/// The words of a slot as a node `width` wide, in one face.
#[allow(clippy::too_many_arguments)]
fn words(
    text: &str,
    face: Face,
    weight: u16,
    size: u32,
    line: u32,
    width: u32,
    color: &str,
    align: SlotAlign,
    balance: bool,
) -> Result<Node, RenderError> {
    let align = match align {
        SlotAlign::Start => "text-start",
        SlotAlign::Center => "text-center",
        SlotAlign::End => "text-end",
    };
    let balance = if balance { "text-balance" } else { "" };
    Ok(Node::text(glued(text)).with_tw(tw(format!(
        "w-[{width}px] shrink-0 whitespace-pre-wrap font-[{}] font-[{weight}] text-[{}px] \
         leading-[{line}px] text-[{color}] {align} {balance}",
        face.family(),
        face.size(size),
    ))?))
}

/// The last two words of every paragraph are held together, so no line ends
/// a paragraph with one word alone. A half-space (ZWNJ) is inside a word and
/// is never a place to break.
fn glued(text: &str) -> String {
    let paragraphs: Vec<String> = text
        .split('\n')
        .map(|p| {
            let p = p.trim_end();
            match p.rsplit_once([' ', '\t']) {
                Some((head, last)) if !head.trim().is_empty() => {
                    format!("{}\u{a0}{last}", head.trim_end())
                }
                _ => p.to_owned(),
            }
        })
        .collect();
    paragraphs.join("\n")
}

/// Headings and centred words are broken into even lines.
fn balanced(spec: &SlotSpec) -> bool {
    spec.role == FontRole::Heading || spec.align == SlotAlign::Center
}

/// The line height in pixels: from the template's size, not the face's.
fn line_of(size: u32, leading: f32) -> u32 {
    (size as f32 * leading).round() as u32
}

/// A node at its place on the page, its child placed `down` the box.
fn boxed(rect: Rect, classes: &str, children: Vec<Node>) -> Result<Node, RenderError> {
    let [x, y, w, h] = rect;
    Ok(Node::container(children)
        .with_tw(tw(format!(
            "absolute flex left-[{x}px] top-[{y}px] w-[{w}px] h-[{h}px] {classes}"
        ))?)
        .with_dir(Direction::Rtl))
}

fn down(valign: SlotAlign) -> &'static str {
    match valign {
        SlotAlign::Start => "flex-col justify-start",
        SlotAlign::Center => "flex-col justify-center",
        SlotAlign::End => "flex-col justify-end",
    }
}

fn persian(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| {
            c.to_digit(10)
                .and_then(|d| char::from_u32('۰' as u32 + d))
                .unwrap_or(c)
        })
        .collect()
}

/// Whether words drawn in this face fit `width` by `height`, and whether
/// the fonts have a shape for every character.
fn measure_words(
    fonts: &Fonts,
    node: impl Fn() -> Result<Node, RenderError>,
    width: u32,
    height: u32,
) -> Result<Option<&'static str>, RenderError> {
    let options = || -> Result<_, RenderError> {
        // In a column of its own, so it takes the height it needs.
        let page = Node::container(vec![node()?])
            .with_tw(tw("flex flex-col items-start w-full h-full".into())?)
            .with_dir(Direction::Rtl);
        Ok(RenderOptions::builder()
            .viewport(Viewport::new((width, 8192)))
            .node(page)
            .fonts(fonts)
            .build())
    };
    if !takumi::uncovered_characters(options()?)
        .map_err(|_| RenderError::Engine("layout"))?
        .is_empty()
    {
        return Ok(Some("uncovered"));
    }
    let measured = takumi::measure(options()?).map_err(|_| RenderError::Engine("measure"))?;
    let fits = measured.children.iter().all(|t| {
        t.height <= height as f32 + 0.5 && t.runs.iter().all(|r| r.width <= width as f32 + 0.5)
    });
    Ok((!fits).then_some("overflow"))
}

/// Why a slot's words are refused, in any face a site can have.
pub(crate) fn slot_refusal(spec: &SlotSpec, text: &str) -> Option<(&'static str, &'static str)> {
    const TOO_LONG: (&str, &str) = (
        "studio.slot.overflow",
        "the words do not fit; make them shorter",
    );
    if text.chars().count() > SLOT_CHARS {
        return Some(TOO_LONG);
    }
    let faces: &[(Face, u16)] = match spec.role {
        FontRole::Heading => &HEADING_FACES,
        FontRole::Body => &BODY_FACES,
    };
    // The box given is the one drawn (it differs without a drawing).
    let [_, _, width, height] = spec.rect;
    for &(face, weight) in faces {
        let node = || {
            words(
                text,
                face,
                weight,
                spec.size,
                line_of(spec.size, spec.leading),
                width,
                "#000000",
                spec.align,
                balanced(spec),
            )
        };
        match measure_words(&TakumiRenderer::shared().fonts, node, width, height) {
            Ok(None) => {}
            Ok(Some("uncovered")) => {
                return Some((
                    "studio.slot.uncovered",
                    "a character has no shape in the fonts (an emoji or an arrow); remove it",
                ));
            }
            Ok(Some(_)) => return Some(TOO_LONG),
            Err(_) => return Some(("studio.render.failed", "the words could not be measured")),
        }
    }
    None
}

/// A drawing in the site's colours: the few colours the shipped drawings use
/// are replaced, each by its part.
fn painted(svg: &str, brand: &Brand) -> String {
    let p = &brand.plate;
    let parts: [(&str, &str); 5] = [
        ("\"#17807e\"", &p.line),
        ("\"#c9573d\"", &p.accent),
        ("\"#a87414\"", &p.accent),
        ("\"#cfeae7\"", &p.tint),
        ("\"#fff\"", &p.bg),
    ];
    // Through a mark first, so a site colour that equals a later key stays.
    let mut out = svg.to_owned();
    for (n, (from, _)) in parts.iter().enumerate() {
        out = out.replace(from, &format!("\"@{n}\""));
    }
    for (n, (_, to)) in parts.iter().enumerate() {
        out = out.replace(&format!("\"@{n}\""), &format!("\"{to}\""));
    }
    out
}

impl TakumiRenderer {
    fn paint(&self, node: Node, width: u32, height: u32) -> Result<Vec<u8>, RenderError> {
        let options = RenderOptions::builder()
            .viewport(Viewport::new((width, height)))
            .node(node)
            .fonts(&self.fonts)
            .build();
        let image = takumi::render(options).map_err(|_| RenderError::Engine("paint"))?;
        let mut png = Vec::new();
        takumi::write_image(&image, &mut png, OutputFormat::Png)
            .map_err(|_| RenderError::Engine("encode"))?;
        Ok(png)
    }

    fn template(
        &self,
        composition: &Composition,
        page: u32,
        brand: &Brand,
    ) -> Result<Vec<u8>, RenderError> {
        // The canvas and page rules of every still.
        composition.still(page)?;
        let look = match composition.template_page(page) {
            Some(Ok(look)) => look,
            Some(Err(issues)) => return Err(RenderError::Presentation(issues)),
            None => return Err(RenderError::Unsupported { what: "template" }),
        };
        let node = self.template_node(&look, brand)?;
        self.paint(node, look.width, look.height)
    }

    /// Refuses words that do not fit `rect` as the site would draw them.
    fn check(
        &self,
        node: impl Fn() -> Result<Node, RenderError>,
        rect: Rect,
        refuse: impl FnOnce(&'static str) -> RenderError,
    ) -> Result<(), RenderError> {
        match measure_words(&self.fonts, node, rect[2], rect[3])? {
            None => Ok(()),
            Some(why) => Err(refuse(why)),
        }
    }

    fn template_node(&self, look: &TemplatePage<'_>, brand: &Brand) -> Result<Node, RenderError> {
        let ground = match look.ground {
            GroundName::Page => &brand.page,
            GroundName::Primary => &brand.primary,
            GroundName::Accent => &brand.accent,
        };
        let layout = look.layout;
        let mut nodes = Vec::new();

        for (spec, text) in &look.slots {
            let (face, weight) = match spec.role {
                FontRole::Heading => (brand.heading, brand.heading_weight),
                FontRole::Body => (brand.body, 400),
            };
            let color = match spec.tone {
                Tone::Title => &ground.title,
                Tone::Ink => &ground.ink,
                Tone::Muted => &ground.muted,
            };
            let node = || {
                words(
                    text,
                    face,
                    weight,
                    spec.size,
                    line_of(spec.size, spec.leading),
                    spec.rect[2],
                    color,
                    spec.align,
                    balanced(spec),
                )
            };
            self.check(node, spec.rect, |why| RenderError::Slot {
                slot: spec.name.clone(),
                uncovered: why == "uncovered",
            })?;
            nodes.push(boxed(spec.rect, down(spec.valign), vec![node()?])?);
        }

        // The site's name is words too: a name that does not fit is refused.
        let name = |width: u32, size: u32, align: SlotAlign, color: &str| {
            words(
                &brand.name,
                brand.heading,
                brand.heading_weight,
                size,
                line_of(size, 1.35),
                width,
                color,
                align,
                true,
            )
        };
        let name_refused = |_| RenderError::Site { what: "name" };
        let logo = |side: u32| -> Result<Option<Node>, RenderError> {
            let Some(png) = &brand.logo else {
                return Ok(None);
            };
            // A logo is drawn for the site's light header: on a coloured ground
            // it gets a light card, so it does not vanish into its own colour.
            let inset = if look.ground == GroundName::Page {
                0
            } else {
                side / 10
            };
            let image = Node::image(png.clone()).with_tw(tw(format!(
                "w-[{0}px] h-[{0}px] shrink-0 object-contain",
                side - 2 * inset
            ))?);
            if inset == 0 {
                return Ok(Some(image));
            }
            Ok(Some(Node::container(vec![image]).with_tw(tw(format!(
                "flex shrink-0 items-center justify-center w-[{side}px] h-[{side}px] \
                 rounded-[{}px] bg-[{}]",
                side / 5,
                brand.plate.bg
            ))?)))
        };

        if let Some(rect) = layout.mark {
            let side = rect[3];
            let width = rect[2] - if brand.logo.is_some() { side + 20 } else { 0 };
            let node = || name(width, 32, SlotAlign::Start, &ground.ink);
            self.check(node, [0, 0, width, side], name_refused)?;
            let mut row: Vec<Node> = logo(side)?.into_iter().collect();
            row.push(node()?);
            nodes.push(boxed(rect, "flex-row items-center gap-[20px]", row)?);
        }
        if let Some(site) = &layout.site {
            let [_, _, w, _] = site.name;
            let node = || name(w, 52, SlotAlign::Center, &ground.title);
            self.check(node, site.name, name_refused)?;
            nodes.push(boxed(site.name, down(SlotAlign::End), vec![node()?])?);
            let address = || {
                words(
                    &brand.address,
                    brand.body,
                    400,
                    32,
                    site.address[3],
                    site.address[2],
                    &ground.muted,
                    SlotAlign::Center,
                    false,
                )
            };
            self.check(address, site.address, |_| RenderError::Site {
                what: "address",
            })?;
            nodes.push(boxed(
                site.address,
                down(SlotAlign::Start),
                vec![address()?],
            )?);
            if let Some(image) = logo(site.logo[3])? {
                nodes.push(boxed(site.logo, "flex-row justify-center", vec![image])?);
            }
        }
        if let (Some(rect), Some((n, of))) = (layout.number, look.number) {
            let text = format!("{} از {}", persian(n), persian(of));
            let node = words(
                &text,
                brand.body,
                400,
                30,
                rect[3],
                rect[2],
                &ground.muted,
                SlotAlign::End,
                false,
            )?;
            nodes.push(boxed(rect, down(SlotAlign::Center), vec![node])?);
        }
        if let Some(rect) = layout.rule {
            let bar = format!("rounded-full bg-[{}]", ground.accent);
            nodes.push(boxed(rect, &bar, Vec::new())?);
        }
        if let (Some(rect), Some(svg)) = (layout.drawing, look.drawing) {
            let [_, _, w, h] = rect;
            // The drawings are 4 by 3.
            let dh = (h - 40).min((w - 40) * 3 / 4);
            let dw = dh * 4 / 3;
            let image = Node::image(painted(svg, brand).into_bytes())
                .with_tw(tw(format!("w-[{dw}px] h-[{dh}px] shrink-0"))?);
            let card = format!(
                "flex-row items-center justify-center rounded-[36px] bg-[{}]",
                brand.plate.bg
            );
            nodes.push(boxed(rect, &card, vec![image])?);
        }

        Ok(Node::container(nodes)
            .with_tw(tw(format!(
                "flex relative w-full h-full bg-[{}]",
                ground.bg
            ))?)
            .with_dir(Direction::Rtl))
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

    /// The lines a template page's words are broken into, in one face.
    fn lines(text: &str, face: Face, size: u32, width: u32) -> Vec<String> {
        let node = words(
            text,
            face,
            400,
            size,
            size * 2,
            width,
            "#000000",
            SlotAlign::Start,
            false,
        )
        .unwrap();
        let page = Node::container(vec![node])
            .with_tw("flex flex-col items-start w-full h-full".parse().unwrap())
            .with_dir(Direction::Rtl);
        let options = RenderOptions::builder()
            .viewport(Viewport::new((width, 8192)))
            .node(page)
            .fonts(&TakumiRenderer::shared().fonts)
            .build();
        let measured = takumi::measure(options).unwrap();
        // Right to left: the run further right comes first.
        let mut runs: Vec<_> = measured.children[0].runs.iter().collect();
        runs.sort_by(|a, b| a.y.total_cmp(&b.y).then(b.x.total_cmp(&a.x)));
        let mut lines: Vec<(f32, String)> = Vec::new();
        for run in runs {
            match lines.last_mut().filter(|(y, _)| (*y - run.y).abs() < 1.0) {
                Some((_, line)) => line.push_str(&run.text),
                None => lines.push((run.y, run.text.clone())),
            }
        }
        lines.into_iter().map(|(_, line)| line).collect()
    }

    #[test]
    fn a_template_paragraph_never_ends_with_one_word_alone() {
        let text = "آنچه می‌خواهید بپرسید یادداشت کنید تا هنگام مراجعه چیزی از قلم نیفتد.";
        let mut wrapped = 0;
        for (face, ..) in HEADING_FACES {
            for width in (500..=900).step_by(7) {
                let lines = lines(text, face, 46, width);
                wrapped += usize::from(lines.len() > 1);
                let last = lines.last().unwrap().trim();
                assert!(
                    last.split_whitespace().count() > 1,
                    "{face:?} {width}: {lines:?}"
                );
            }
        }
        assert!(wrapped > 100, "the test must wrap: {wrapped}");
    }

    #[test]
    fn a_half_space_is_never_a_place_to_break() {
        let text = "می‌خواهیم دندان‌پزشکی‌هایمان می‌شناسانندشان";
        for width in (300..=900).step_by(11) {
            for line in lines(text, Face::Vazirmatn, 46, width) {
                let line = line.trim();
                assert!(
                    !line.starts_with('\u{200c}') && !line.ends_with('\u{200c}'),
                    "{width}: {line:?}"
                );
                for word in line.split_whitespace() {
                    assert!(text.split(' ').any(|w| w == word), "{width}: {word:?}");
                }
            }
        }
    }

    /// Filled line by line, this title leaves «می‌کنند» alone on its third.
    #[test]
    fn a_title_does_not_leave_its_last_word_alone() {
        let title = "چرا مشتری‌ها نوبت اینترنتی را بیشتر دوست دارند و استفاده می‌کنند";
        let line = last_line(title);
        assert!(line.trim().contains(' '), "{line:?}");
    }
}
