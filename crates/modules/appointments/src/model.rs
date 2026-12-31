//! The eleven entity types. All are global (one clinic per site); the table
//! of each is `appointments_<type>`.

use crate::occupancy;
use crate::switches::{BookingSettings, ProviderSwitches, ServiceSwitches};
use chrono::{Datelike, NaiveDate};
use karb_core::sdk::{Ctx, Entity, PublicRule, RecordHook, Value, anyhow};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(
    inline,
    extend("x-labels" = ["شنبه", "یکشنبه", "دوشنبه", "سه‌شنبه", "چهارشنبه", "پنجشنبه", "جمعه"])
)]
pub enum Weekday {
    Sat,
    Sun,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
}

impl Weekday {
    pub fn to_chrono(self) -> chrono::Weekday {
        match self {
            Weekday::Sat => chrono::Weekday::Sat,
            Weekday::Sun => chrono::Weekday::Sun,
            Weekday::Mon => chrono::Weekday::Mon,
            Weekday::Tue => chrono::Weekday::Tue,
            Weekday::Wed => chrono::Weekday::Wed,
            Weekday::Thu => chrono::Weekday::Thu,
            Weekday::Fri => chrono::Weekday::Fri,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["حضوری", "تلفنی", "آنلاین"]))]
pub enum LocationMode {
    InPerson,
    Phone,
    Online,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["تعطیل", "باز"]))]
pub enum OverrideKind {
    Closed,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = [
        "نگه‌داشته", "رزرو شده", "تأیید شده", "آمد", "نیامد",
        "در انتظار تأیید", "در انتظار پرداخت", "لغو شده", "منقضی"
    ])
)]
pub enum BookingStatus {
    Held,
    Booked,
    Confirmed,
    Attended,
    NoShow,
    PendingApproval,
    PendingPayment,
    Cancelled,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["وب", "منشی", "دستیار"]))]
pub enum Source {
    Web,
    Staff,
    Agent,
}

fn s<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key).and_then(Value::as_str)
}

fn err(pointer: &str, code: &str) -> (String, String) {
    (pointer.to_owned(), code.to_owned())
}

fn date_ok(v: &str) -> bool {
    NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok()
}

/// Validates a date field if present; pushes `date` on a bad value.
fn check_date(data: &Value, key: &str, out: &mut Vec<(String, String)>) -> Option<NaiveDate> {
    let v = s(data, key)?;
    match NaiveDate::parse_from_str(v, "%Y-%m-%d") {
        Ok(d) => Some(d),
        Err(_) => {
            out.push(err(&format!("/{key}"), "date"));
            None
        }
    }
}

/// `start < end` when both are present and well formed (the schema pattern
/// reports malformed ones).
fn check_time_order(data: &Value, out: &mut Vec<(String, String)>) {
    if let (Some(a), Some(b)) = (s(data, "start"), s(data, "end"))
        && a.len() == 5
        && b.len() == 5
        && a >= b
    {
        out.push(err("/end", "order"));
    }
}

// ---------------------------------------------------------------- location

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "address", "phone", "timezone"],
    "x-icon" = "map-pin",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "مطب یا شعبه‌ای که نوبت‌ها در آن داده می‌شود."
))]
#[schemars(extend("x-sample-text" = true))]
pub struct Location {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub address: String,
    /// Shown to a patient who can no longer cancel online.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "تلفن", "x-widget" = "text", "x-hint" = "به بیماری نشان داده می‌شود که دیگر نمی‌تواند آنلاین لغو کند."))]
    pub phone: String,
    /// Empty: the site's own zone (`zone_in`).
    #[serde(default)]
    #[schemars(
        length(max = 60),
        extend("x-label" = "منطقهٔ زمانی", "x-widget" = "text", "x-hint" = "مثلاً Asia/Tehran؛ خالی: منطقهٔ زمانی سایت")
    )]
    pub timezone: String,
}

impl Entity for Location {
    const TYPE: &'static str = "location";
    const LABEL: &'static str = "شعبه";
    const LABEL_PLURAL: &'static str = "شعبه‌ها";
    const TITLE_FIELD: &'static str = "name";
    fn check(data: &Value) -> Vec<(String, String)> {
        match s(data, "timezone") {
            Some(tz) if !tz.is_empty() && tz.parse::<chrono_tz::Tz>().is_err() => {
                vec![err("/timezone", "timezone")]
            }
            _ => vec![],
        }
    }
}

// ----------------------------------------------------------------- service

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Question {
    #[schemars(length(min = 1, max = 40), extend("x-label" = "کلید", "x-widget" = "text"))]
    pub key: String,
    #[schemars(length(min = 1, max = 200), extend("x-label" = "پرسش", "x-widget" = "text"))]
    pub label: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "الزامی"))]
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "name", "description", "duration_min", "price_text", "price_rial", "questions",
        "needs_provider", "active", "location",
        "online", "sms_code", "confirmation", "payment", "any_provider", "location_modes", "buffer_before_min", "buffer_after_min", "start_step_min", "min_notice_min", "horizon_days", "self_cancel", "cancel_window_hours"
    ],
    "x-icon" = "list-checks",
    "x-section" = "booking",
    "x-menu-order" = 24,
    "x-description" = "خدماتی که بیمار برای آن نوبت می‌گیرد، با مدت و تنظیمات خاص هر خدمت."
))]
#[schemars(extend("x-sample-text" = true))]
pub struct Service {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "توضیح", "x-widget" = "textarea"))]
    pub description: String,
    #[schemars(
        range(min = 5, max = 480),
        extend("x-label" = "مدت (دقیقه)", "x-hint" = "مضرب ۵ دقیقه، تا ۴۸۰.")
    )]
    pub duration_min: u32,
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "قیمت (متن)", "x-widget" = "text", "x-hint" = "آنچه بیمار می‌بیند، مثلاً «از ۵۰۰ هزار تومان»."))]
    pub price_text: String,
    #[serde(default)]
    #[schemars(range(min = 0), extend("x-label" = "قیمت", "x-money" = true, "x-hint" = "فقط برای پرداخت آنلاین."))]
    pub price_rial: Option<i64>,
    #[serde(default)]
    #[schemars(extend("x-label" = "پرسش‌ها", "x-hint" = "پرسش‌هایی که بیمار هنگام رزرو پاسخ می‌دهد."))]
    pub questions: Vec<Question>,
    #[serde(default = "yes")]
    #[schemars(extend("x-label" = "نیازمند پزشک", "x-hint" = "خاموش: خدمت فقط به منابع (مثلاً دستگاه) نیاز دارد."))]
    pub needs_provider: bool,
    #[serde(default = "yes")]
    #[schemars(extend("x-label" = "فعال"))]
    pub active: bool,
    #[schemars(extend("x-label" = "شعبه", "x-ref" = "location"))]
    pub location: String,
    #[serde(flatten)]
    pub switches: ServiceSwitches,
}

fn yes() -> bool {
    true
}

impl Entity for Service {
    const TYPE: &'static str = "service";
    const LABEL: &'static str = "خدمت";
    const LABEL_PLURAL: &'static str = "خدمات";
    const TITLE_FIELD: &'static str = "name";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("active"),
        through: &[],
        fields: &["name", "description", "duration_min", "price_text"],
    });
    fn check(data: &Value) -> Vec<(String, String)> {
        match data.get("duration_min").and_then(Value::as_u64) {
            Some(m) if m % 5 != 0 => vec![err("/duration_min", "grid")],
            _ => vec![],
        }
    }
}

// --------------------------------------------------------------- provider

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "name", "title", "photo", "location", "active",
        "online", "buffer_before_min", "buffer_after_min", "closed_weekdays"
    ],
    "x-icon" = "user",
    "x-section" = "booking",
    "x-menu-order" = 23,
    "x-description" = "کسانی که نوبت می‌گیرند؛ هر کدام تقویم و تنظیمات خودشان را دارند."
))]
#[schemars(extend("x-sample-text" = true))]
pub struct Provider {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "عنوان", "x-widget" = "text", "x-hint" = "مثلاً متخصص ارتودنسی"))]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "عکس", "x-widget" = "image"))]
    pub photo: Option<String>,
    #[schemars(extend("x-label" = "شعبه", "x-ref" = "location"))]
    pub location: String,
    #[serde(default = "yes")]
    #[schemars(extend("x-label" = "فعال"))]
    pub active: bool,
    #[serde(flatten)]
    pub switches: ProviderSwitches,
}

impl Entity for Provider {
    const TYPE: &'static str = "provider";
    /// A pack may relabel it (e.g. «مشاور», «مربی»).
    const LABEL: &'static str = "پزشک";
    const LABEL_PLURAL: &'static str = "پزشکان";
    const TITLE_FIELD: &'static str = "name";
}

// --------------------------------------------------------- provider_service

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["provider", "service", "duration_override_min"],
    "x-icon" = "users",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "کدام پزشک کدام خدمت را انجام می‌دهد، و اگر مدتش فرق دارد."
))]
pub struct ProviderService {
    #[schemars(extend("x-label" = "پزشک", "x-ref" = "provider"))]
    pub provider: String,
    #[schemars(extend("x-label" = "خدمت", "x-ref" = "service"))]
    pub service: String,
    #[serde(default)]
    #[schemars(
        range(min = 5, max = 480),
        extend("x-label" = "مدت اختصاصی (دقیقه)", "x-hint" = "خالی: همان مدت خود خدمت.")
    )]
    pub duration_override_min: Option<u32>,
}

impl Entity for ProviderService {
    const TYPE: &'static str = "provider_service";
    const LABEL: &'static str = "خدمتِ پزشک";
    const LABEL_PLURAL: &'static str = "خدمات پزشکان";
    const TITLE_FIELD: &'static str = "service";
    fn check(data: &Value) -> Vec<(String, String)> {
        match data.get("duration_override_min").and_then(Value::as_u64) {
            Some(m) if m % 5 != 0 => vec![err("/duration_override_min", "grid")],
            _ => vec![],
        }
    }
}

// ------------------------------------------------------------ resources

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "location"],
    "x-icon" = "squares",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "گروهی از منابع هم‌نوع، مثلاً صندلی دندان‌پزشکی یا دستگاه لیزر."
))]
pub struct ResourcePool {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "شعبه", "x-ref" = "location"))]
    pub location: String,
}

impl Entity for ResourcePool {
    const TYPE: &'static str = "resource_pool";
    const LABEL: &'static str = "گروه منابع";
    const LABEL_PLURAL: &'static str = "گروه‌های منابع";
    const TITLE_FIELD: &'static str = "name";
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["pool", "label", "active"],
    "x-icon" = "squares",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "یک عضو مشخص از گروه منابع، مثلاً «صندلی ۲»."
))]
pub struct ResourceUnit {
    #[schemars(extend("x-label" = "گروه", "x-ref" = "resource_pool"))]
    pub pool: String,
    #[schemars(length(min = 1, max = 120), extend("x-label" = "برچسب", "x-widget" = "text"))]
    pub label: String,
    #[serde(default = "yes")]
    #[schemars(extend("x-label" = "فعال"))]
    pub active: bool,
}

impl Entity for ResourceUnit {
    const TYPE: &'static str = "resource_unit";
    const LABEL: &'static str = "منبع";
    const LABEL_PLURAL: &'static str = "منابع";
    const TITLE_FIELD: &'static str = "label";
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["service", "pool", "quantity"],
    "x-icon" = "check",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "هر خدمت چه منبعی را و چند تا از آن را اشغال می‌کند."
))]
pub struct ServiceRequirement {
    #[schemars(extend("x-label" = "خدمت", "x-ref" = "service"))]
    pub service: String,
    #[schemars(extend("x-label" = "گروه منابع", "x-ref" = "resource_pool"))]
    pub pool: String,
    #[schemars(range(min = 1, max = 20), extend("x-label" = "تعداد"))]
    pub quantity: u32,
}

impl Entity for ServiceRequirement {
    const TYPE: &'static str = "service_requirement";
    const LABEL: &'static str = "نیاز خدمت";
    const LABEL_PLURAL: &'static str = "نیازهای خدمت‌ها";
    const TITLE_FIELD: &'static str = "service";
}

// ----------------------------------------------------------- availability

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["provider", "unit", "weekday", "start", "end", "valid_from", "valid_until"],
    "x-icon" = "clock",
    "x-section" = "booking",
    "x-menu-order" = 25,
    "x-description" = "ساعت کاری هفتگی یک پزشک یا یک منبع."
))]
pub struct AvailabilityRule {
    /// Exactly one of `provider` / `unit` names the calendar.
    #[serde(default)]
    #[schemars(extend("x-label" = "پزشک", "x-ref" = "provider", "x-hint" = "یا پزشک یا منبع، نه هر دو."))]
    pub provider: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "منبع", "x-ref" = "resource_unit"))]
    pub unit: Option<String>,
    #[schemars(extend("x-label" = "روز هفته"))]
    pub weekday: Weekday,
    #[schemars(
        regex(pattern = r"^([01]\d|2[0-3]):[0-5][05]$"),
        extend("x-label" = "از ساعت", "x-widget" = "text", "x-hint" = "مثلاً 09:00، مضرب ۵ دقیقه.")
    )]
    pub start: String,
    #[schemars(
        regex(pattern = r"^([01]\d|2[0-3]):[0-5][05]$"),
        extend("x-label" = "تا ساعت", "x-widget" = "text", "x-hint" = "مثلاً 13:30.")
    )]
    pub end: String,
    #[serde(default)]
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "معتبر از", "x-widget" = "date", "x-hint" = "خالی: از همیشه.")
    )]
    pub valid_from: Option<String>,
    #[serde(default)]
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "معتبر تا", "x-widget" = "date", "x-hint" = "خالی: تا همیشه.")
    )]
    pub valid_until: Option<String>,
}

impl Entity for AvailabilityRule {
    const TYPE: &'static str = "availability_rule";
    const LABEL: &'static str = "ساعت کاری";
    const LABEL_PLURAL: &'static str = "ساعت‌های کاری";
    const TITLE_FIELD: &'static str = "weekday";
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        let set = |k: &str| data.get(k).is_some_and(|v| !v.is_null());
        if set("provider") == set("unit") {
            out.push(err("/provider", "calendar"));
        }
        check_time_order(data, &mut out);
        let from = check_date(data, "valid_from", &mut out);
        let until = check_date(data, "valid_until", &mut out);
        if let (Some(a), Some(b)) = (from, until)
            && a > b
        {
            out.push(err("/valid_until", "order"));
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["location", "provider", "unit", "from", "until", "kind", "start", "end", "note"],
    "x-icon" = "alert",
    "x-section" = "booking",
    "x-menu-order" = 26,
    "x-menu-advanced" = true,
    "x-description" = "تعطیلی یا بازشدنِ استثنایی در بازهٔ تاریخ؛ خالی گذاشتن پزشک و منبع یعنی کل شعبه."
))]
pub struct AvailabilityOverride {
    #[schemars(extend("x-label" = "شعبه", "x-ref" = "location"))]
    pub location: String,
    /// Both unset: the whole location. At most one may be set.
    #[serde(default)]
    #[schemars(extend("x-label" = "پزشک", "x-ref" = "provider", "x-hint" = "خالی: همهٔ شعبه."))]
    pub provider: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "منبع", "x-ref" = "resource_unit"))]
    pub unit: Option<String>,
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "از تاریخ", "x-widget" = "date")
    )]
    pub from: String,
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "تا تاریخ", "x-widget" = "date")
    )]
    pub until: String,
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: OverrideKind,
    #[serde(default)]
    #[schemars(
        regex(pattern = r"^([01]\d|2[0-3]):[0-5][05]$"),
        extend("x-label" = "از ساعت", "x-widget" = "text", "x-hint" = "برای «باز» لازم است.",
               "x-show-when" = {"kind": "open"})
    )]
    pub start: Option<String>,
    #[serde(default)]
    #[schemars(
        regex(pattern = r"^([01]\d|2[0-3]):[0-5][05]$"),
        extend("x-label" = "تا ساعت", "x-widget" = "text", "x-hint" = "برای «باز» لازم است.",
               "x-show-when" = {"kind": "open"})
    )]
    pub end: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "یادداشت", "x-widget" = "text"))]
    pub note: String,
}

impl Entity for AvailabilityOverride {
    const TYPE: &'static str = "availability_override";
    const LABEL: &'static str = "استثنای تقویم";
    const LABEL_PLURAL: &'static str = "استثناهای تقویم";
    const TITLE_FIELD: &'static str = "note";
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        let set = |k: &str| data.get(k).is_some_and(|v| !v.is_null());
        if set("provider") && set("unit") {
            out.push(err("/unit", "calendar"));
        }
        let from = check_date(data, "from", &mut out);
        let until = check_date(data, "until", &mut out);
        if let (Some(a), Some(b)) = (from, until)
            && a > b
        {
            out.push(err("/until", "order"));
        }
        if s(data, "kind") == Some("open") {
            if !set("start") {
                out.push(err("/start", "required"));
            }
            if !set("end") {
                out.push(err("/end", "required"));
            }
        }
        check_time_order(data, &mut out);
        out
    }
}

// ---------------------------------------------------------------- booking

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "status", "tracking_code", "name", "mobile", "service", "provider", "location",
        "location_mode", "start_at", "end_at", "local_date", "answers", "source",
        "hold_expires_at", "rescheduled_from", "payment_ref", "unit_ids"
    ],
    "x-icon" = "table",
    "x-section" = "booking",
    "x-menu" = false,
    "x-description" = "نوبت‌های گرفته‌شده؛ نام و موبایل بیمار دادهٔ شخصی‌اند."
))]
pub struct Booking {
    #[schemars(extend("x-label" = "خدمت", "x-ref" = "service"))]
    pub service: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پزشک", "x-ref" = "provider"))]
    pub provider: Option<String>,
    #[schemars(extend("x-label" = "شعبه", "x-ref" = "location"))]
    pub location: String,
    #[schemars(extend("x-label" = "نوع مراجعه"))]
    pub location_mode: LocationMode,
    #[schemars(extend("x-label" = "شروع", "x-widget" = "datetime", "x-hint" = "UTC، به قالب RFC 3339."))]
    pub start_at: String,
    #[schemars(extend("x-label" = "پایان", "x-widget" = "datetime"))]
    pub end_at: String,
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "تاریخ محلی", "x-widget" = "date")
    )]
    pub local_date: String,
    #[schemars(extend("x-label" = "وضعیت"))]
    pub status: BookingStatus,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "کد پیگیری", "x-widget" = "text"))]
    pub tracking_code: String,
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "موبایل", "x-widget" = "text", "x-type" = "phone"))]
    pub mobile: String,
    #[serde(default = "empty_object")]
    #[schemars(extend("x-label" = "پاسخ پرسش‌ها"))]
    pub answers: Value,
    #[schemars(extend("x-label" = "از کجا"))]
    pub source: Source,
    #[serde(default)]
    #[schemars(extend("x-label" = "کلید یکتایی", "x-widget" = "text", "x-hidden" = true))]
    pub idempotency_key: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "پایان نگه‌داشتن", "x-widget" = "datetime"))]
    pub hold_expires_at: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "جابه‌جاشده از", "x-widget" = "text"))]
    pub rescheduled_from: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "شناسهٔ پرداخت", "x-widget" = "text"))]
    pub payment_ref: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "منابع اشغال‌شده"))]
    pub unit_ids: Vec<String>,
    /// The `Effective` switches in force when it was booked.
    #[serde(default)]
    #[schemars(extend("x-label" = "تنظیمات هنگام رزرو", "x-hidden" = true))]
    pub switches: Value,
    #[serde(default)]
    #[schemars(extend("x-label" = "رمز لغو", "x-hidden" = true))]
    pub cancel_token_hash: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان یادآوری", "x-hidden" = true))]
    pub reminded_at: Option<String>,
    /// `{outbox_id, reason}`: the message that was its reminder, or why none
    /// went out (`messages::reminder_note`).
    #[serde(default)]
    #[schemars(extend("x-label" = "پیام یادآوری", "x-hidden" = true))]
    pub reminder: Value,
}

fn empty_object() -> Value {
    Value::Object(Default::default())
}

impl Entity for Booking {
    const TYPE: &'static str = "booking";
    const LABEL: &'static str = "نوبت";
    const LABEL_PLURAL: &'static str = "همهٔ نوبت‌ها";
    const TITLE_FIELD: &'static str = "tracking_code";
    const RETENTION_DAYS: Option<u32> = Some(730);
    /// Two years after its start. One whose day nobody can read goes two years
    /// after it was made, which the sweep asks before this: else a name and a
    /// number would stay for good (the founder, 31 December 2026: "yes, it
    /// goes"). `json_valid` first, or one row that is no JSON fails them all.
    /// A day is the date the text begins with, whatever hour follows: "now" and
    /// "12:00" are none, though SQLite would read them.
    const RETENTION_WHERE: Option<&'static str> = Some(
        "CASE WHEN json_valid(t.data) AND json_type(t.data, '$.start_at') = 'text'
                   AND json_extract(t.data, '$.start_at') GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*'
                   AND date(substr(json_extract(t.data, '$.start_at'), 1, 10)) IS NOT NULL
              THEN json_extract(t.data, '$.start_at') < ?1 ELSE 1 END",
    );
    // AUDIT_VALUES stays empty: name and mobile are personal data (K6).

    /// Claims the booking's cells (the overlap guarantee, `occupancy`) and
    /// schedules its hold and reminder jobs (`schedule`).
    async fn created(
        hook: &mut RecordHook<'_>,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let now = ctx.clock.now();
        occupancy::sync(hook, id, data, now).await?;
        crate::schedule::sync(hook, id, data, now).await?;
        Ok(())
    }

    /// Re-claims the cells from the new data (a move, a status change) and
    /// cancels, keeps or moves its jobs to match.
    async fn updated(
        hook: &mut RecordHook<'_>,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let now = ctx.clock.now();
        occupancy::sync(hook, id, data, now).await?;
        crate::schedule::sync(hook, id, data, now).await?;
        Ok(())
    }

    /// Frees the cells and cancels its jobs; a pending hold code goes with the
    /// row (`hold::codes`).
    async fn deleted(hook: &mut RecordHook<'_>, _: &Ctx, id: &str) -> anyhow::Result<()> {
        occupancy::release(hook, id).await?;
        crate::schedule::drop_all(hook, id).await
    }

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        if let (Some(a), Some(b)) = (s(data, "start_at"), s(data, "end_at")) {
            let at = |v: &str| {
                let t = chrono::DateTime::parse_from_rfc3339(v).ok();
                t.filter(|t| occupancy::in_reach(t.to_utc()))
            };
            match (at(a), at(b)) {
                (Some(x), Some(y)) if x >= y => out.push(err("/end_at", "order")),
                (Some(x), Some(y))
                    if y - x > chrono::Duration::minutes(occupancy::MAX_SPAN_MIN) =>
                {
                    out.push(err("/end_at", "span"))
                }
                (None, _) => out.push(err("/start_at", "datetime")),
                (_, None) => out.push(err("/end_at", "datetime")),
                _ => {}
            }
        }
        if s(data, "local_date").is_some_and(|d| !date_ok(d)) {
            out.push(err("/local_date", "date"));
        }
        if occupancy::buffers(data).is_err() {
            out.push(err("/switches", "buffer"));
        }
        match s(data, "hold_expires_at") {
            // Stored in UTC, with a year of four digits.
            Some(t)
                if !chrono::DateTime::parse_from_rfc3339(t)
                    .is_ok_and(|t| (0..=9999).contains(&t.to_utc().year())) =>
            {
                out.push(err("/hold_expires_at", "datetime"))
            }
            None if s(data, "status") == Some("held") => {
                out.push(err("/hold_expires_at", "required"))
            }
            _ => {}
        }
        out
    }
}

// --------------------------------------------------------- booking_settings

impl Entity for BookingSettings {
    const TYPE: &'static str = "booking_settings";
    const LABEL: &'static str = "تنظیمات نوبت‌دهی";
    const LABEL_PLURAL: &'static str = "تنظیمات نوبت‌دهی";
    const TITLE_FIELD: &'static str = "key";
}
