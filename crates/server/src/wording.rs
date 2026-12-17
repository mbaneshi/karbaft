//! The fixed wording of the public theme (menus' aria labels, footer links,
//! the not-found page) per language. Owner-written text is never here: it
//! comes from the site's own settings and translations.

use karb_core::text::Lang;

/// The wording for `key`; an unknown key shows as `??` on the page, so a typo
/// in a template is seen instead of vanishing.
pub fn t(lang: Lang, key: &str) -> &'static str {
    let (fa, ar, en) = match key {
        "main_nav" => ("اصلی", "الرئيسية", "Main"),
        "footer_nav" => ("پانویس", "التذييل", "Footer"),
        "blog" => ("وبلاگ", "المدونة", "Blog"),
        "privacy" => ("حریم خصوصی", "الخصوصية", "Privacy"),
        "admin_login" => ("ورود مدیر", "دخول المدير", "Admin sign-in"),
        "dark_mode" => ("حالت تیره", "الوضع الداكن", "Dark mode"),
        "credit" => (
            "طراحی و توسعه:",
            "التصميم والتطوير:",
            "Designed and built by:",
        ),
        "not_found_title" => ("صفحه پیدا نشد", "الصفحة غير موجودة", "Page not found"),
        "not_found_text" => (
            "بازگشت به صفحهٔ اصلی",
            "العودة إلى الصفحة الرئيسية",
            "Back to the home page",
        ),
        _ => return "??",
    };
    match lang {
        Lang::Fa => fa,
        Lang::Ar => ar,
        Lang::En => en,
    }
}

/// The language a template's `site.lang` names; Persian when unknown.
pub fn lang_of(code: &str) -> Lang {
    match code {
        "ar" => Lang::Ar,
        "en" => Lang::En,
        _ => Lang::Fa,
    }
}
