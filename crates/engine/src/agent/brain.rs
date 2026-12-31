//! The business brain: the kernel settings group `brain`, a profile of the
//! business that the agent reads before it edits the site.

use karb_core::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "price", "note"]))]
pub struct Service {
    #[schemars(extend("x-label" = "نام خدمت"))]
    pub name: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "قیمت"))]
    pub price: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "توضیح", "x-widget" = "textarea"))]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["q", "a"]))]
pub struct Faq {
    #[schemars(extend("x-label" = "پرسش"))]
    pub q: String,
    #[schemars(extend("x-label" = "پاسخ", "x-widget" = "textarea"))]
    pub a: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "name", "industry", "area", "hours", "audience", "tone", "services", "faqs"
]))]
pub struct Brain {
    #[schemars(length(max = 120), extend("x-label" = "نام کسب‌وکار"))]
    pub name: String,
    #[schemars(length(max = 60), extend("x-label" = "حوزهٔ فعالیت"))]
    pub industry: String,
    #[schemars(length(max = 30), extend("x-label" = "خدمات"))]
    pub services: Vec<Service>,
    #[schemars(extend("x-label" = "منطقهٔ خدمت‌رسانی"))]
    pub area: String,
    #[schemars(extend("x-label" = "ساعت کاری"))]
    pub hours: String,
    #[schemars(length(max = 200), extend("x-label" = "لحن برند"))]
    pub tone: String,
    #[schemars(extend("x-label" = "مخاطبان"))]
    pub audience: String,
    #[schemars(length(max = 30), extend("x-label" = "پرسش‌های متداول"))]
    pub faqs: Vec<Faq>,
}

impl SettingsGroup for Brain {
    const GROUP: &'static str = "brain";
    const LABEL: &'static str = "اطلاعات کسب‌وکار";
    /// The business's public description; no personal data.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "name", "industry", "services", "area", "hours", "tone", "audience", "faqs",
    ];
}

/// A compact Persian block of the non-empty fields; `""` for an empty brain.
pub fn brain_prompt(b: &Brain) -> String {
    let mut lines = Vec::new();
    let mut line = |label: &str, v: &str| {
        if !v.trim().is_empty() {
            lines.push(format!("{label}: {}", v.trim()));
        }
    };
    line("نام", &b.name);
    line("حوزه", &b.industry);
    line("منطقه", &b.area);
    line("ساعت", &b.hours);
    line("لحن", &b.tone);
    line("مخاطبان", &b.audience);
    if !b.services.is_empty() {
        lines.push("خدمات:".into());
        for s in &b.services {
            let mut l = format!("- {}", s.name);
            if let Some(p) = s.price.as_deref().filter(|p| !p.trim().is_empty()) {
                l.push_str(&format!(" (قیمت: {p})"));
            }
            if let Some(n) = s.note.as_deref().filter(|n| !n.trim().is_empty()) {
                l.push_str(&format!(" — {n}"));
            }
            lines.push(l);
        }
    }
    if !b.faqs.is_empty() {
        lines.push("پرسش‌های متداول:".into());
        for f in &b.faqs {
            lines.push(format!("- {} {}", f.q, f.a));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brain_prompt_skips_empty_fields() {
        let b = Brain {
            name: "دفتر نمونه".into(),
            services: vec![Service {
                name: "نقشه‌برداری".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let p = brain_prompt(&b);
        assert!(p.contains("دفتر نمونه") && p.contains("نقشه‌برداری"));
        assert!(!p.contains("ساعت"));
        assert_eq!(brain_prompt(&Brain::default()), "");
    }
}
