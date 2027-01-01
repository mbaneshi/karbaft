//! The base block catalogue: the page blocks every site has (eighteen, and
//! since UI primitives stage 5b the six layout primitives), as data
//! the kernel checks at install (UI primitives stage 5a, #670). The templates
//! are the theme's (`themes/default/blocks/`); this crate only describes them.
//!
//! **Shipped variants are immutable in look** (spec Part 2): a redesign is a
//! new variant; a released one changes only for bug, accessibility,
//! performance or security fixes. Variants are never removed while a page
//! may use one; `deprecated` hides one from the catalogue instead.

mod layout;
mod layout_props;
mod props;

use karb_core::sdk::catalogue::Catalogue;
use karb_core::sdk::{
    BlockAct, BlockData, BlockDef, BlockRead, Layout, ModuleBlock, Slot, Value, Variant,
};
use props::*;
use schemars::JsonSchema;

/// Version 2 of eight layout blocks as pieces built from the layout
/// primitives (UI primitives stage 5d): the same props as the block, a look
/// that is data. Data only: the kernel builds each from its block and checks
/// it when the catalogue installs.
const PIECES: [&str; 8] = [
    include_str!("pieces/hero.json"),
    include_str!("pieces/cards.json"),
    include_str!("pieces/image_text.json"),
    include_str!("pieces/services.json"),
    include_str!("pieces/team.json"),
    include_str!("pieces/testimonials.json"),
    include_str!("pieces/actions.json"),
    include_str!("pieces/before_after.json"),
];

/// Purpose groups of the page blocks, in catalogue order: `(id, label)`.
pub const GROUPS: [(&str, &str); 6] = [
    ("intro", "معرفی"),
    ("content", "محتوا"),
    ("media", "تصویر"),
    ("trust", "اعتماد"),
    ("contact", "تماس و اقدام"),
    ("layout", "چیدمان"),
];

fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).expect("schema serializes")
}

macro_rules! variants {
    ($($id:literal, $label:literal, $tpl:literal, $hint:literal, $desc:literal);+ $(;)?) => {
        &[$(Variant { id: $id, label: $label, template: $tpl, hint: $hint, description: $desc, deprecated: false }),+]
    };
}

/// The page blocks, their groups and sample props, in catalogue order.
pub fn catalogue() -> Catalogue {
    let fixtures: Value =
        serde_json::from_str(include_str!("fixtures.json")).expect("fixtures parse");
    let defs = vec![
        BlockDef {
            type_: "hero",
            label: "بنر بالای صفحه",
            hint: "عنوان بزرگ و دکمهٔ اصلی، در آغاز صفحه.",
            icon: "megaphone",
            group: "intro",
            description: "The opening of a page: one big heading (the page's h1), a short subtitle and an optional call-to-action button. Use once, first on the page.",
            schema: schema_of::<HeroProps>(),
            variants: variants![
                "centered", "وسط‌چین", "blocks/hero.html", "عنوان و دکمه وسط، روی کادر.", "Heading and button centred on a raised panel; the classic opening.";
                "split", "با تصویر", "blocks/hero.html", "متن یک طرف، تصویر طرف دیگر.", "Text on the start side, an image on the end side (stacked on phones). Needs an image.";
                "plain", "ساده", "blocks/hero.html", "متن ساده از راست، بدون کادر.", "Start-aligned text with no panel, for quiet, text-led sites.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "text",
            label: "متن",
            hint: "چند بند نوشته، با تیتر و فهرست.",
            icon: "article",
            group: "content",
            description: "Free text in Markdown: paragraphs, subheadings, lists, links and tables.",
            schema: schema_of::<TextProps>(),
            variants: variants![
                "default", "معمولی", "blocks/text.html", "اندازهٔ معمولی متن.", "Body text at the normal size.";
                "lead", "درشت", "blocks/text.html", "متن درشت‌تر، برای مقدمه یا جملهٔ مهم.", "Larger, narrower text for an introduction or a key statement.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "cards",
            label: "کارت‌ها",
            hint: "چند کارت کوتاه، مثل ویژگی‌ها یا مراحل کار.",
            icon: "squares",
            group: "content",
            description: "A set of short items, each a title and a sentence: features, reasons to choose you, steps.",
            schema: schema_of::<CardsProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/cards.html", "کارت‌ها کنار هم در چند ستون.", "Cards in a responsive grid.";
                "list", "فهرست", "blocks/cards.html", "هر کارت در یک ردیف، شماره‌دار.", "One card per row, numbered; suits steps in order.";
                "strip", "نوار", "blocks/cards.html", "یک ردیف باریک از چند نکتهٔ کوتاه.", "A slim single row of short points, a few words each; for reassurance under an opening.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "image_text",
            label: "تصویر و متن",
            hint: "یک تصویر کنار یک متن.",
            icon: "image",
            group: "content",
            description: "An image beside a block of text with an optional button: introduce the practice, a service or the space.",
            schema: schema_of::<ImageTextProps>(),
            variants: variants![
                "image-start", "تصویر در آغاز", "blocks/image_text.html", "تصویر سمت راست، متن سمت چپ.", "Image on the start (right) side, text on the end side.";
                "image-end", "تصویر در پایان", "blocks/image_text.html", "متن سمت راست، تصویر سمت چپ.", "Text on the start side, image on the end (left) side.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "image",
            label: "تصویر",
            hint: "یک تصویر تنها، با زیرنویس.",
            icon: "image",
            group: "media",
            description: "One image with an optional caption.",
            schema: schema_of::<ImageProps>(),
            variants: variants![
                "contained", "در کادر", "blocks/image.html", "در عرض متن، با گوشه‌های گرد.", "Within the text column, rounded.";
                "wide", "پهن", "blocks/image.html", "تمام‌عرض، برای عکسی چشمگیر.", "Full width of the content area, for a striking photo.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "gallery",
            label: "گالری",
            hint: "چند تصویر کنار هم.",
            icon: "images",
            group: "media",
            description: "Several images: the clinic, the work, the team at work.",
            schema: schema_of::<GalleryProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/gallery.html", "همهٔ تصویرها در چند ستون.", "All images in a grid.";
                "scroll", "نوار لغزان", "blocks/gallery.html", "یک ردیف که با کشیدن جابه‌جا می‌شود.", "One row the visitor swipes or scrolls through (CSS scroll snapping, no script).";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "services",
            label: "خدمات و تعرفه‌ها",
            hint: "فهرست خدمات با توضیح و قیمت.",
            icon: "list-checks",
            group: "content",
            description: "The services offered, each with an optional short description and price (free text). Use for a price list or a menu of treatments.",
            schema: schema_of::<ServicesProps>(),
            variants: variants![
                "list", "فهرست قیمت", "blocks/services.html", "نام و توضیح در راست، قیمت در چپ.", "A price list: name and description on the start side, price on the end side.";
                "cards", "کارت‌ها", "blocks/services.html", "هر خدمت در یک کارت، قیمت پایین آن.", "One card per service with the price at the bottom.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "team",
            label: "کارکنان",
            hint: "معرفی افراد با عکس و سمت.",
            icon: "users",
            group: "trust",
            description: "The people: name, role or speciality, an optional photo and a short bio.",
            schema: schema_of::<TeamProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/team.html", "کارت‌های عکس‌دار در چند ستون.", "Portrait cards in a grid.";
                "list", "فهرست", "blocks/team.html", "هر نفر در یک ردیف، معرفی کنار عکس.", "One person per row with the bio beside the photo.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "testimonials",
            label: "نظر مراجعان",
            hint: "جمله‌هایی از مشتریان راضی.",
            icon: "quotes",
            group: "trust",
            description: "Quotes from clients or patients with their name. Only publish real quotes with permission.",
            schema: schema_of::<TestimonialsProps>(),
            variants: variants![
                "cards", "کارت‌ها", "blocks/testimonials.html", "نظرها در کارت‌های کنار هم.", "Quotes in a grid of cards.";
                "quote", "نقل‌قول بزرگ", "blocks/testimonials.html", "نقل‌قول‌های بزرگ زیر هم؛ برای یک تا سه نظر.", "Large quotes stacked, for one to three strong ones.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "faq",
            label: "پرسش‌های متداول",
            hint: "پرسش‌ها و پاسخ‌هایشان.",
            icon: "question",
            group: "content",
            description: "Questions and answers (answers in Markdown). Works without script.",
            schema: schema_of::<FaqProps>(),
            variants: variants![
                "accordion", "بازشونده", "blocks/faq.html", "پاسخ با زدن روی پرسش باز می‌شود.", "Each answer opens under its question.";
                "open", "همه باز", "blocks/faq.html", "همهٔ پاسخ‌ها پیدا؛ برای فهرست کوتاه.", "Every answer shown; for a short list.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "hours",
            label: "ساعت کاری",
            hint: "روزها و ساعت‌های کاری.",
            icon: "clock",
            group: "contact",
            description: "Opening hours as rows of days and hours (free text), with an optional note on holidays.",
            schema: schema_of::<HoursProps>(),
            variants: variants![
                "table", "جدول", "blocks/hours.html", "جدول دوستونه روی کارت.", "A two-column table on a card.";
                "compact", "فشرده", "blocks/hours.html", "ردیف‌های ساده، برای برنامهٔ کوتاه.", "Plain rows, for a sidebar-like spot or a short schedule.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "contact",
            label: "نشانی و تماس",
            hint: "نشانی، تلفن و راه‌های تماس.",
            icon: "map-pin",
            group: "contact",
            description: "Address, phone numbers, e-mail, Bale and a link out to a map service (no embedded map). Phone numbers are tap-to-call.",
            schema: schema_of::<ContactProps>(),
            variants: variants![
                "card", "کارت", "blocks/contact.html", "همه‌چیز روی یک کارت.", "Everything on one card.";
                "split", "دو ستون", "blocks/contact.html", "نشانی در راست، راه‌های تماس در چپ.", "Address and map link on the start side, ways to reach you on the end side.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "actions",
            label: "دکمه‌های اقدام",
            hint: "چند دکمه برای تماس، پیامک یا بله.",
            icon: "phone",
            group: "contact",
            description: "A short prompt and one to four buttons: call, SMS, Bale, e-mail or a link. Use to end a page with a clear next step.",
            schema: schema_of::<ActionsProps>(),
            variants: variants![
                "band", "نوار برجسته", "blocks/actions.html", "دکمه‌ها وسط، روی نوار برجسته.", "Centred on a raised panel; a call-to-action band.";
                "inline", "در متن", "blocks/actions.html", "دکمه‌ها از راست، بدون کادر.", "Start-aligned buttons without a panel.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "before_after",
            label: "قبل و بعد",
            hint: "دو تصویر قبل و بعد از کار شما.",
            icon: "columns",
            group: "media",
            description: "Pairs of images showing a result, each labelled before and after. Only with the client's consent.",
            schema: schema_of::<BeforeAfterProps>(),
            variants: variants![
                "side-by-side", "کنار هم", "blocks/before_after.html", "قبل و بعد کنار هم.", "Before and after side by side (stacked on narrow phones).";
                "stacked", "زیر هم", "blocks/before_after.html", "قبل بالا، بعد پایین، تمام‌عرض.", "Before above after, full width.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "posts",
            label: "آخرین نوشته‌ها",
            hint: "آخرین نوشته‌های وبلاگ سایت.",
            icon: "article",
            group: "content",
            description: "The newest published blog posts with links, newest first.",
            schema: schema_of::<PostsProps>(),
            variants: variants![
                "list", "فهرست", "blocks/posts.html", "عنوان نوشته‌ها با تاریخ.", "Titles with their dates.";
                "cards", "کارت‌ها", "blocks/posts.html", "هر نوشته در یک کارت.", "One card per post.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData {
                reads: Some(BlockRead {
                    source: "site.posts",
                    limit_prop: Some("count"),
                    default_limit: 3,
                    where_props: &[],
                }),
                acts: None,
                asks: None,
            },
        },
        BlockDef {
            type_: "form",
            label: "فرم",
            hint: "فرمی که بازدیدکننده پر می‌کند و برای شما فرستاده می‌شود.",
            icon: "file",
            group: "contact",
            description: "The contact form: name, phone and message, saved as a lead. Needs the leads module.",
            schema: schema_of::<FormProps>(),
            variants: variants![
                "default", "معمولی", "blocks/form.html", "خانه‌های فرم زیر هم، روی کادر.", "Fields stacked on a raised panel.";
                "compact", "فشرده", "blocks/form.html", "نام و موبایل در یک ردیف، با تیک رضایت؛ برای ثبت‌نام سریع.", "Name and mobile on one row with a required consent tick and no message field; a quick sign-up under a hero.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData {
                reads: None,
                acts: Some(BlockAct {
                    target_prop: "target",
                    posts: &["name", "phone", "message", "consent"],
                    consent_variants: &["compact"],
                }),
                asks: None,
            },
        },
        BlockDef {
            type_: "booking",
            label: "نوبت آنلاین",
            hint: "بازدیدکننده خدمت، فرد، روز و ساعت را برمی‌گزیند و نوبت می‌گیرد.",
            icon: "calendar",
            group: "contact",
            description: "Online booking: service, provider, day and time, then name and mobile. Needs the appointments module.",
            schema: schema_of::<BookingProps>(),
            variants: variants![
                "default", "معمولی", "blocks/booking.html", "گام‌ها زیر هم، روی کادر.", "Steps one under another on a raised panel; every choice is a button.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::asking("appointments.block", &["s", "p", "d", "w"], &["service"]),
        },
        // Last of the page blocks, so the frozen every-block page only grows.
        BlockDef {
            type_: "facts",
            label: "اطلاعات در یک نگاه",
            hint: "نشانی، ساعت، تلفن و مانند آن، هر کدام با عنوانش.",
            icon: "list-checks",
            group: "content",
            description: "Small repeated facts as term and value pairs: where, when, how to reach us, licence number, areas served. Plain text, each value with an optional link. Use instead of loose paragraphs.",
            schema: schema_of::<FactsProps>(),
            variants: variants![
                "rows", "ردیفی", "blocks/facts.html", "هر مورد در یک ردیف، عنوان کنار مقدار.", "One row per fact, the term beside its value; the term above it on a narrow screen.";
                "cells", "خانه‌ای", "blocks/facts.html", "موردها کنار هم، عنوان بالای مقدار.", "Facts in cells side by side, term above value; one column on a phone.";
                "line", "یک‌خطی", "blocks/facts.html", "سه تا پنج مورد کوتاه در یک خط، بدون جعبه.", "One line of three to five short facts, each its term and value side by side, no boxes: the trust line under a headline; it wraps on a phone, each row from the reading side.";
            ],
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
    ];
    let defs = defs.into_iter().chain(layout::defs());
    Catalogue {
        groups: GROUPS.to_vec(),
        blocks: defs
            .into_iter()
            .map(|def| ModuleBlock {
                fixture: fixtures[def.type_].clone(),
                def,
                group_label: "",
            })
            .collect(),
        twins: PIECES
            .iter()
            .map(|s| serde_json::from_str(s).expect("twin parses"))
            .collect(),
    }
}

/// Installs [`catalogue`]; a no-op when it is already installed. Panics with
/// the kernel's message if the catalogue fails its checks (a build that
/// ships a bad catalogue must not start).
pub fn install() {
    if let Err(e) = karb_core::sdk::catalogue::install(catalogue()) {
        panic!("the base block catalogue: {e}");
    }
}
