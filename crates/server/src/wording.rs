//! The fixed wording of the public theme (menus' aria labels, footer links,
//! the not-found page) per language. Owner-written text is never here: it
//! comes from the site's own settings and translations.

use karb_core::text::Lang;

/// The wording for `key`; an unknown key shows as `??` on the page, so a typo
/// in a template is seen instead of vanishing.
pub fn t(lang: Lang, key: &str) -> &'static str {
    // Portuguese has its own table; a word it lacks is the English one.
    if lang == Lang::Pt {
        return crate::wording_pt::get(key).unwrap_or_else(|| t(Lang::En, key));
    }
    let (fa, ar, en) = match key {
        "nav_products" => ("محصولات", "المنتجات", "Products"),
        "sample_site" => (
            crate::sample_site::LINE_FA,
            crate::sample_site::LINE_AR,
            crate::sample_site::LINE_EN,
        ),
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
        "main_nav" => ("اصلی", "الرئيسية", "Main"),
        "footer_nav" => ("پانویس", "التذييل", "Footer"),
        "menu_toggle" => ("منو", "القائمة", "Menu"),
        "bar_label" => ("دسترسی سریع", "وصول سريع", "Quick actions"),
        "bar_call" => ("تماس", "اتصال", "Call"),
        "bar_book" => ("نوبت بگیرید", "احجز موعدًا", "Book"),
        "blog" => ("وبلاگ", "المدونة", "Blog"),
        "footer_address" => ("نشانی", "العنوان", "Address"),
        "footer_hours" => ("ساعت کاری", "ساعات العمل", "Opening hours"),
        "footer_social" => ("شبکه‌های اجتماعی", "التواصل الاجتماعي", "Social"),
        "footer_pages" => ("صفحه‌ها", "الصفحات", "Pages"),
        "net_instagram" => ("اینستاگرام", "إنستغرام", "Instagram"),
        "net_telegram" => ("تلگرام", "تيليغرام", "Telegram"),
        "net_whatsapp" => ("واتساپ", "واتساب", "WhatsApp"),
        "net_bale" => ("بله", "بله", "Bale"),
        "net_eitaa" => ("ایتا", "إيتا", "Eitaa"),
        "net_rubika" => ("روبیکا", "روبيكا", "Rubika"),
        "net_aparat" => ("آپارات", "آبارات", "Aparat"),
        "net_linkedin" => ("لینکدین", "لينكدإن", "LinkedIn"),
        "privacy" => ("حریم خصوصی", "الخصوصية", "Privacy"),
        "admin_login" => ("ورود مدیر", "دخول المدير", "Admin sign-in"),
        "member_login" => ("ورود کاربران", "دخول المستخدمين", "Sign in"),
        "palettes_legend" => ("رنگ‌بندی صفحه", "ألوان الصفحة", "Page colours"),
        "palettes_own" => ("پیش‌فرض", "الافتراضي", "Default"),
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
        "bk_unknown_t" => (
            "این نوبت پیدا نشد",
            "لم يُعثر على هذا الموعد",
            "Appointment not found",
        ),
        "bk_unknown_m" => (
            "نشانی درست نیست یا این نوبت دیگر وجود ندارد.",
            "العنوان غير صحيح أو لم يعد الموعد موجودًا.",
            "The address is wrong or the appointment no longer exists.",
        ),
        "bk_many_t" => ("تلاش‌ها زیاد بود", "محاولات كثيرة", "Too many attempts"),
        "bk_many_m" => (
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
            "محاولات كثيرة؛ أعد المحاولة بعد دقائق.",
            "Too many attempts; try again in a few minutes.",
        ),
        "bk_smsmany_t" => ("پیامک‌ها زیاد بود", "رسائل كثيرة", "Too many messages"),
        "bk_smsmany_m" => (
            "پیامک‌های کد زیاد فرستاده شده؛ کمی بعد دوباره امتحان کنید.",
            "أُرسلت رسائل رموز كثيرة؛ أعد المحاولة بعد قليل.",
            "Too many code messages were sent; try again shortly.",
        ),
        "bk_cap_t" => (
            "نوبت‌های این شماره به سقف رسیده",
            "بلغ هذا الرقم الحد الأقصى من المواعيد",
            "This number has reached its limit of appointments",
        ),
        "bk_cap_m" => (
            "این شماره از قبل نوبت آینده دارد؛ برای نوبت دیگر با ما تماس بگیرید.",
            "لهذا الرقم موعد قادم بالفعل؛ اتصل بنا لحجز موعد آخر.",
            "This number already has an upcoming appointment; contact us for another.",
        ),
        "bk_smsfail_t" => (
            "پیامک فرستاده نشد",
            "تعذر إرسال الرسالة",
            "The message could not be sent",
        ),
        "bk_smsfail_m" => (
            "ارسال پیامک ناموفق بود؛ چند دقیقه بعد دوباره امتحان کنید.",
            "فشل إرسال الرسالة؛ أعد المحاولة بعد دقائق.",
            "Sending the text message failed; try again in a few minutes.",
        ),
        "bk_wrongmany_m" => (
            "کدهای نادرست زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
            "رموز خاطئة كثيرة؛ أعد المحاولة بعد دقائق.",
            "Too many wrong codes; try again in a few minutes.",
        ),
        "bk_wrongcode" => (
            "کد درست نیست؛ {n} بار دیگر می‌توانید امتحان کنید.",
            "الرمز غير صحيح؛ يمكنك المحاولة {n} مرات أخرى.",
            "That code is not right; you can try {n} more times.",
        ),
        "bk_link_t" => (
            "این پیوند معتبر نیست",
            "هذا الرابط غير صالح",
            "This link is not valid",
        ),
        "bk_link_m" => (
            "این پیوند معتبر نیست یا پیش‌تر به کار رفته است.",
            "هذا الرابط غير صالح أو سبق استخدامه.",
            "This link is not valid or has already been used.",
        ),
        "bk_any_soonest" => (
            "هر کدام (زودترین وقت)",
            "أي واحد (أقرب وقت)",
            "Any (earliest time)",
        ),
        "bk_any" => ("هر کدام", "أي واحد", "Any"),
        "bk_who" => (
            "نوبت با چه کسی باشد؟",
            "مع من تريد الموعد؟",
            "Who should the appointment be with?",
        ),
        "bk_sms" => (
            "کد تأیید نوبت شما در {site}: {code}",
            "رمز تأكيد موعدك في {site}: {code}",
            "Your appointment confirmation code at {site}: {code}",
        ),
        "bk_st_booked" => (
            "نوبت شما رزرو شد",
            "تم حجز موعدك",
            "Your appointment is booked",
        ),
        "bk_st_confirmed" => (
            "نوبت شما تأیید شد",
            "تم تأكيد موعدك",
            "Your appointment is confirmed",
        ),
        "bk_st_pending" => (
            "درخواست نوبت ثبت شد؛ پس از تأیید خبر می‌دهیم",
            "سُجّل طلب الموعد؛ سنخبرك بعد التأكيد",
            "Your request is recorded; we will tell you once it is confirmed",
        ),
        "bk_st_attended" => (
            "این نوبت انجام شد",
            "تم هذا الموعد",
            "This appointment took place",
        ),
        "bk_st_cancelled" => (
            "این نوبت لغو شد",
            "أُلغي هذا الموعد",
            "This appointment was cancelled",
        ),
        "bk_st_gone" => (
            "این نوبت دیگر برقرار نیست",
            "لم يعد هذا الموعد قائمًا",
            "This appointment no longer stands",
        ),
        "bk_none" => (
            "فعلاً نوبت آزادی نیست؛ لطفاً با ما تماس بگیرید.",
            "لا توجد مواعيد متاحة حاليًا؛ يرجى الاتصال بنا.",
            "There are no free appointments right now; please contact us.",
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
        "bk_off" => (
            "نوبت‌دهی آنلاین فعلاً در دسترس نیست.",
            "الحجز عبر الإنترنت غير متاح حاليًا.",
            "Online booking is not available right now.",
        ),
        "bk_off_call" => (
            "نوبت‌دهی آنلاین فعلاً در دسترس نیست؛ لطفاً تماس بگیرید.",
            "الحجز عبر الإنترنت غير متاح حاليًا؛ يرجى الاتصال بنا.",
            "Online booking is not available right now; please call us.",
        ),
        "bk_pick_service" => ("خدمت را انتخاب کنید:", "اختر الخدمة:", "Choose a service:"),
        "bk_service" => ("خدمت", "الخدمة", "Service"),
        "bk_with" => ("با", "مع", "With"),
        "bk_day" => ("روز", "اليوم", "Day"),
        "bk_time" => ("ساعت", "الساعة", "Time"),
        "bk_change" => ("تغییر", "تغيير", "Change"),
        "bk_pick_day" => ("روز را انتخاب کنید:", "اختر اليوم:", "Choose a day:"),
        "bk_book" => ("گرفتن نوبت", "احجز موعدًا", "Book"),
        "bk_pick_time" => ("ساعت را بزنید.", "اضغط على الساعة.", "tap a time."),
        "bk_full_name" => ("نام و نام خانوادگی", "الاسم الكامل", "Full name"),
        "bk_mobile" => ("موبایل", "الجوال", "Mobile"),
        "bk_day_full" => (
            "این روز وقت آزاد ندارد؛ روز دیگری را انتخاب کنید.",
            "لا توجد مواعيد في هذا اليوم؛ اختر يومًا آخر.",
            "This day has no free time; pick another day.",
        ),
        "bk_earlier" => ("روزهای قبل", "الأيام السابقة", "Earlier days"),
        "bk_later" => ("روزهای بعد", "الأيام التالية", "Later days"),
        "bk_back" => ("بازگشت", "رجوع", "Back"),
        "bk_back_home" => (
            "بازگشت به صفحهٔ اصلی",
            "العودة إلى الصفحة الرئيسية",
            "Back to the home page",
        ),
        "bk_tracking" => ("کد پیگیری", "رمز المتابعة", "Tracking code"),
        "bk_track_note" => (
            "کد پیگیری را نگه دارید؛ برای پیگیری یا تغییر نوبت آن را به ما بگویید.",
            "احتفظ برمز المتابعة؛ أخبرنا به لمتابعة موعدك أو تغييره.",
            "Keep the tracking code; tell us when you follow up or change the appointment.",
        ),
        "bk_your_appt" => ("نوبت شما", "موعدك", "Your appointment"),
        "bk_ticket" => ("برگهٔ نوبت", "قسيمة الموعد", "Appointment ticket"),
        "bk_ticket_link" => (
            "برگهٔ نوبت (قابل چاپ)",
            "قسيمة الموعد (للطباعة)",
            "Appointment ticket (printable)",
        ),
        "bk_print" => ("چاپ", "طباعة", "Print"),
        "bk_provider" => ("پزشک / مسئول", "المسؤول", "With"),
        "bk_place" => ("نشانی", "العنوان", "Address"),
        "bk_ticket_note" => (
            "این برگه را همراه داشته باشید و کد پیگیری را بگویید.",
            "أحضر هذه القسيمة معك واذكر رمز المتابعة.",
            "Bring this ticket and give the tracking code.",
        ),
        "bk_cancel_t" => ("لغو نوبت", "إلغاء الموعد", "Cancel appointment"),
        "bk_cancelled_now" => (
            "نوبت لغو شد",
            "أُلغي الموعد",
            "The appointment was cancelled",
        ),
        "bk_cancel_ask" => (
            "اگر نمی‌توانید بیایید، نوبت را لغو کنید تا وقت برای دیگران آزاد شود.",
            "إن لم تستطع الحضور، ألغِ الموعد ليتاح الوقت لغيرك.",
            "If you cannot come, cancel so the time is free for others.",
        ),
        "bk_cancel_no" => (
            "لغو آنلاین این نوبت دیگر ممکن نیست؛ لطفاً تماس بگیرید",
            "لم يعد الإلغاء عبر الإنترنت ممكنًا؛ يرجى الاتصال بنا",
            "Cancelling this appointment online is no longer possible; please call us",
        ),
        "bk_code_title" => ("کد تأیید", "رمز التأكيد", "Confirmation code"),
        "bk_code_h" => (
            "کد تأیید را وارد کنید",
            "أدخل رمز التأكيد",
            "Enter the confirmation code",
        ),
        "bk_code_p" => (
            "کد ۶ رقمی‌ای را که با پیامک فرستادیم وارد کنید. این وقت چند دقیقه برای شما نگه داشته می‌شود.",
            "أدخل الرمز المكوّن من 6 أرقام الذي أرسلناه بالرسالة. نحجز لك هذا الوقت لبضع دقائق.",
            "Enter the 6-digit code we sent by text message. We hold this time for you for a few minutes.",
        ),
        "bk_code_label" => ("کد تأیید", "رمز التأكيد", "Confirmation code"),
        "bk_confirm" => ("تأیید نوبت", "تأكيد الموعد", "Confirm appointment"),
        "bk_expired_t" => ("مهلت تمام شد", "انتهت المهلة", "Time ran out"),
        "bk_expired_h" => (
            "مهلت نگه‌داشتن این وقت تمام شد",
            "انتهت مهلة حجز هذا الوقت",
            "The hold on this time has run out",
        ),
        "bk_expired_p" => (
            "این وقت آزاد شد. اگر هنوز می‌خواهید، دوباره روز و ساعت را انتخاب کنید.",
            "أُتيح هذا الوقت. إن كنت ما زلت تريده، اختر اليوم والساعة من جديد.",
            "This time was released. If you still want it, choose the day and time again.",
        ),
        "bk_again" => ("انتخاب دوباره", "اختر من جديد", "Choose again"),
        "bk_taken_t" => (
            "این زمان گرفته شد",
            "هذا الوقت محجوز",
            "This time was taken",
        ),
        "bk_taken_h" => (
            "این زمان همین حالا گرفته شد",
            "حُجز هذا الوقت للتو",
            "This time was just taken",
        ),
        "bk_taken_p" => (
            "کس دیگری زودتر این ساعت را گرفت یا دیگر قابل رزرو نیست. انتخاب‌های شما مانده است؛ ساعت دیگری را بزنید.",
            "حجزه شخص آخر قبلك أو لم يعد متاحًا. اختياراتك محفوظة؛ اضغط على ساعة أخرى.",
            "Someone else took it first, or it can no longer be booked. Your choices are kept; tap another time.",
        ),
        "bk_other_time" => ("انتخاب ساعت دیگر", "اختر ساعة أخرى", "Choose another time"),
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
        "mark_done" => ("انجام شده", "تم", "Done"),
        "mark_later" => ("بعداً", "لاحقًا", "Later"),
        "mark_not_included" => ("شامل نیست", "غير مشمول", "Not included"),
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
        _ => {
            return karb_core::wording::text(
                key,
                match lang {
                    Lang::Fa => 0,
                    Lang::Ar => 1,
                    Lang::En | Lang::Pt => 2,
                },
            )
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
            let texts = [Lang::Fa, Lang::Ar, Lang::En].map(|l| t(l, &key));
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
