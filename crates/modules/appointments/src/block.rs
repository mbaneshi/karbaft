//! The `appointments_services` page section: the services this site offers,
//! with price and duration, read from the site's own rows through the public
//! source `appointments.services`. A page that carries it never states a
//! price of its own: with no service to show, a visitor sees nothing (heading
//! included) and the editor's preview says why.

use crate::browse::{load_all, settings};
use crate::model::Service;
use crate::switches::resolve;
use karb_core::sdk::{
    BlockData, BlockDef, BlockRead, Layout, ModuleBlock, ModuleBuilder, PageError, PageFuture,
    Read, Slot, SourceDecl, SourceQuery, Value, Variant, anyhow, jalali::persian_digits, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

const TEMPLATE: &str = "appointments/services_block.html";

/// The block's fixed wording, `[fa, ar, en]` (ADR 0028).
const WORDING: &[(&str, [&str; 3])] = &[
    (
        "appointments.none",
        [
            "بازدیدکننده این بخش را نمی‌بیند: هنوز خدمت فعالی با رزرو آنلاین ثبت نشده است.",
            "لا يرى الزائر هذا القسم: لا توجد بعد خدمة نشطة يمكن حجزها عبر الإنترنت.",
            "Visitors do not see this section: there is no active service bookable online yet.",
        ],
    ),
    ("appointments.minutes", ["دقیقه", "دقيقة", "minutes"]),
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
    "duration_min",
    "price_text",
    "price_rial",
    "price",
    "duration",
];

/// The services a visitor can book: active and online, oldest first, as the
/// booking form lists them.
fn services<'a>(read: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let failed = |e| PageError::Failed(anyhow::Error::new(e));
        let conn = read.conn();
        let all = load_all::<Service>(conn, "appointments_service", "", None)
            .await
            .map_err(failed)?;
        let site = settings(conn).await.map_err(failed)?;
        let items = all
            .into_iter()
            .map(|(_, s)| s)
            .filter(|s| s.active && resolve(&site, &s.switches, None, s.duration_min).online)
            .take(q.limit as usize)
            .map(card)
            .collect();
        Ok(Value::Array(items))
    })
}

/// `price` is the owner's own words, else the amount in Toman, else absent.
fn card(s: Service) -> Value {
    let mut out = json!({
        "name": s.name,
        "duration_min": s.duration_min,
        "price_text": s.price_text,
        "duration": format!("{} دقیقه", persian_digits(&s.duration_min.to_string())),
    });
    let rial = s.price_rial.filter(|r| *r > 0);
    if let Some(r) = rial {
        out["price_rial"] = json!(r);
    }
    if !s.price_text.is_empty() {
        out["price"] = json!(s.price_text);
    } else if let Some(r) = rial {
        out["price"] = json!(toman(r));
    }
    out
}

/// Whole rials as Toman text with Persian digits and «٬» every three
/// digits: what the server's `toman` filter writes.
fn toman(rial: i64) -> String {
    let digits = (rial / 10).to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('٬');
        }
        out.push(c);
    }
    format!("{} تومان", persian_digits(&out))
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
            description: "The site's own bookable services with price and duration, always as the dashboard has them. Prefer it to a hand-written price list on a site that takes bookings. Needs the appointments module.",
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
