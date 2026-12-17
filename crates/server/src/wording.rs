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
        "blog_title" => ("وبلاگ", "المدونة", "Blog"),
        "no_posts" => (
            "هنوز نوشته‌ای منتشر نشده است.",
            "لم تُنشر أي مقالات بعد.",
            "No posts have been published yet.",
        ),
        "form_name" => ("نام", "الاسم", "Name"),
        "form_phone" => ("تلفن", "الهاتف", "Phone"),
        "form_message" => ("پیام", "الرسالة", "Message"),
        "form_send" => ("ارسال", "إرسال", "Send"),
        "form_thanks" => (
            "پیام شما رسید؛ به‌زودی تماس می‌گیریم.",
            "وصلتنا رسالتك، وسنتواصل معك قريبًا.",
            "Thank you, we received your message and will be in touch soon.",
        ),
        "form_thanks_compact" => (
            "درخواست شما رسید؛ به‌زودی تماس می‌گیریم.",
            "وصلنا طلبك، وسنتواصل معك قريبًا.",
            "Thank you, we received your request and will be in touch soon.",
        ),
        "form_consent" => (
            "موافقم که برای پیگیری همین درخواست با من تماس گرفته شود.",
            "أوافق على التواصل معي بخصوص هذا الطلب.",
            "I agree to be contacted about this request.",
        ),
        "err_required" => (
            "این خانه لازم است.",
            "هذا الحقل مطلوب.",
            "This field is required.",
        ),
        "err_min" => (
            "این خانه نباید خالی باشد.",
            "يجب ألا يكون هذا الحقل فارغًا.",
            "This field must not be empty.",
        ),
        "err_max" => (
            "بلندتر از حد مجاز است.",
            "النص أطول من الحد المسموح.",
            "This is longer than allowed.",
        ),
        "err_phone" => (
            "شمارهٔ موبایل درست نیست.",
            "أدخل رقم هاتف صحيحًا. خارج إيران ابدأ بـ + ورمز الدولة.",
            "Please enter a valid phone number. Outside Iran, start with + and the country code.",
        ),
        "err_value" => (
            "مقدار درست نیست.",
            "القيمة غير صحيحة.",
            "This value is not valid.",
        ),
        "err_consent" => (
            "برای ثبت درخواست، این گزینه را تیک بزنید.",
            "ضع علامة في هذا المربع لإرسال طلبك.",
            "Please tick this box to send your request.",
        ),
        _ => {
            return karb_core::wording::text(
                key,
                match lang {
                    Lang::Fa => 0,
                    Lang::Ar => 1,
                    Lang::En => 2,
                },
            )
            .unwrap_or("??");
        }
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
