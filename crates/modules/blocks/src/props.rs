//! The props of the seventeen page blocks, as they were in the kernel's
//! `site/blocks.rs` before UI primitives stage 5a (#670). Each struct is
//! only a schema: `schema_of` turns it into the block's props schema.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Links a visitor can follow: in-page, site-relative, web, e-mail, phone, SMS.
const HREF: &str = "^(#|/|https?://|mailto:|tel:|sms:)";
/// Images: from this site (`/…`) or an HTTPS address (the media library
/// serves uploads from this site).
const IMG: &str = "^(/|https://)";

// --- props ---------------------------------------------------------------
// Flat fields only (no nested objects): the generic editor shows one widget
// per field and one list editor per array. An image is a `*_src` field with
// a matching `*_alt` (alt text is required whenever the image is set, see
// [`block_errors`]).

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "subtitle", "cta_label", "cta_href", "image_src", "image_alt"]))]
pub(crate) struct HeroProps {
    #[schemars(length(min = 1, max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "زیرعنوان"))]
    subtitle: Option<String>,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    cta_label: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمه", "x-widget" = "link"))]
    cta_href: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: Option<String>,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "متن", "x-widget" = "markdown"))]
    markdown: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "body", "href", "image_src", "image_alt", "marker"]))]
struct CardItem {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "توضیح", "x-widget" = "textarea"))]
    body: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند کارت", "x-widget" = "link"))]
    href: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر", "x-widget" = "image"))]
    image_src: Option<String>,
    #[schemars(length(max = 200), extend("x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: Option<String>,
    #[schemars(length(max = 8), extend("x-label" = "نشانگر (مثلاً ۰۱)"))]
    marker: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
pub(crate) struct CardsProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "کارت‌ها"))]
    items: Vec<CardItem>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "target", "submit_label", "fields", "questions"]))]
pub(crate) struct FormProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    /// The intake entity type the form submits to.
    #[schemars(extend("x-label" = "مقصد"))]
    target: String,
    #[serde(default = "default_submit")]
    #[schemars(default = "default_submit", extend("x-translatable" = true, "x-label" = "متن دکمه ارسال"))]
    submit_label: String,
    /// Up to four questions of the owner's own, asked above the message.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 4), extend("x-label" = "پرسش‌های شما"))]
    questions: Vec<Question>,
    /// `compact` only: what the form asks, in this order. `name` and `phone` are always listed; `message` is asked only when listed. `submit` listed puts the button there, else it ends the form. The consent tick is always asked and is not listed. Empty: name and phone in a row, then consent and the button.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 4), extend("x-label" = "خانه‌های فرم", "x-hint" = "فقط در چیدمان فشرده. نام و تلفن همیشه باید باشند؛ تیک رضایت خودش می‌آید."))]
    fields: Vec<Field>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline, extend("x-order" = ["field", "width"]))]
pub(crate) struct Field {
    #[schemars(extend("x-label" = "خانه"))]
    field: FieldName,
    /// `full`: a row of its own. `share`: one row with the `share` fields next to it, while they fit.
    #[serde(default)]
    #[schemars(extend("x-label" = "پهنا"))]
    width: FieldWidth,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["نام", "تلفن", "پیام", "دکمهٔ ارسال"]))]
pub(crate) enum FieldName {
    Name,
    Phone,
    Message,
    Submit,
}

#[derive(Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["یک ردیف کامل", "هم‌ردیف با کناری"]))]
pub(crate) enum FieldWidth {
    #[default]
    Full,
    Share,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline, extend("x-order" = ["label", "kind", "options", "required"]))]
pub(crate) struct Question {
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "پرسش", "x-hint" = "کد ملی، شمارهٔ کارت، اطلاعات سلامت یا مدرک نپرسید؛ پاسخ‌ها مثل پیام درخواست نگه داشته می‌شوند."))]
    label: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع پاسخ"))]
    kind: QuestionKind,
    /// The choices of a `choice` question, one per line; the first eight are offered.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(length(max = 500), extend("x-label" = "گزینه‌ها", "x-widget" = "textarea", "x-show-when" = {"kind": "choice"}, "x-hint" = "برای پرسش چندگزینه‌ای؛ هر گزینه در یک خط، تا هشت گزینه."))]
    options: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پاسخ لازم است"))]
    required: bool,
}

#[derive(Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["نوشتنی", "چندگزینه‌ای"]))]
pub(crate) enum QuestionKind {
    #[default]
    Text,
    Choice,
}

fn default_submit() -> String {
    "ارسال".to_owned()
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "service", "submit_label"]))]
pub(crate) struct BookingProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    /// A service id: fixes the service, so the visitor skips step one.
    #[schemars(extend("x-label" = "خدمت ثابت", "x-hint" = "خالی: بازدیدکننده خدمت را خودش انتخاب می‌کند."))]
    service: Option<String>,
    #[serde(default = "default_booking_submit")]
    #[schemars(default = "default_booking_submit", extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    submit_label: String,
}

fn default_booking_submit() -> String {
    "گرفتن نوبت".to_owned()
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "markdown", "image_src", "image_alt", "cta_label", "cta_href"]))]
pub(crate) struct ImageTextProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن", "x-widget" = "markdown"))]
    markdown: String,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    cta_label: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمه", "x-widget" = "link"))]
    cta_href: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["image_src", "image_alt", "caption"]))]
pub(crate) struct ImageProps {
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["image_src", "image_alt", "caption"]))]
struct GalleryItem {
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
pub(crate) struct GalleryProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 24), extend("x-label" = "تصویرها"))]
    items: Vec<GalleryItem>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "description", "price"]))]
struct ServiceItem {
    #[schemars(length(min = 1, max = 120), extend("x-translatable" = true, "x-label" = "نام خدمت"))]
    name: String,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "توضیح"))]
    description: Option<String>,
    /// Free text, so "از ۲ میلیون تومان" or "تماس بگیرید" fit.
    #[schemars(length(max = 60), extend("x-translatable" = true, "x-label" = "قیمت"))]
    price: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "intro", "items", "note"]))]
pub(crate) struct ServicesProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "مقدمه"))]
    intro: Option<String>,
    #[schemars(length(min = 1, max = 30), extend("x-label" = "خدمات"))]
    items: Vec<ServiceItem>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت پایانی"))]
    note: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "role", "photo_src", "photo_alt", "bio"]))]
struct TeamMember {
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "نام"))]
    name: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "سمت یا تخصص"))]
    role: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی عکس", "x-widget" = "image"))]
    photo_src: Option<String>,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح عکس برای نابینایان"))]
    photo_alt: Option<String>,
    #[schemars(length(max = 400), extend("x-translatable" = true, "x-label" = "معرفی کوتاه"))]
    bio: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
pub(crate) struct TeamProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 24), extend("x-label" = "افراد"))]
    items: Vec<TeamMember>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["quote", "name", "detail"]))]
struct Testimonial {
    #[schemars(length(min = 1, max = 600), extend("x-translatable" = true, "x-label" = "متن نظر"))]
    quote: String,
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "نام"))]
    name: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "توضیح (مثلاً نوع خدمت)"))]
    detail: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
pub(crate) struct TestimonialsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "نظرها"))]
    items: Vec<Testimonial>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["question", "answer"]))]
struct FaqEntry {
    #[schemars(length(min = 1, max = 300), extend("x-translatable" = true, "x-label" = "پرسش", "x-widget" = "text"))]
    question: String,
    #[schemars(length(min = 1, max = 4000), extend("x-translatable" = true, "x-label" = "پاسخ", "x-widget" = "markdown"))]
    answer: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
pub(crate) struct FaqProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 30), extend("x-label" = "پرسش‌ها"))]
    items: Vec<FaqEntry>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HoursRow {
    #[schemars(length(min = 1, max = 60), extend("x-translatable" = true, "x-label" = "روزها"))]
    days: String,
    /// Free text: "۹ تا ۱۳ و ۱۶ تا ۲۰", "تعطیل".
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "ساعت‌ها"))]
    hours: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "rows", "note"]))]
pub(crate) struct HoursProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 14), extend("x-label" = "ردیف‌ها"))]
    rows: Vec<HoursRow>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت (مثلاً تعطیلات رسمی)"))]
    note: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "title", "address", "phone", "mobile", "email", "bale", "map_href", "note"
]))]
pub(crate) struct ContactProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "نشانی"))]
    address: Option<String>,
    #[schemars(regex(pattern = "^[0-9+\\- ]{4,20}$"), extend("x-label" = "تلفن ثابت"))]
    phone: Option<String>,
    #[schemars(regex(pattern = "^[0-9+\\- ]{4,20}$"), extend("x-label" = "تلفن همراه"))]
    mobile: Option<String>,
    #[schemars(regex(pattern = "^[^@\\s]+@[^@\\s]+$"), extend("x-label" = "ایمیل"))]
    email: Option<String>,
    /// A Bale address (`https://ble.ir/…`).
    #[schemars(regex(pattern = "^https://ble\\.ir/"), extend("x-label" = "پیوند بله"))]
    bale: Option<String>,
    /// Link out to a map service; no map tiles are embedded.
    #[schemars(regex(pattern = "^https://"), extend("x-label" = "پیوند نقشه (نشان، بلد و …)"))]
    map_href: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت"))]
    note: Option<String>,
}

/// What a button does; picks its icon and how assistive tech names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["تماس تلفنی", "پیامک", "بله", "ایمیل", "پیوند"]))]
enum ActionKind {
    Call,
    Sms,
    Bale,
    Email,
    Link,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "kind", "href"]))]
struct ActionButton {
    #[schemars(length(min = 1, max = 40), extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    label: String,
    #[schemars(extend("x-label" = "نوع"))]
    kind: ActionKind,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند (tel:، sms:، ble.ir و …)", "x-widget" = "link"))]
    href: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "text", "buttons"]))]
pub(crate) struct ActionsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "متن"))]
    text: Option<String>,
    #[schemars(length(min = 1, max = 4), extend("x-label" = "دکمه‌ها"))]
    buttons: Vec<ActionButton>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["before_src", "before_alt", "after_src", "after_alt", "caption"]))]
struct BeforeAfterPair {
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر قبل", "x-widget" = "image"))]
    before_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر قبل"))]
    before_alt: String,
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر بعد", "x-widget" = "image"))]
    after_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر بعد"))]
    after_alt: String,
    #[schemars(length(max = 160), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct BeforeAfterProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "نمونه‌ها"))]
    items: Vec<BeforeAfterPair>,
}

/// One fact: a term and its value (the `facts` block).
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["term", "value", "href"]))]
struct Fact {
    #[schemars(length(min = 1, max = 60), extend("x-translatable" = true, "x-label" = "عنوان"))]
    term: String,
    /// Plain text, never markup.
    #[schemars(length(min = 1, max = 300), extend("x-translatable" = true, "x-label" = "مقدار", "x-widget" = "textarea"))]
    value: String,
    /// The same link the `button` block takes.
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند (tel:، mailto:، sms: یا نشانی در سایت)", "x-widget" = "link"))]
    href: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items", "note"]))]
pub(crate) struct FactsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "تیتر"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 24), extend("x-label" = "موردها"))]
    items: Vec<Fact>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت"))]
    note: Option<String>,
}

fn default_count() -> u32 {
    3
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PostsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[serde(default = "default_count")]
    #[schemars(default = "default_count", range(min = 1, max = 12), extend("x-label" = "تعداد"))]
    count: u32,
}
