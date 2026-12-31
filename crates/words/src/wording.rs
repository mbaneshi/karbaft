//! The fixed wording of the public theme (menus' aria labels, footer links,
//! the not-found page) per language. Owner-written text is never here: it
//! comes from the site's own settings and translations.

use karb_core::text::Lang;

/// The wording for `key`; an unknown key shows as `??` on the page, so a typo
/// in a template is seen instead of vanishing.
///
/// `modules` gives a module's own word for a key in a language code.
pub fn t(lang: Lang, key: &str, modules: fn(&str, &str) -> Option<&'static str>) -> &'static str {
    // Portuguese has its own table, then a module's own Portuguese; a word
    // neither has is the English one.
    if lang == Lang::Pt {
        return crate::wording_pt::get(key)
            .or_else(|| modules(key, "pt"))
            .unwrap_or_else(|| t(Lang::En, key, modules));
    }
    let (fa, ar, en) = match key {
        "nav_products" => ("محصولات", "المنتجات", "Products"),
        "sample_site" => (crate::LINE_FA, crate::LINE_AR, crate::LINE_EN),
        "sample_discarded" => (
            "این یک سایت نمونه است؛ درخواست شما جایی ثبت نشد.",
            "هذا موقع تجريبي؛ لم يُسجَّل طلبك في أي مكان.",
            "This is a sample site; your request was not recorded anywhere.",
        ),
        "sample_closed" => (
            "این سایت نمونه است؛ فرم‌ها بسته‌اند و چیزی ثبت نمی‌شود.",
            "هذا موقع تجريبي؛ النماذج مغلقة ولا يُسجَّل أي شيء.",
            "This is a sample site; the forms are closed and nothing is recorded.",
        ),
        "sample_contact" => ("تماس با {brand}", "تواصل مع {brand}", "Contact {brand}"),
        "demo_down" => (
            "این نمونه الان در دسترس نیست؛ درخواست بدهید تا با شما تماس بگیریم.",
            "هذا النموذج غير متاح الآن؛ أرسل طلبك لنتواصل معك.",
            "This demo is not available right now; send a request and we will call you.",
        ),
        "demo_request" => ("ثبت درخواست", "إرسال طلب", "Send a request"),
        "owner_code" => (
            "کد ورود به پیشخوان {site}: {code}\nاین کد را به هیچ‌کس ندهید.",
            "رمز الدخول إلى لوحة تحكم {site}: {code}\nلا تعطِ هذا الرمز لأحد.",
            "Your dashboard sign-in code for {site}: {code}\nDo not give this code to anyone.",
        ),
        "phone_changed" => (
            "شمارهٔ ورود به پیشخوان {site} عوض شد.\nاگر کار شما نبود، به مدیر سایت خبر دهید.",
            "تم تغيير رقم الدخول إلى لوحة تحكم {site}.\nإذا لم تكن أنت، فأبلغ مدير الموقع.",
            "The sign-in phone for your {site} dashboard was changed.\nIf this was not you, tell the site's owner.",
        ),
        // The owner's setup link by e-mail (a foreign-lane site).
        "setup_mail_subject" => (
            "سایت {site} آماده است",
            "موقع {site} جاهز",
            "Your site {site} is ready",
        ),
        "setup_mail_text" => (
            "سایت {site} ساخته شد. برای گذاشتن رمز ورود این پیوند را باز کنید (یک بار، تا ۷۲ ساعت):\n{link}",
            "تم إنشاء موقع {site}. افتح هذا الرابط لتعيين كلمة المرور (مرة واحدة، خلال 72 ساعة):\n{link}",
            "Your site {site} is ready. Open this link to set your password (once, within 72 hours):\n{link}",
        ),
        "piece_unread" => (
            "یک قطعهٔ ذخیره‌شده در اینجا خوانده نشد؛ محتوای آن در صفحه نیست.",
            "تعذّرت قراءة قطعة محفوظة هنا؛ محتواها غير موجود في الصفحة.",
            "A saved piece here could not be read; its content is not on the page.",
        ),
        "main_nav" => ("اصلی", "الرئيسية", "Main"),
        "footer_nav" => ("پانویس", "التذييل", "Footer"),
        "menu_toggle" => ("منو", "القائمة", "Menu"),
        "bar_label" => ("دسترسی سریع", "وصول سريع", "Quick actions"),
        "bar_call" => ("تماس", "اتصال", "Call"),
        "bar_book" => ("نوبت بگیرید", "احجز موعدًا", "Book"),
        "blog" => ("وبلاگ", "المدونة", "Blog"),
        "privacy" => ("حریم خصوصی", "الخصوصية", "Privacy"),
        "admin_login" => ("ورود مدیر", "دخول المدير", "Admin sign-in"),
        "member_login" => ("ورود کاربران", "دخول المستخدمين", "Sign in"),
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
        "all_posts" => ("همهٔ نوشته‌ها", "كل المقالات", "All posts"),
        "no_posts" => (
            "هنوز نوشته‌ای منتشر نشده است.",
            "لم تُنشر أي مقالات بعد.",
            "No posts have been published yet.",
        ),
        "not_open" => (
            "این بخش هنوز باز نشده است.",
            "لم يُفتتح هذا القسم بعد.",
            "This section is not open yet.",
        ),
        "only_samples" => (
            "فعلاً فقط نمونه‌ها در این بخش است؛ هنوز باز نشده است.",
            "لا يوجد هنا حتى الآن سوى أمثلة؛ لم يُفتتح القسم بعد.",
            "Only samples so far; this section is not open yet.",
        ),
        // The visitor sign-in and account pages (`member.html`, #448). `{…}`
        // marks a value the page puts in; `{link}…{end}` wraps the linked words.
        "member_sign_in" => ("ورود", "تسجيل الدخول", "Sign in"),
        "member_account" => ("حساب کاربری", "الحساب", "Your account"),
        "member_intro" => (
            "شمارهٔ موبایلتان را بنویسید؛ یک کد {digits} رقمی با پیامک برایتان می‌فرستیم. اگر حساب نداشته باشید، با همین کار ساخته می‌شود.",
            "اكتب رقم جوالك؛ سنرسل إليك رمزًا من {digits} أرقام برسالة نصية. إن لم يكن لديك حساب فسيُنشأ بهذه الخطوة.",
            "Enter your mobile number; we will send you a {digits}-digit code by text message. If you do not have an account, this creates one.",
        ),
        "member_phone" => ("شمارهٔ موبایل", "رقم الجوال", "Mobile number"),
        "member_send_code" => ("فرستادن کد", "إرسال الرمز", "Send code"),
        "member_privacy" => (
            "با ورود، {link}شیوهٔ نگه‌داری اطلاعات{end} را می‌پذیرید.",
            "بتسجيل الدخول فإنك توافق على {link}طريقة حفظ المعلومات{end}.",
            "By signing in, you accept {link}how we keep your information{end}.",
        ),
        "member_code_h" => ("کد را وارد کنید", "أدخل الرمز", "Enter the code"),
        "member_code_sent" => (
            "کد به شماره‌ای که به {hint} ختم می‌شود فرستاده شد و {minutes} دقیقه اعتبار دارد.",
            "أُرسل الرمز إلى الرقم المنتهي بـ {hint} وهو صالح لمدة {minutes} دقائق.",
            "The code was sent to the number ending in {hint} and is valid for {minutes} minutes.",
        ),
        "member_code" => ("کد ورود", "رمز الدخول", "Sign-in code"),
        "member_change" => (
            "شماره را عوض کنید یا کد تازه بگیرید",
            "غيّر الرقم أو اطلب رمزًا جديدًا",
            "Change the number or get a new code",
        ),
        "member_since" => ("عضو از", "عضو منذ", "Member since"),
        "member_sessions" => ("ورودهای فعال", "جلسات الدخول النشطة", "Active sign-ins"),
        "member_export" => ("دریافت اطلاعات من", "تنزيل بياناتي", "Download my data"),
        "member_sign_out" => ("خروج", "تسجيل الخروج", "Sign out"),
        "member_erase" => ("پاک کردن حساب", "حذف الحساب", "Erase my account"),
        "member_erase_text" => (
            "حساب و همهٔ ورودهای شما پاک می‌شود و برنمی‌گردد. ممکن است تا ۳۰ روز در نسخه‌های پشتیبان بماند.",
            "سيُحذف حسابك وكل جلسات دخولك ولا يمكن استرجاعها. قد يبقى في النسخ الاحتياطية حتى 30 يومًا.",
            "Your account and all your sign-ins will be erased and cannot be brought back. It may stay in backups for up to 30 days.",
        ),
        "member_erase_confirm" => (
            "می‌خواهم حسابم پاک شود.",
            "أريد حذف حسابي.",
            "I want my account erased.",
        ),
        "member_erased_h" => ("حساب پاک شد", "حُذف الحساب", "Account erased"),
        "member_erased_text" => (
            "حساب شما و ورودهایش پاک شد. هر وقت بخواهید می‌توانید دوباره وارد شوید.",
            "حُذف حسابك وجلسات دخوله. يمكنك تسجيل الدخول من جديد متى شئت.",
            "Your account and its sign-ins were erased. You can sign in again whenever you like.",
        ),
        "member_unavailable" => (
            "ورود کاربران هنوز در این سایت فعال نشده است.",
            "تسجيل الدخول غير متاح في هذا الموقع بعد.",
            "Sign-in is not available on this site yet.",
        ),
        "member_home" => (
            "بازگشت به صفحهٔ اصلی",
            "العودة إلى الصفحة الرئيسية",
            "Back to the home page",
        ),
        "member_err_phone" => (
            "شمارهٔ موبایل درست نیست. یک شمارهٔ موبایل ایرانی بنویسید، مثل ۰۹۱۲۱۲۳۴۵۶۷.",
            "رقم الجوال غير صحيح. اكتب رقم جوال إيرانيًا، مثل 09121234567.",
            "That mobile number is not valid. Enter an Iranian mobile number, like 09121234567.",
        ),
        "member_err_too_many" => (
            "درخواست‌ها بیش از حد بود. کمی بعد دوباره امتحان کنید.",
            "الطلبات كثيرة جدًا. أعد المحاولة بعد قليل.",
            "Too many requests. Try again shortly.",
        ),
        "member_err_sms" => (
            "فرستادن پیامک الان ممکن نشد. چند دقیقهٔ دیگر دوباره امتحان کنید.",
            "تعذّر إرسال الرسالة النصية الآن. أعد المحاولة بعد بضع دقائق.",
            "The text message could not be sent right now. Try again in a few minutes.",
        ),
        "member_err_wrong" => (
            "کد درست نیست. {n} بار دیگر می‌توانید امتحان کنید.",
            "الرمز غير صحيح. المحاولات المتبقية: {n}.",
            "That code is not right. Tries left: {n}.",
        ),
        "member_err_no_code" => (
            "این کد دیگر معتبر نیست. یک کد تازه بگیرید.",
            "هذا الرمز لم يعد صالحًا. اطلب رمزًا جديدًا.",
            "This code is no longer valid. Get a new code.",
        ),
        "member_err_burnt" => (
            "کد چند بار اشتباه وارد شد و باطل شد. یک کد تازه بگیرید.",
            "أُدخل الرمز خطأً عدة مرات فأُلغي. اطلب رمزًا جديدًا.",
            "The code was entered incorrectly too many times and has been cancelled. Get a new code.",
        ),
        "member_err_confirm" => (
            "برای پاک کردن حساب، گزینهٔ تأیید را بزنید.",
            "لحذف الحساب، ضع علامة على خيار التأكيد.",
            "To erase your account, tick the confirmation box.",
        ),
        "member_wait" => (
            "کد قبلی هنوز معتبر است. برای کد تازه {n} ثانیهٔ دیگر صبر کنید.",
            "الرمز السابق ما زال صالحًا. مدة الانتظار لرمز جديد بالثواني: {n}.",
            "The last code is still valid. You can get a new one in {n} sec.",
        ),
        "member_sms" => (
            "کد ورود شما به {site}: {code}\nاین کد را به کسی ندهید.",
            "رمز دخولك إلى {site}: {code}\nلا تعطِ هذا الرمز لأحد.",
            "Your sign-in code for {site}: {code}\nDo not give this code to anyone.",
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
        "err_busy" => (
            "سایت الان کمی شلوغ است. نوشته‌هایتان همین‌جا مانده؛ چند لحظهٔ دیگر دوباره بفرستید.",
            "الموقع مشغول الآن. ما كتبته باقٍ هنا؛ أرسله من جديد بعد لحظات.",
            "The site is busy right now. What you typed is still here; please send it again in a moment.",
        ),
        "err_questions" => (
            "پرسش‌های این فرم عوض شده است؛ لطفاً یک بار دیگر نگاهشان کنید.",
            "تغيّرت أسئلة هذا النموذج؛ يُرجى مراجعتها مرة أخرى.",
            "The questions of this form have changed; please look once more.",
        ),
        "err_choice" => (
            "یکی از گزینه‌های فهرست را انتخاب کنید.",
            "اختر إحدى الإجابات من القائمة.",
            "Choose one of the answers in the list.",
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
        // Booking's words the server needs while it owns booking's addresses,
        // its block and the notice frame, also in a build without booking.
        "bk_back_home" => (
            "بازگشت به صفحهٔ اصلی",
            "العودة إلى الصفحة الرئيسية",
            "Back to the home page",
        ),
        "bk_off" => (
            "نوبت‌دهی آنلاین فعلاً در دسترس نیست.",
            "الحجز عبر الإنترنت غير متاح حاليًا.",
            "Online booking is not available right now.",
        ),
        "bk_closed_t" => (
            "نوبت‌دهی در دسترس نیست",
            "الحجز غير متاح",
            "Booking is not available",
        ),
        "bk_closed_m" => (
            "این بخش نوبت‌دهی بسته شده یا وجود ندارد.",
            "قسم الحجز هذا مغلق أو غير موجود.",
            "This booking section is closed or does not exist.",
        ),
        // A module's own word, in the page's language or else in English.
        _ => {
            return modules(key, lang.as_str())
                .or_else(|| modules(key, "en"))
                .unwrap_or("??");
        }
    };
    match lang {
        Lang::Fa => fa,
        Lang::Ar => ar,
        Lang::En | Lang::Pt => en,
    }
}

/// The language a template's `site.lang` names; Persian when unknown.
pub fn lang_of(code: &str) -> Lang {
    match code {
        "ar" => Lang::Ar,
        "en" => Lang::En,
        "pt" => Lang::Pt,
        _ => Lang::Fa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `member_*` key of the table above, read from this file.
    fn member_keys() -> Vec<&'static str> {
        include_str!("wording.rs")
            .lines()
            .filter_map(|l| l.trim_start().strip_prefix("\"member_"))
            .filter_map(|l| l.split_once("\" =>"))
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn every_member_key_has_all_three_languages() {
        let keys = member_keys();
        assert!(keys.len() >= 28, "{keys:?}");
        for key in keys {
            let key = format!("member_{key}");
            let texts = [Lang::Fa, Lang::Ar, Lang::En].map(|l| t(l, &key, |_, _| None));
            for text in texts {
                assert!(!text.trim().is_empty() && text != "??", "{key}");
            }
            // The same values are named in every language.
            let marks = |s: &'static str| -> Vec<&'static str> {
                let mut m: Vec<&str> = s
                    .split('{')
                    .skip(1)
                    .filter_map(|p| p.split_once('}'))
                    .map(|(name, _)| name)
                    .collect();
                m.sort_unstable();
                m
            };
            assert_eq!(marks(texts[0]), marks(texts[1]), "{key}");
            assert_eq!(marks(texts[0]), marks(texts[2]), "{key}");
            // English is written in Latin letters, with no Persian digit.
            assert!(
                !texts[2]
                    .chars()
                    .any(|c| ('\u{600}'..='\u{6ff}').contains(&c)),
                "{key}"
            );
        }
    }
}
