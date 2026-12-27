//! The layout primitives (UI primitives stage 5b, #670): three containers
//! that hold any page block (`stack`, `grid`, `box`) and small leaves
//! (`heading`, `button`, `divider`; `paragraph` since stage 5d; `icon`). A container's own style keys are named
//! steps of the site's scales; the kernel checks them and the server turns
//! them into CSS (only what a page uses).

use crate::layout_props::*;
use crate::schema_of;
use karb_core::sdk::{Accepts, BlockData, BlockDef, Layout, Slot, Variant};

fn one(tpl: &'static str, hint: &'static str, desc: &'static str) -> &'static [Variant] {
    Box::leak(Box::new([Variant {
        id: "default",
        label: "معمولی",
        hint,
        description: desc,
        template: tpl,
        deprecated: false,
    }]))
}

fn variant(
    id: &'static str,
    label: &'static str,
    tpl: &'static str,
    hint: &'static str,
    description: &'static str,
) -> Variant {
    Variant {
        id,
        label,
        hint,
        description,
        template: tpl,
        deprecated: false,
    }
}

/// A text leaf: it takes `size`, how large its text is drawn.
const SIZED: Layout = Layout {
    accepts: Accepts::Nothing,
    style: &["size"],
};

/// A heading: `size`, and `text_fill`, its letters filled with a blend.
const HEADED: Layout = Layout {
    accepts: Accepts::Nothing,
    style: &["size", "text_fill"],
};

fn container(style: &'static [&'static str]) -> Layout {
    Layout {
        accepts: Accepts::PageBlocks,
        style,
    }
}

/// The entries, in catalogue order, all in group `layout`.
pub(crate) fn defs() -> Vec<BlockDef> {
    let def = |type_, label, hint, icon, description, schema, variants, layout| BlockDef {
        type_,
        label,
        hint,
        icon,
        group: "layout",
        description,
        schema,
        variants,
        slot: Slot::Page,
        version: 1,
        data: BlockData::NONE,
        layout,
    };
    vec![
        def(
            "stack",
            "پشته",
            "بلوک‌ها زیر هم یا کنار هم.",
            "list-checks",
            "A container: its blocks one under another (direction column) or side by side, wrapping (direction row). Style: direction, gap, align, justify; direction, align and justify may change by screen ({base, tablet, desktop}).",
            schema_of::<NoProps>(),
            one(
                "blocks/stack.html",
                "بلوک‌ها پشت سر هم.",
                "Blocks in a row or a column.",
            ),
            container(&[
                "direction",
                "gap",
                "align",
                "justify",
                "sequence",
                "connector",
            ]),
        ),
        def(
            "grid",
            "شبکه",
            "بلوک‌ها در چند ستون.",
            "columns",
            "A container: its blocks in equal columns (columns 1 to 6, may change by screen), or in two unequal columns from the tablet screen up (tracks start_wide or end_wide; not with columns). One column on phones unless columns says otherwise. flow (normal or reverse, may change by screen) puts its blocks in the reverse order on the screens named: one picture can stand above the words on a phone and beside them on a tablet. A direct child of a grid may take span (1, 2, 3, 4, full) and span_rows (1, 2), each may change by screen, to be wider or taller than its neighbours; wider than the grid has on that screen is limited to the grid's columns.",
            schema_of::<NoProps>(),
            one(
                "blocks/grid.html",
                "بلوک‌ها در ستون‌ها.",
                "Blocks in columns.",
            ),
            container(&[
                "columns",
                "tracks",
                "gap",
                "align",
                "flow",
                "sequence",
                "connector",
            ]),
        ),
        def(
            "rail",
            "ردیف کشیدنی",
            "بلوک‌ها در یک ردیف که با کشیدن ورق می‌خورد.",
            "columns",
            "A container: its blocks in one row the visitor scrolls sideways, with the start of the next one in view. label names the row for a screen reader. Style: columns (1 to 6, may change by screen: how many are in view), gap, align. edge bleed lets the row run to both edges of the screen (only directly in a section). Not for a list that must be seen whole.",
            schema_of::<RailProps>(),
            Box::leak(Box::new([
                variant(
                    "default",
                    "ردیف",
                    "blocks/rail.html",
                    "یک ردیف کشیدنی.",
                    "A row scrolled sideways, several tiles in view.",
                ),
                variant(
                    "slider",
                    "اسلایدر",
                    "blocks/rail.html",
                    "یک اسلاید در هر نما، با نقطه‌ها.",
                    "One slide in view at a time, snapping, with dots under it (`dots` is a setting). Where the browser draws arrows they sit over the slide's two sides; where it does not, about 8% of the next slide shows. Each slide is any block, usually a box with a backdrop picture, a scrim and text over it, or a surface. Nothing moves by itself; `columns` is ignored.",
                ),
            ])),
            container(&["columns", "gap", "align"]),
        ),
        def(
            "box",
            "کادر",
            "یک کادر با زمینه، فاصله و گوشهٔ گرد.",
            "squares",
            "A container drawn as a panel: a surface colour, inner room (pad, may change by screen), rounded corners, a least height (half, tall or the whole screen), justify, which places its content from the top, in the middle, at the bottom or spread, and an optional decorative backdrop image from this site, which needs surface inverse and a scrim so its text stays readable.",
            schema_of::<BoxProps>(),
            Box::leak(Box::new([
                variant(
                    "default",
                    "معمولی",
                    "blocks/box.html",
                    "یک کادر.",
                    "A panel holding blocks.",
                ),
                variant(
                    "card",
                    "کارت",
                    "blocks/box.html",
                    "یک کارت، به شیوهٔ کارت‌های سایت.",
                    "A panel drawn as one of the site's cards (the look's card style).",
                ),
                variant(
                    "banner",
                    "بنر",
                    "blocks/box.html",
                    "یک بنر، به شیوهٔ بنر بالای صفحه.",
                    "A panel drawn as the site's opening banner (the look's hero style).",
                ),
            ])),
            container(&[
                "surface", "pad", "radius", "height", "scrim", "shadow", "gap", "align", "justify",
                "sequence",
            ]),
        ),
        def(
            "frame",
            "قاب دستگاه",
            "تصویری از یک سایت، در قاب مرورگر یا گوشی.",
            "device-mobile",
            "A device drawn around its children, as a picture of a site: a browser window (a top bar with an address line) or a phone. Its content is shown and never used: nothing inside can be clicked, focused or submitted, and the whole frame is one image named by `label`. Put one image (a screenshot) in it, or a small tree of box, heading, paragraph and grid. Its size comes from its column; `align` places a phone at the start, the middle or the end.",
            schema_of::<FrameProps>(),
            Box::leak(Box::new([
                variant(
                    "browser",
                    "مرورگر",
                    "blocks/frame.html",
                    "پنجرهٔ مرورگر با نوار نشانی.",
                    "A browser window: a top bar with three dots and an address line.",
                ),
                variant(
                    "phone",
                    "گوشی",
                    "blocks/frame.html",
                    "یک گوشی با بدنهٔ گرد.",
                    "A phone: a rounded body with a notch, one fixed width, never wider than its column.",
                ),
            ])),
            container(&["align"]),
        ),
        def(
            "stage",
            "صحنه",
            "سه یا پنج قاب گوشی روی یک صحنه، میانی در جلو.",
            "device-mobile",
            "Three or five `frame` blocks (a picture of a site each) stood on one stage as a fan: the middle one in front and upright, the others leaning outward, dropped a little and behind it, by their distance to the middle. The lean, drop, depth and the one entrance are the platform's, never page values. Only `frame` children are drawn, at most five; with an even count the middle is the later of the two central ones. A labelled group (each frame keeps its own label); below the tablet screen a snapping row of the frames, the middle one drawn first: a frame holds nothing one can tab to (its content is inert), so the drawing order never changes the tab order. Use three or five.",
            schema_of::<StageProps>(),
            one(
                "blocks/stage.html",
                "چند قاب گوشی روی یک صحنه.",
                "Device frames stood on one stage, the middle one in front.",
            ),
            container(&[]),
        ),
        def(
            "heading",
            "تیتر",
            "یک تیتر کوتاه، برای آغاز یک بخش.",
            "article",
            "One heading line, level 1 to 4 (1 is the page's main heading, use it once when the page has no hero); its text may link somewhere (href).",
            schema_of::<HeadingProps>(),
            one("blocks/heading.html", "یک تیتر.", "A heading."),
            HEADED,
        ),
        def(
            "button",
            "دکمه",
            "یک دکمه با یک پیوند.",
            "arrow-forward",
            "One button that links somewhere: a label, a link and its kind: primary (the accent colour), brand (the site's primary colour) or quiet.",
            schema_of::<ButtonProps>(),
            one(
                "blocks/button.html",
                "یک دکمه.",
                "A link drawn as a button.",
            ),
            SIZED,
        ),
        def(
            "divider",
            "خط جداکننده",
            "یک خط نازک میان دو تکه.",
            "menu",
            "A thin line that separates what comes before it from what comes after.",
            schema_of::<NoProps>(),
            one("blocks/divider.html", "یک خط.", "A thin rule."),
            Layout::LEAF,
        ),
        def(
            "icon",
            "نشانه",
            "یک نشانهٔ کوچک از مجموعهٔ نشانه‌های سایت.",
            "image",
            "One small drawing from the shared icon set, named by `name`; it takes the size and colour of the text around it; style `size` draws it larger. `label` is its accessible name; leave it out when the icon only decorates.",
            schema_of::<IconProps>(),
            one(
                "blocks/icon.html",
                "یک نشانه.",
                "An icon from the shared set.",
            ),
            SIZED,
        ),
        def(
            "marks",
            "فهرست نشانه‌دار",
            "چند سطر، هر کدام با نشانهٔ «انجام شده»، «بعداً» یا «شامل نیست».",
            "list-checks",
            "A list with a marker on each line (`items`, one to twelve): each has `text` and `mark`: done, later or not_included, which draws the marker (a full check, an empty circle, a crossed-out circle) and is read aloud to a screen reader in the site's language. `icon` draws a drawing of the shared set instead (a tooth, scissors); `says` then replaces the spoken word.",
            schema_of::<MarksProps>(),
            one(
                "blocks/marks.html",
                "سطرهای نشانه‌دار.",
                "Lines with a marker each.",
            ),
            Layout::LEAF,
        ),
        def(
            "drawing",
            "نقاشی متحرک",
            "یک نقاشی خطی که یک بار خودش کشیده می‌شود.",
            "image",
            "A small picture of strokes and shapes, named by `name`, that draws itself once and rests, in the site's own colours. `label` says what it shows; leave it out when it only decorates. `start` load plays it as the page opens (use it on the first screen); view (the default) plays it as it comes into view. `pace` brisk or calm (the default) sets how fast it draws. `start` load plays once on opening and rests; view draws along with the scroll and undraws on the way back; unset is load in the first section and view below.",
            schema_of::<DrawingProps>(),
            one("blocks/drawing.html", "یک نقاشی.", "A drawing."),
            Layout::LEAF,
        ),
        def(
            "steps",
            "گام‌ها",
            "دو تا شش گام شماره‌دار که با پایین رفتن صفحه یکی‌یکی روشن می‌شوند.",
            "list-numbers",
            "Two to six numbered steps (`items`, each a `title` and an optional `text`) that light one after another as the visitor scrolls down: a numbered badge and a line to the next step. Four or fewer stand in a row on a wide screen; more, and a phone, stand in a column. Where the browser cannot follow the scroll, with reduced motion and in print, every step is lit. Nothing moves by itself.",
            schema_of::<StepsProps>(),
            one(
                "blocks/steps.html",
                "گام‌های شماره‌دار.",
                "Numbered steps that light as you scroll.",
            ),
            Layout::LEAF,
        ),
        def(
            "palettes",
            "رنگ‌بندی",
            "چند نمونه رنگ که با یک ضربه رنگ‌های همین صفحه را عوض می‌کنند.",
            "sun",
            "A few swatches: a tap repaints the page in one of two to six palettes, for this page only (a reload or leaving it returns the site's own), with no script. Sections painted with one of the site's tones or blends keep those colours, so a page built from them changes little; one block to a page; not drawn in print or forced colours. Each palette names a primary and an accent colour the site already has (`own`, or `tone-1` to `tone-6` of its palette), never a colour value. A browser that cannot do it does not draw the block; the site's own palette is always the first choice.",
            schema_of::<PalettesProps>(),
            one(
                "blocks/palettes.html",
                "چند رنگ‌بندی برای انتخاب.",
                "Swatches that repaint the page.",
            ),
            Layout::LEAF,
        ),
        def(
            "paragraph",
            "بند",
            "یک بند نوشتهٔ ساده.",
            "article",
            "Plain text, never read as Markdown: a subtitle, a description, a name, a price or a small marker; its variant says which. Its text may link somewhere (href).",
            schema_of::<ParagraphProps>(),
            Box::leak(Box::new([
                variant(
                    "default",
                    "معمولی",
                    "blocks/paragraph.html",
                    "نوشتهٔ معمولی.",
                    "Body text.",
                ),
                variant(
                    "muted",
                    "کم‌رنگ",
                    "blocks/paragraph.html",
                    "نوشتهٔ فرعی و کم‌رنگ.",
                    "Secondary text, quieter.",
                ),
                variant(
                    "lead",
                    "درشت",
                    "blocks/paragraph.html",
                    "جملهٔ آغازین، درشت‌تر.",
                    "A larger opening line, such as a subtitle.",
                ),
                variant(
                    "strong",
                    "پررنگ",
                    "blocks/paragraph.html",
                    "نوشتهٔ پررنگ، مثل یک نام.",
                    "Strong text, such as a name.",
                ),
                variant(
                    "price",
                    "قیمت",
                    "blocks/paragraph.html",
                    "یک قیمت.",
                    "A price.",
                ),
                variant(
                    "marker",
                    "نشانگر",
                    "blocks/paragraph.html",
                    "یک نشانگر کوتاه، مثل ۰۱.",
                    "A short marker, such as 01.",
                ),
            ])),
            SIZED,
        ),
        def(
            "badge",
            "نشان",
            "یک برچسب یا شمارهٔ کوچک.",
            "check-circle",
            "A small label of up to 40 characters that may link somewhere (href). Its variant says its shape: a pill, a number circle or a larger sticker. fill is full, half or outline; style may take size and surface.",
            schema_of::<BadgeProps>(),
            Box::leak(Box::new([
                variant(
                    "default",
                    "برچسب",
                    "blocks/badge.html",
                    "یک برچسب کوچک.",
                    "A pill holding a short label.",
                ),
                variant(
                    "number",
                    "شماره",
                    "blocks/badge.html",
                    "یک شماره در دایره.",
                    "A number in a circle.",
                ),
                variant(
                    "sticker",
                    "برجسته",
                    "blocks/badge.html",
                    "یک نشان بزرگ‌تر.",
                    "A larger mark, such as a word that must stand out.",
                ),
            ])),
            Layout {
                accepts: Accepts::Nothing,
                style: &["size", "surface"],
            },
        ),
    ]
}
