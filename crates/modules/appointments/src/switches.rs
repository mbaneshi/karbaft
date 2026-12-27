//! Runtime switches: every one is optional at each level and `None` means
//! inherit. Precedence is provider > service > site > engine default;
//! [`resolve`] folds the levels into an [`Effective`] set, which a booking
//! stores as a snapshot so later changes never rewrite history.

use crate::model::{LocationMode, Weekday};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["خودکار", "با تأیید منشی"]))]
pub enum Confirmation {
    #[default]
    Auto,
    StaffApproval,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["بدون پرداخت", "پرداخت پیش از تأیید"]))]
pub enum Payment {
    #[default]
    None,
    BeforeConfirmation,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["زودترین وقت", "کم‌کارترین امروز"]))]
pub enum Assignment {
    #[default]
    Earliest,
    LeastBookedToday,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پیام‌رسان بله", "پیامک", "هر دو", "هیچ‌کدام"]))]
pub enum OwnerAlert {
    Bale,
    Sms,
    #[default]
    Both,
    None,
}

/// The single value of `BookingSettings::key`: the settings are one row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["سایت"]))]
pub enum SettingsKey {
    #[default]
    Site,
}

/// Switches a service may override.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ServiceSwitches {
    #[serde(default)]
    #[schemars(extend("x-label" = "رزرو آنلاین", "x-hint" = "خالی: از تنظیمات کلی؛ خاموش یعنی فقط منشی نوبت می‌دهد."))]
    pub online: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "کد پیامکی", "x-hint" = "رزرو آنلاین با تأیید شمارهٔ موبایل با کد پیامکی."))]
    pub sms_code: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "تأیید نوبت", "x-hint" = "خودکار یا منتظر تأیید منشی."))]
    pub confirmation: Option<Confirmation>,
    #[serde(default)]
    #[schemars(extend("x-label" = "پرداخت", "x-hint" = "آیا نوبت پیش از تأیید به پرداخت نیاز دارد."))]
    pub payment: Option<Payment>,
    #[serde(default)]
    #[schemars(extend("x-label" = "هر پزشکی", "x-hint" = "بیمار می‌تواند بدون انتخاب پزشک نوبت بگیرد."))]
    pub any_provider: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع مراجعه", "x-hint" = "حضوری، تلفنی یا آنلاین؛ هر کدام که این خدمت دارد."))]
    pub location_modes: Option<Vec<LocationMode>>,
    #[serde(default)]
    #[schemars(range(max = 240), extend("x-label" = "فاصله پیش از نوبت (دقیقه)", "x-hint" = "زمان آماده‌سازی پیش از شروع."))]
    pub buffer_before_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(max = 240), extend("x-label" = "فاصله پس از نوبت (دقیقه)", "x-hint" = "زمان استراحت یا نظافت پس از پایان."))]
    pub buffer_after_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(min = 5, max = 480), extend("x-label" = "گام شروع (دقیقه)", "x-hint" = "هر چند دقیقه یک بار وقت پیشنهاد شود؛ خالی یعنی برابر مدت خدمت."))]
    pub start_step_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(max = 43200), extend("x-label" = "حداقل زمان قبل (دقیقه)", "x-hint" = "نزدیک‌ترین وقتی که بیمار می‌تواند بگیرد."))]
    pub min_notice_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(min = 1, max = 365), extend("x-label" = "چند روز جلوتر", "x-hint" = "دورترین روزی که می‌شود نوبت گرفت."))]
    pub horizon_days: Option<u32>,
    #[serde(default)]
    #[schemars(extend("x-label" = "لغو توسط بیمار", "x-hint" = "بیمار با پیوند پیامکی بتواند نوبتش را لغو کند."))]
    pub self_cancel: Option<bool>,
    #[serde(default)]
    #[schemars(range(max = 720), extend("x-label" = "مهلت لغو (ساعت)", "x-hint" = "تا چند ساعت پیش از نوبت لغو آزاد است."))]
    pub cancel_window_hours: Option<u32>,
}

/// Switches a provider may override.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ProviderSwitches {
    #[serde(default)]
    #[schemars(extend("x-label" = "رزرو آنلاین", "x-hint" = "خالی: از خدمت یا تنظیمات کلی."))]
    pub online: Option<bool>,
    #[serde(default)]
    #[schemars(range(max = 240), extend("x-label" = "فاصله پیش از نوبت (دقیقه)", "x-hint" = "برای این پزشک؛ بر تنظیم خدمت می‌چربد."))]
    pub buffer_before_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(max = 240), extend("x-label" = "فاصله پس از نوبت (دقیقه)", "x-hint" = "برای این پزشک؛ بر تنظیم خدمت می‌چربد."))]
    pub buffer_after_min: Option<u32>,
    #[serde(default)]
    #[schemars(extend("x-label" = "روزهای تعطیل", "x-hint" = "جایگزین (نه اضافه به) روزهای تعطیل تنظیمات کلی."))]
    pub closed_weekdays: Option<Vec<Weekday>>,
}

/// Site-level switches: the single `booking_settings` row.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "key", "online", "sms_code", "confirmation", "any_provider", "assignment",
        "min_notice_min", "horizon_days", "hold_min", "closed_weekdays", "self_cancel",
        "cancel_window_hours", "reminder", "reminder_hour", "owner_alert",
        "max_future_with_code", "max_future_without_code",
        "provider_label", "provider_question",
        "low_slots_alert", "low_slots_threshold", "low_slots_days"
    ],
    "x-icon" = "settings",
    "x-section" = "booking",
    "x-menu" = false,
    "x-description" = "تنظیمات کلی نوبت‌دهی؛ هر خدمت و پزشک می‌تواند بعضی را برای خودش عوض کند."
))]
pub struct BookingSettings {
    #[schemars(extend("x-label" = "ردیف", "x-hint" = "همیشه «سایت»؛ تنظیمات فقط یک ردیف دارد."))]
    pub key: SettingsKey,
    #[serde(default)]
    #[schemars(extend("x-label" = "رزرو آنلاین", "x-hint" = "روشن: بیماران از سایت نوبت می‌گیرند."))]
    pub online: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "کد پیامکی", "x-hint" = "تأیید موبایل با کد پیامکی هنگام رزرو."))]
    pub sms_code: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "تأیید نوبت", "x-hint" = "خودکار یا منتظر تأیید منشی."))]
    pub confirmation: Option<Confirmation>,
    #[serde(default)]
    #[schemars(extend("x-label" = "هر پزشکی", "x-hint" = "بیمار بتواند بدون انتخاب پزشک نوبت بگیرد."))]
    pub any_provider: Option<bool>,
    #[serde(default)]
    #[schemars(extend("x-label" = "انتخاب پزشک", "x-hint" = "وقتی بیمار «هر پزشکی» را برگزیده، کدام پزشک."))]
    pub assignment: Option<Assignment>,
    #[serde(default)]
    #[schemars(range(max = 43200), extend("x-label" = "حداقل زمان قبل (دقیقه)", "x-hint" = "نزدیک‌ترین وقتی که بیمار می‌تواند بگیرد."))]
    pub min_notice_min: Option<u32>,
    #[serde(default)]
    #[schemars(range(min = 1, max = 365), extend("x-label" = "چند روز جلوتر", "x-hint" = "دورترین روزی که می‌شود نوبت گرفت."))]
    pub horizon_days: Option<u32>,
    #[serde(default)]
    #[schemars(range(min = 1, max = 120), extend("x-label" = "نگه‌داشتن وقت (دقیقه)", "x-hint" = "وقتی بیمار منتظر کد پیامکی است، وقت تا این مدت برایش می‌ماند."))]
    pub hold_min: Option<u32>,
    #[serde(default)]
    #[schemars(extend("x-label" = "روزهای تعطیل", "x-hint" = "روزهای هفته‌ای که نوبت داده نمی‌شود؛ پیش‌فرض جمعه."))]
    pub closed_weekdays: Option<Vec<Weekday>>,
    #[serde(default)]
    #[schemars(extend("x-label" = "لغو توسط بیمار", "x-hint" = "بیمار با پیوند پیامکی بتواند لغو کند."))]
    pub self_cancel: Option<bool>,
    #[serde(default)]
    #[schemars(range(max = 720), extend("x-label" = "مهلت لغو (ساعت)", "x-hint" = "تا چند ساعت پیش از نوبت لغو آزاد است."))]
    pub cancel_window_hours: Option<u32>,
    #[serde(default)]
    #[schemars(extend("x-label" = "یادآوری", "x-hint" = "شب قبل از نوبت پیامک یادآوری برود."))]
    pub reminder: Option<bool>,
    #[serde(default)]
    #[schemars(range(max = 23), extend("x-label" = "ساعت یادآوری", "x-hint" = "ساعت ارسال یادآوری، از ۰ تا ۲۳."))]
    pub reminder_hour: Option<u8>,
    #[serde(default)]
    #[schemars(extend("x-label" = "خبر به مالک", "x-hint" = "نوبت تازه از چه راهی به شما خبر داده شود."))]
    pub owner_alert: Option<OwnerAlert>,
    #[serde(default)]
    #[schemars(range(max = 50), extend("x-label" = "سقف نوبت‌های آینده با کد", "x-hint" = "هر موبایلِ تأییدشده حداکثر چند نوبت آینده داشته باشد."))]
    pub max_future_with_code: Option<u32>,
    #[serde(default)]
    #[schemars(range(max = 50), extend("x-label" = "سقف نوبت‌های آینده بدون کد", "x-hint" = "همان سقف، وقتی کد پیامکی خاموش است."))]
    pub max_future_without_code: Option<u32>,
    /// What the business calls the one a booking is with: «پزشک» in a
    /// clinic, «آرایشگر» in a salon, «سالن» in a restaurant. Empty: «پزشک».
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "نام ارائه‌دهنده", "x-widget" = "text", "x-hint" = "مثلاً پزشک، آرایشگر، وکیل یا سالن؛ در داشبورد و صفحهٔ نوبت."))]
    pub provider_label: Option<String>,
    /// The booking block's question when the visitor picks one, e.g.
    /// «کدام آرایشگر؟». Empty: «نوبت با چه کسی باشد؟».
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "پرسش انتخاب", "x-widget" = "text", "x-hint" = "پرسشی که بازدیدکننده پیش از انتخاب می‌بیند؛ مثلاً «کدام سالن؟»."))]
    pub provider_question: Option<String>,
    /// Alert the owner once a day when the free start times of the shortest
    /// online service, over the next `low_slots_days`, fall below
    /// `low_slots_threshold`. Off unless switched on.
    #[serde(default)]
    #[schemars(extend("x-label" = "هشدار کم‌شدن نوبت خالی", "x-hint" = "روشن: اگر نوبت‌های خالیِ روزهای آینده از حد زیر کمتر شد، یک بار در روز به مالک خبر داده شود."))]
    pub low_slots_alert: Option<bool>,
    #[serde(default)]
    #[schemars(range(min = 1, max = 500), extend("x-label" = "حد هشدار (تعداد نوبت خالی)", "x-hint" = "پیش‌فرض ۶."))]
    pub low_slots_threshold: Option<u32>,
    #[serde(default)]
    #[schemars(range(min = 1, max = 30), extend("x-label" = "بازهٔ بررسی (روز)", "x-hint" = "چند روز آینده شمرده شود؛ پیش‌فرض ۷."))]
    pub low_slots_days: Option<u32>,
}

/// Default for [`BookingSettings::provider_label`].
pub const PROVIDER_LABEL: &str = "پزشک";
/// Default for [`BookingSettings::provider_question`].
pub const PROVIDER_QUESTION: &str = "نوبت با چه کسی باشد؟";

impl BookingSettings {
    /// The site's word for the one a booking is with, or the default.
    pub fn provider_label(&self) -> String {
        text_or(self.provider_label.as_deref(), PROVIDER_LABEL)
    }
    /// The booking block's provider question, or the default.
    pub fn provider_question(&self) -> String {
        text_or(self.provider_question.as_deref(), PROVIDER_QUESTION)
    }
}

fn text_or(v: Option<&str>, default: &str) -> String {
    v.map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
        .to_owned()
}

/// The switches in force for one booking after inheritance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effective {
    pub online: bool,
    pub sms_code: bool,
    pub confirmation: Confirmation,
    pub payment: Payment,
    pub any_provider: bool,
    pub assignment: Assignment,
    pub location_modes: Vec<LocationMode>,
    pub buffer_before_min: u32,
    pub buffer_after_min: u32,
    pub start_step_min: u32,
    pub min_notice_min: u32,
    pub horizon_days: u32,
    pub hold_min: u32,
    pub closed_weekdays: Vec<Weekday>,
    pub self_cancel: bool,
    pub cancel_window_hours: u32,
    pub reminder: bool,
    pub reminder_hour: u8,
    pub owner_alert: OwnerAlert,
    pub max_future_with_code: u32,
    pub max_future_without_code: u32,
}

/// Provider > service > site > engine default. `duration_min` is the
/// service's duration, the default for `start_step_min`.
pub fn resolve(
    site: &BookingSettings,
    service: &ServiceSwitches,
    provider: Option<&ProviderSwitches>,
    duration_min: u32,
) -> Effective {
    let p = provider.cloned().unwrap_or_default();
    Effective {
        online: p.online.or(service.online).or(site.online).unwrap_or(true),
        sms_code: service.sms_code.or(site.sms_code).unwrap_or(true),
        confirmation: service
            .confirmation
            .or(site.confirmation)
            .unwrap_or_default(),
        payment: service.payment.unwrap_or_default(),
        any_provider: service.any_provider.or(site.any_provider).unwrap_or(true),
        assignment: site.assignment.unwrap_or_default(),
        location_modes: service
            .location_modes
            .clone()
            .unwrap_or_else(|| vec![LocationMode::InPerson]),
        buffer_before_min: p
            .buffer_before_min
            .or(service.buffer_before_min)
            .unwrap_or(0),
        buffer_after_min: p.buffer_after_min.or(service.buffer_after_min).unwrap_or(0),
        start_step_min: service.start_step_min.unwrap_or(duration_min),
        min_notice_min: service
            .min_notice_min
            .or(site.min_notice_min)
            .unwrap_or(120),
        horizon_days: service.horizon_days.or(site.horizon_days).unwrap_or(30),
        hold_min: site.hold_min.unwrap_or(15),
        closed_weekdays: p
            .closed_weekdays
            .or_else(|| site.closed_weekdays.clone())
            .unwrap_or_else(|| vec![Weekday::Fri]),
        self_cancel: service.self_cancel.or(site.self_cancel).unwrap_or(true),
        cancel_window_hours: service
            .cancel_window_hours
            .or(site.cancel_window_hours)
            .unwrap_or(24),
        reminder: site.reminder.unwrap_or(true),
        reminder_hour: site.reminder_hour.unwrap_or(18),
        owner_alert: site.owner_alert.unwrap_or_default(),
        max_future_with_code: site.max_future_with_code.unwrap_or(3),
        max_future_without_code: site.max_future_without_code.unwrap_or(1),
    }
}
