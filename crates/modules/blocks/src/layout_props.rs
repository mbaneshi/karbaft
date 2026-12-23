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
#[schemars(extend("x-order" = ["label", "edge"]))]
pub(crate) struct RailProps {
    #[schemars(
        length(min = 1, max = 120),
        extend("x-translatable" = true, "x-label" = "نام ردیف (برای صفحه‌خوان)")
    )]
    label: String,
    #[schemars(extend("x-label" = "لبهٔ ردیف"))]
    edge: Option<RailEdge>,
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

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پررنگ", "کم‌رنگ"]))]
enum ButtonKind {
    Primary,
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
