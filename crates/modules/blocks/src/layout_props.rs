//! The props of the layout primitives (UI primitives stage 5b, #670; the
//! plain `paragraph` leaf since stage 5d).
//! A container's look is its style (named steps of the site's scales), not
//! its props: only a box has one prop, its decorative backdrop.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Links a visitor can follow: in-page, site-relative, web, e-mail, phone, SMS.
const HREF: &str = "^(#|/|https?://|mailto:|tel:|sms:)";
/// A path on this site only (`/media/<id>`, `/static/...`): no foreign host,
/// and no quote or bracket that could leave `url('...')` (decision B8).
const SITE_PATH: &str = "^/[A-Za-z0-9/._-]{1,200}$";

/// A block with no props (a stack, a grid, a divider).
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NoProps {}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "edge", "dots"]))]
pub(crate) struct RailProps {
    #[schemars(
        length(min = 1, max = 120),
        extend("x-translatable" = true, "x-label" = "نام ردیف (برای صفحه‌خوان)")
    )]
    label: String,
    #[schemars(extend("x-label" = "لبهٔ ردیف"))]
    edge: Option<RailEdge>,
    /// Dots under the row, one for each tile; on by default in the `slider`
    /// variant, off in the plain row. They need a browser that draws them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "نقطه‌های پایین ردیف"))]
    dots: Option<bool>,
}

/// Where a rail's scrolling area ends.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["داخل صفحه", "تا لبهٔ صفحه"]))]
pub(crate) enum RailEdge {
    Contained,
    Bleed,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoxProps {
    /// Decorative: drawn as a background with no alt text. A box that sets
    /// it must set the inverse surface and a scrim (the kernel's layout check).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        regex(pattern = SITE_PATH),
        extend("x-label" = "تصویر زمینه (تزئینی)", "x-widget" = "image")
    )]
    backdrop: Option<String>,
}

/// A device drawn around its children: a picture of a site.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "address", "chip", "note", "tone"]))]
pub(crate) struct FrameProps {
    /// What the picture shows: the frame's accessible name.
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "این تصویر چه چیزی را نشان می‌دهد")
    )]
    label: String,
    /// The browser's address line, drawn left to right; a phone has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 60), extend("x-label" = "نشانی در نوار مرورگر"))]
    address: Option<String>,
    /// On a stage that lets the visitor choose: this frame's short chip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 24),
        extend("x-translatable" = true, "x-label" = "برچسب دکمهٔ انتخاب")
    )]
    chip: Option<String>,
    /// On a stage that lets the visitor choose: one sentence shown with this frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 140),
        extend("x-translatable" = true, "x-label" = "یک جمله برای همین قاب")
    )]
    note: Option<String>,
    /// On a stage that lets the visitor choose: one of the site's tones, the
    /// colour of this frame's chip, sentence and ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^tone-[1-6]$"), extend("x-label" = "رنگ این قاب"))]
    tone: Option<String>,
}

/// How a stage arranges its frames.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پنکه‌ای: میانی جلو، بقیه کج و عقب‌تر"]))]
pub(crate) enum Arrange {
    #[default]
    Fan,
}

/// What stands behind a stage's frames.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["نوارهای رنگی کج"]))]
pub(crate) enum Ground {
    Stripes,
}

/// Several device frames stood on one stage, the middle one in front.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "arrange", "choose", "ground"]))]
pub(crate) struct StageProps {
    /// What the whole stage shows: its one accessible name.
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "این صحنه چه چیزی را نشان می‌دهد")
    )]
    label: String,
    /// How the frames stand: only `fan` for now.
    #[serde(default)]
    #[schemars(extend("default" = "fan", "x-label" = "چیدمان"))]
    arrange: Arrange,
    /// Let the visitor choose which frame stands in front: a real radio group of
    /// the frames' chips; the sentence and the colour follow the choice. No script.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "انتخاب قاب توسط بازدیدکننده"))]
    choose: Option<bool>,
    /// What stands behind the frames: `stripes`, hard-edged skewed bands, one for
    /// each frame in its tone (the site's own colours); with `choose` the chosen
    /// frame's band is the strong one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "زمینهٔ پشت قاب‌ها"))]
    ground: Option<Ground>,
}

fn level_two() -> u8 {
    2
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["text", "level", "href"]))]
pub(crate) struct HeadingProps {
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "متن تیتر")
    )]
    text: String,
    #[serde(default = "level_two")]
    #[schemars(
        default = "level_two",
        range(min = 1, max = 4),
        extend(
            "enum" = [1, 2, 3, 4],
            "x-label" = "سطح تیتر",
            "x-labels" = ["تیتر اصلی صفحه", "تیتر بخش", "تیتر زیربخش", "تیتر کوچک"]
        )
    )]
    level: u8,
    /// Optional: the heading's text links here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند تیتر", "x-widget" = "link"))]
    href: Option<String>,
}

// UI primitives stage 5d.
/// Plain text, never read as Markdown: an owner's "1." or "#" stays as
/// written. Its variant gives it a meaning.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["text", "href"]))]
pub(crate) struct ParagraphProps {
    #[schemars(
        length(min = 1, max = 2000),
        extend("x-translatable" = true, "x-label" = "متن", "x-widget" = "textarea")
    )]
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند", "x-widget" = "link"))]
    href: Option<String>,
}

/// The names of the shared icon set (`design/icons/icons.json`): the only
/// drawings an icon may name.
fn icon_names(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let set: serde_json::Value =
        serde_json::from_str(include_str!("../../../../design/icons/icons.json"))
            .expect("design/icons/icons.json is JSON");
    // The block draws the regular weight only, so a name drawn only filled or
    // duotone is not offered.
    let regular = |icon: &serde_json::Value| {
        icon["weights"]
            .as_array()
            .is_none_or(|w| w.iter().any(|w| w == "regular"))
    };
    let names: Vec<&str> = set["icons"]
        .as_object()
        .map(|icons| {
            let drawn = icons.iter().filter(|(_, icon)| regular(icon));
            drawn.map(|(name, _)| name.as_str()).collect()
        })
        .unwrap_or_default();
    schemars::json_schema!({ "type": "string", "enum": names })
}

/// The generated drawings' names: the only ones a drawing may name.
fn drawing_names(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let set: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../themes/default/static/drawings.json"
    ))
    .expect("drawings.json is JSON");
    let names: Vec<&str> = set
        .as_object()
        .map(|all| all.keys().map(String::as_str).collect())
        .unwrap_or_default();
    schemars::json_schema!({ "type": "string", "enum": names })
}

/// One drawing from the shared set, by name. It takes the size and colour
/// of the text around it.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "label"]))]
pub(crate) struct IconProps {
    #[schemars(schema_with = "icon_names", extend("x-label" = "نشانه"))]
    name: String,
    /// What a screen reader says for it; without one the icon is decoration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 80),
        extend("x-translatable" = true, "x-label" = "نام نشانه برای صفحه‌خوان")
    )]
    label: Option<String>,
}

/// What a line of a marked list means; it draws the marker and is read aloud.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["انجام شده", "بعداً", "شامل نیست"]))]
pub(crate) enum Mark {
    Done,
    Later,
    NotIncluded,
}

/// One line of a `marks` block.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["text", "mark", "icon", "says"]))]
pub(crate) struct MarkItem {
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "نوشتهٔ سطر")
    )]
    text: String,
    #[schemars(extend("x-label" = "وضعیت"))]
    mark: Mark,
    /// Drawn instead of the mark's own marker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "icon_names", extend("x-label" = "نشانهٔ دیگر"))]
    icon: Option<String>,
    /// What a screen reader says before the line, instead of the mark's word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 60),
        extend("x-translatable" = true, "x-label" = "معنای نشانه برای صفحه‌خوان")
    )]
    says: Option<String>,
}

/// Lines that each carry a marker.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "items"]))]
pub(crate) struct MarksProps {
    /// The list's accessible name; leave it out when a heading above says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "نام فهرست برای نابینایان")
    )]
    label: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "سطرها"))]
    items: Vec<MarkItem>,
}

/// When a drawing plays.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(extend("x-labels" = ["با باز شدن صفحه", "وقتی دیده شد"]))]
pub(crate) enum DrawingStart {
    Load,
    View,
}

/// How fast a drawing draws itself.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(extend("x-labels" = ["تند", "آرام"]))]
pub(crate) enum DrawingPace {
    Brisk,
    Calm,
}

/// One step of a `steps` block.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "text"]))]
pub(crate) struct StepItem {
    #[schemars(
        length(min = 1, max = 60),
        extend("x-translatable" = true, "x-label" = "عنوان گام")
    )]
    title: String,
    #[schemars(
        length(min = 1, max = 200),
        extend("x-translatable" = true, "x-label" = "توضیح", "x-widget" = "textarea")
    )]
    text: Option<String>,
}

/// Numbered steps that light as the visitor scrolls.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "items"]))]
pub(crate) struct StepsProps {
    /// The list's accessible name; leave it out when a heading above says it.
    #[schemars(
        length(min = 1, max = 160),
        extend("x-translatable" = true, "x-label" = "نام فهرست برای نابینایان")
    )]
    label: Option<String>,
    #[schemars(length(min = 2, max = 6), extend("x-label" = "گام‌ها"))]
    items: Vec<StepItem>,
}

/// One drawing that draws itself, by name.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "label", "start", "pace"]))]
pub(crate) struct DrawingProps {
    #[schemars(schema_with = "drawing_names", extend("x-label" = "نقاشی"))]
    name: String,
    /// What a screen reader says for it; without one the drawing is decoration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(max = 120),
        extend("x-translatable" = true, "x-label" = "نام نقاشی برای صفحه‌خوان")
    )]
    label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend(
        "x-label" = "آغاز حرکت",
        "x-hint" = "«وقتی دیده شد» همراه پیمایش کشیده می‌شود و با برگشتن به بالا پاک می‌شود. «با باز شدن صفحه» یک بار پخش می‌شود و می‌ماند؛ در اولین بخش صفحه همین را بگذارید. اگر انتخاب نشود، در اولین بخش با باز شدن صفحه است و پایین‌تر همراه پیمایش."
    ))]
    start: Option<DrawingStart>,
    /// Absent means calm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "سرعت"))]
    pace: Option<DrawingPace>,
}

/// How much of a badge is filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پر", "نیمه", "دورخط"]))]
enum BadgeFill {
    Full,
    Half,
    Outline,
}

fn full() -> BadgeFill {
    BadgeFill::Full
}

/// A small label.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["text", "href", "fill"]))]
pub(crate) struct BadgeProps {
    #[schemars(
        length(min = 1, max = 40),
        extend("x-translatable" = true, "x-label" = "متن")
    )]
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند", "x-widget" = "link"))]
    href: Option<String>,
    #[serde(default = "full")]
    #[schemars(default = "full", extend("x-label" = "پرشدگی"))]
    fill: BadgeFill,
}

// `primary` is filled with the accent colour, `brand` with the site's primary
// colour in the brand band's checked pair. No `///` on a variant: the schema
// would then lose its `enum`.
/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پررنگ", "رنگ اصلی سایت", "آرام"]))]
enum ButtonKind {
    Primary,
    Brand,
    Quiet,
}

fn primary() -> ButtonKind {
    ButtonKind::Primary
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "href", "kind"]))]
pub(crate) struct ButtonProps {
    #[schemars(
        length(min = 1, max = 60),
        extend("x-translatable" = true, "x-label" = "متن دکمه")
    )]
    label: String,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمه", "x-widget" = "link"))]
    href: String,
    #[serde(default = "primary")]
    #[schemars(default = "primary", extend("x-label" = "نمای دکمه"))]
    kind: ButtonKind,
}

/// A colour of the site for a palette choice: its own for that role, or one
/// of the six tones of its palette.
const PALETTE_TONE: &str = "^(own|tone-[1-6])$";

/// One palette a visitor may try (`palettes`): a name and two colours the
/// site already has, named, never written as a value.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "primary", "accent"]))]
pub(crate) struct PaletteChoice {
    #[schemars(
        length(min = 1, max = 24),
        extend("x-translatable" = true, "x-label" = "نام")
    )]
    name: String,
    #[schemars(
        regex(pattern = PALETTE_TONE),
        extend(
            "x-label" = "رنگ اصلی",
            "x-hint" = "own یعنی رنگ اصلی خود سایت؛ یا یکی از رنگ‌های ۱ تا ۶ سایت: tone-1 تا tone-6."
        )
    )]
    primary: String,
    #[schemars(
        regex(pattern = PALETTE_TONE),
        extend(
            "x-label" = "رنگ تأکید",
            "x-hint" = "own یعنی رنگ تأکید خود سایت؛ یا یکی از رنگ‌های ۱ تا ۶ سایت: tone-1 تا tone-6."
        )
    )]
    accent: String,
}

/// A few swatches that repaint the page, for this page only.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "choices"]))]
pub(crate) struct PalettesProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(max = 80),
        extend("x-translatable" = true, "x-label" = "عنوان")
    )]
    title: Option<String>,
    #[schemars(length(min = 2, max = 6), extend("x-label" = "رنگ‌بندی‌ها"))]
    choices: Vec<PaletteChoice>,
}
