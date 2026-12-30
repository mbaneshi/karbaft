//! The `appointments_services` page section: the services this site offers,
//! with duration and the owner's price text, read from the site's own rows through the public
//! source `appointments.services`. A page that carries it never states a
//! price of its own: with no service to show, a visitor sees nothing (heading
//! included); the preview and the page editor's draft render say why.

use crate::browse::load_all;
use crate::model::Service;
use karb_core::sdk::{
    BlockData, BlockDef, BlockRead, Lang, Layout, ModuleBlock, ModuleBuilder, PageError,
    PageFuture, Read, Slot, SourceDecl, SourceQuery, SqliteConnection, Value, Variant, anyhow,
    jalali::persian_digits, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

const TEMPLATE: &str = "appointments/services_block.html";

/// The word after a number of minutes, `[fa, ar, en]`.
const MINUTES: [&str; 3] = ["دقیقه", "دقيقة", "minutes"];

/// The block's fixed wording, by language code (ADR 0028).
const WORDING: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[
            (
                "appointments.none",
                "بازدیدکننده این بخش را نمی‌بیند: هنوز خدمت فعالی ثبت نشده است.",
            ),
            ("appointments.minutes", MINUTES[0]),
        ],
    ),
    (
        "ar",
        &[
            (
                "appointments.none",
                "لا يرى الزائر هذا القسم: لا توجد بعد خدمة نشطة.",
            ),
            ("appointments.minutes", MINUTES[1]),
        ],
    ),
    (
        "en",
        &[
            (
                "appointments.none",
                "Visitors do not see this section: there is no active service yet.",
            ),
            ("appointments.minutes", MINUTES[2]),
        ],
    ),
    (
        "pt",
        &[
            (
                "appointments.none",
                "Os visitantes não veem esta secção: ainda não há nenhum serviço ativo.",
            ),
            ("appointments.minutes", "minutos"),
        ],
    ),
];

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Props {
    /// A heading above the list.
    /// Read by the template.
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "عنوان بالای فهرست"))]
    title: Option<String>,
    /// How many services to show (the binding's limit).
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(range(min = 1, max = 48), extend("x-label" = "تعداد خدمت"))]
    limit: Option<u32>,
}

const VARIANTS: &[Variant] = &[
    Variant {
        id: "list",
        label: "فهرست قیمت",
        hint: "هر خدمت در یک سطر.",
        description: "One row per service: name and duration, with the price at the end; the default.",
        template: TEMPLATE,
        deprecated: false,
    },
    Variant {
        id: "cards",
        label: "کارت",
        hint: "هر خدمت در یک کارت.",
        description: "One card per service with the price at the bottom.",
        template: TEMPLATE,
        deprecated: false,
    },
];

/// What a visitor sees of a service, then two made from these for a repeated
/// card: `price` and `duration`.
const FIELDS: &[&str] = &[
    "name",
    "description",
    "duration_min",
    "price_text",
    "price",
    "duration",
];

/// The active services, oldest first, whether or not they can be booked
/// online: the section only lists them and offers no booking.
fn services<'a>(read: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let failed = |e| PageError::Failed(anyhow::Error::new(e));
        let conn = read.conn();
        let lang = match q.lang {
            Some(l) => l,
            None => base_lang(conn).await.map_err(PageError::Failed)?,
        };
        let all = load_all::<Service>(conn, "appointments_service", "", None)
            .await
            .map_err(failed)?;
        let items = all
            .into_iter()
            .map(|(_, s)| s)
            .filter(|s| s.active)
            .take(q.limit as usize)
            .map(|s| card(s, lang))
            .collect();
        Ok(Value::Array(items))
    })
}

/// The site's base language (`languages.base`), Persian when unset: a query
/// carries no language for a base-language page.
async fn base_lang(conn: &mut SqliteConnection) -> anyhow::Result<Lang> {
    let base: Option<String> = sqlx::query_scalar(
        r#"SELECT json_extract(value, '$.base') FROM settings WHERE "group" = 'languages'"#,
    )
    .fetch_optional(conn)
    .await?
    .flatten();
    Ok(match base.as_deref() {
        Some("ar") => Lang::Ar,
        Some("en") => Lang::En,
        Some("pt") => Lang::Pt,
        _ => Lang::Fa,
    })
}

/// `duration` is in the page's language (Persian digits on Persian pages, as
/// the `fa_digits` filter writes); `price` is the owner's own words, else absent.
fn card(s: Service, lang: Lang) -> Value {
    let n = s.duration_min.to_string();
    let duration = match lang {
        Lang::Fa => format!("{} {}", persian_digits(&n), MINUTES[0]),
        Lang::Ar => format!("{n} {}", MINUTES[1]),
        Lang::En => format!("{n} {}", MINUTES[2]),
        Lang::Pt => format!("{n} min"),
    };
    let mut out = json!({
        "name": s.name,
        "duration_min": s.duration_min,
        "price_text": s.price_text,
        "duration": duration,
    });
    if !s.description.trim().is_empty() {
        out["description"] = json!(s.description);
    }
    if !s.price_text.is_empty() {
        out["price"] = json!(s.price_text);
    }
    out
}

/// `appointments.services`: the public read the section shows.
pub fn services_source() -> SourceDecl {
    SourceDecl {
        name: "appointments.services",
        record: "service",
        label: "خدمات نوبت‌دهی",
        key: "services",
        fields: FIELDS,
        filters: &[],
        max_limit: 48,
        read: services,
    }
}

pub fn services_section() -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_: "appointments_services",
            label: "خدمات و قیمت‌ها",
            hint: "خدمت‌های ثبت‌شدهٔ همین سایت، با قیمت و مدت.",
            icon: "list-checks",
            group: "appointments",
            description: "The site's own active services with price and duration, always as the dashboard has them. Prefer it to a hand-written price list on a site that takes bookings. Needs the appointments module.",
            schema: serde_json::to_value(schemars::schema_for!(Props)).expect("schema serializes"),
            variants: VARIANTS,
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData {
                reads: Some(BlockRead {
                    source: "appointments.services",
                    limit_prop: Some("limit"),
                    default_limit: 24,
                    where_props: &[],
                }),
                acts: None,
            },
        },
        group_label: "نوبت‌دهی",
        fixture: json!({"limit": 6}),
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.wording(WORDING);
    m.templates(&[(TEMPLATE, include_str!("../templates/services_block.html"))]);
    m.source(services_source());
    m.block(services_section());
}
