//! The booking pages' fixed wording (`bk_*`), by language code: the words of
//! the public booking flow the server renders and of the theme's booking
//! block. Moved here from the server's tables word for word, so the module
//! carries its own words in every language it has.

/// `key → [(language code, text)]`.
pub(crate) const BOOKING_WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "bk_closed_t",
        &[
            ("fa", "نوبت‌دهی در دسترس نیست"),
            ("ar", "الحجز غير متاح"),
            ("en", "Booking is not available"),
            ("pt", "A marcação não está disponível"),
        ],
    ),
    (
        "bk_closed_m",
        &[
            ("fa", "این بخش نوبت‌دهی بسته شده یا وجود ندارد."),
            ("ar", "قسم الحجز هذا مغلق أو غير موجود."),
            ("en", "This booking section is closed or does not exist."),
            ("pt", "Esta secção de marcações está fechada ou não existe."),
        ],
    ),
    (
        "bk_unknown_t",
        &[
            ("fa", "این نوبت پیدا نشد"),
            ("ar", "لم يُعثر على هذا الموعد"),
            ("en", "Appointment not found"),
            ("pt", "Marcação não encontrada"),
        ],
    ),
    (
        "bk_unknown_m",
        &[
            ("fa", "نشانی درست نیست یا این نوبت دیگر وجود ندارد."),
            ("ar", "العنوان غير صحيح أو لم يعد الموعد موجودًا."),
            (
                "en",
                "The address is wrong or the appointment no longer exists.",
            ),
            ("pt", "A ligação está errada ou a marcação já não existe."),
        ],
    ),
    (
        "bk_many_t",
        &[
            ("fa", "تلاش‌ها زیاد بود"),
            ("ar", "محاولات كثيرة"),
            ("en", "Too many attempts"),
            ("pt", "Demasiadas tentativas"),
        ],
    ),
    (
        "bk_many_m",
        &[
            ("fa", "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید."),
            ("ar", "محاولات كثيرة؛ أعد المحاولة بعد دقائق."),
            ("en", "Too many attempts; try again in a few minutes."),
            (
                "pt",
                "Demasiadas tentativas; volte a tentar dentro de alguns minutos.",
            ),
        ],
    ),
    (
        "bk_smsmany_t",
        &[
            ("fa", "پیامک‌ها زیاد بود"),
            ("ar", "رسائل كثيرة"),
            ("en", "Too many messages"),
            ("pt", "Demasiadas mensagens"),
        ],
    ),
    (
        "bk_smsmany_m",
        &[
            (
                "fa",
                "پیامک‌های کد زیاد فرستاده شده؛ کمی بعد دوباره امتحان کنید.",
            ),
            ("ar", "أُرسلت رسائل رموز كثيرة؛ أعد المحاولة بعد قليل."),
            ("en", "Too many code messages were sent; try again shortly."),
            (
                "pt",
                "Foram enviadas demasiadas mensagens com códigos; volte a tentar daqui a pouco.",
            ),
        ],
    ),
    (
        "bk_cap_t",
        &[
            ("fa", "نوبت‌های این شماره به سقف رسیده"),
            ("ar", "بلغ هذا الرقم الحد الأقصى من المواعيد"),
            ("en", "This number has reached its limit of appointments"),
            ("pt", "Este número atingiu o limite de marcações"),
        ],
    ),
    (
        "bk_cap_m",
        &[
            (
                "fa",
                "این شماره از قبل نوبت آینده دارد؛ برای نوبت دیگر با ما تماس بگیرید.",
            ),
            ("ar", "لهذا الرقم موعد قادم بالفعل؛ اتصل بنا لحجز موعد آخر."),
            (
                "en",
                "This number already has an upcoming appointment; contact us for another.",
            ),
            (
                "pt",
                "Este número já tem uma marcação futura; contacte-nos para fazer outra.",
            ),
        ],
    ),
    (
        "bk_smsfail_t",
        &[
            ("fa", "پیامک فرستاده نشد"),
            ("ar", "تعذر إرسال الرسالة"),
            ("en", "The message could not be sent"),
            ("pt", "Não foi possível enviar a mensagem"),
        ],
    ),
    (
        "bk_smsfail_m",
        &[
            (
                "fa",
                "ارسال پیامک ناموفق بود؛ چند دقیقه بعد دوباره امتحان کنید.",
            ),
            ("ar", "فشل إرسال الرسالة؛ أعد المحاولة بعد دقائق."),
            (
                "en",
                "Sending the text message failed; try again in a few minutes.",
            ),
            (
                "pt",
                "O envio do SMS falhou; volte a tentar dentro de alguns minutos.",
            ),
        ],
    ),
    (
        "bk_wrongmany_m",
        &[
            (
                "fa",
                "کدهای نادرست زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
            ),
            ("ar", "رموز خاطئة كثيرة؛ أعد المحاولة بعد دقائق."),
            ("en", "Too many wrong codes; try again in a few minutes."),
            (
                "pt",
                "Demasiados códigos errados; volte a tentar dentro de alguns minutos.",
            ),
        ],
    ),
    (
        "bk_wrongcode",
        &[
            ("fa", "کد درست نیست؛ {n} بار دیگر می‌توانید امتحان کنید."),
            ("ar", "الرمز غير صحيح؛ يمكنك المحاولة {n} مرات أخرى."),
            ("en", "That code is not right; you can try {n} more times."),
            ("pt", "O código não está certo; pode tentar mais {n} vezes."),
        ],
    ),
    (
        "bk_link_t",
        &[
            ("fa", "این پیوند معتبر نیست"),
            ("ar", "هذا الرابط غير صالح"),
            ("en", "This link is not valid"),
            ("pt", "Esta ligação não é válida"),
        ],
    ),
    (
        "bk_link_m",
        &[
            ("fa", "این پیوند معتبر نیست یا پیش‌تر به کار رفته است."),
            ("ar", "هذا الرابط غير صالح أو سبق استخدامه."),
            ("en", "This link is not valid or has already been used."),
            ("pt", "Esta ligação não é válida ou já foi utilizada."),
        ],
    ),
    (
        "bk_any_soonest",
        &[
            ("fa", "هر کدام (زودترین وقت)"),
            ("ar", "أي واحد (أقرب وقت)"),
            ("en", "Any (earliest time)"),
            ("pt", "Qualquer um (hora mais próxima)"),
        ],
    ),
    (
        "bk_any",
        &[
            ("fa", "هر کدام"),
            ("ar", "أي واحد"),
            ("en", "Any"),
            ("pt", "Qualquer um"),
        ],
    ),
    (
        "bk_who",
        &[
            ("fa", "نوبت با چه کسی باشد؟"),
            ("ar", "مع من تريد الموعد؟"),
            ("en", "Who should the appointment be with?"),
            ("pt", "Com quem pretende a marcação?"),
        ],
    ),
    (
        "bk_sms",
        &[
            ("fa", "کد تأیید نوبت شما در {site}: {code}"),
            ("ar", "رمز تأكيد موعدك في {site}: {code}"),
            ("en", "Your appointment confirmation code at {site}: {code}"),
            (
                "pt",
                "O seu código de confirmação da marcação em {site}: {code}",
            ),
        ],
    ),
    (
        "bk_st_booked",
        &[
            ("fa", "نوبت شما رزرو شد"),
            ("ar", "تم حجز موعدك"),
            ("en", "Your appointment is booked"),
            ("pt", "A sua marcação está feita"),
        ],
    ),
    (
        "bk_st_confirmed",
        &[
            ("fa", "نوبت شما تأیید شد"),
            ("ar", "تم تأكيد موعدك"),
            ("en", "Your appointment is confirmed"),
            ("pt", "A sua marcação está confirmada"),
        ],
    ),
    (
        "bk_st_pending",
        &[
            ("fa", "درخواست نوبت ثبت شد؛ پس از تأیید خبر می‌دهیم"),
            ("ar", "سُجّل طلب الموعد؛ سنخبرك بعد التأكيد"),
            (
                "en",
                "Your request is recorded; we will tell you once it is confirmed",
            ),
            (
                "pt",
                "O seu pedido ficou registado; o estabelecimento responde-lhe",
            ),
        ],
    ),
    (
        "bk_st_attended",
        &[
            ("fa", "این نوبت انجام شد"),
            ("ar", "تم هذا الموعد"),
            ("en", "This appointment took place"),
            ("pt", "Esta marcação já se realizou"),
        ],
    ),
    (
        "bk_st_cancelled",
        &[
            ("fa", "این نوبت لغو شد"),
            ("ar", "أُلغي هذا الموعد"),
            ("en", "This appointment was cancelled"),
            ("pt", "Esta marcação foi cancelada"),
        ],
    ),
    (
        "bk_st_gone",
        &[
            ("fa", "این نوبت دیگر برقرار نیست"),
            ("ar", "لم يعد هذا الموعد قائمًا"),
            ("en", "This appointment no longer stands"),
            ("pt", "Esta marcação já não está válida"),
        ],
    ),
    (
        "bk_none",
        &[
            ("fa", "فعلاً نوبت آزادی نیست؛ لطفاً با ما تماس بگیرید."),
            ("ar", "لا توجد مواعيد متاحة حاليًا؛ يرجى الاتصال بنا."),
            (
                "en",
                "There are no free appointments right now; please contact us.",
            ),
            ("pt", "De momento não há horários livres; contacte-nos."),
        ],
    ),
    (
        "bk_off",
        &[
            ("fa", "نوبت‌دهی آنلاین فعلاً در دسترس نیست."),
            ("ar", "الحجز عبر الإنترنت غير متاح حاليًا."),
            ("en", "Online booking is not available right now."),
            ("pt", "A marcação online não está disponível de momento."),
        ],
    ),
    (
        "bk_off_call",
        &[
            ("fa", "نوبت‌دهی آنلاین فعلاً در دسترس نیست؛ لطفاً تماس بگیرید."),
            ("ar", "الحجز عبر الإنترنت غير متاح حاليًا؛ يرجى الاتصال بنا."),
            (
                "en",
                "Online booking is not available right now; please call us.",
            ),
            (
                "pt",
                "A marcação online não está disponível de momento; ligue-nos.",
            ),
        ],
    ),
    (
        "bk_pick_service",
        &[
            ("fa", "خدمت را انتخاب کنید:"),
            ("ar", "اختر الخدمة:"),
            ("en", "Choose a service:"),
            ("pt", "Escolha um serviço:"),
        ],
    ),
    (
        "bk_service",
        &[
            ("fa", "خدمت"),
            ("ar", "الخدمة"),
            ("en", "Service"),
            ("pt", "Serviço"),
        ],
    ),
    (
        "bk_with",
        &[("fa", "با"), ("ar", "مع"), ("en", "With"), ("pt", "Com")],
    ),
    (
        "bk_day",
        &[("fa", "روز"), ("ar", "اليوم"), ("en", "Day"), ("pt", "Dia")],
    ),
    (
        "bk_time",
        &[
            ("fa", "ساعت"),
            ("ar", "الساعة"),
            ("en", "Time"),
            ("pt", "Hora"),
        ],
    ),
    (
        "bk_change",
        &[
            ("fa", "تغییر"),
            ("ar", "تغيير"),
            ("en", "Change"),
            ("pt", "Alterar"),
        ],
    ),
    (
        "bk_pick_day",
        &[
            ("fa", "روز را انتخاب کنید:"),
            ("ar", "اختر اليوم:"),
            ("en", "Choose a day:"),
            ("pt", "Escolha um dia:"),
        ],
    ),
    (
        "bk_book",
        &[
            ("fa", "گرفتن نوبت"),
            ("ar", "احجز موعدًا"),
            ("en", "Book"),
            ("pt", "Marcar"),
        ],
    ),
    (
        "bk_pick_time",
        &[
            ("fa", "ساعت را بزنید."),
            ("ar", "اضغط على الساعة."),
            ("en", "tap a time."),
            ("pt", "escolha uma hora."),
        ],
    ),
    (
        "bk_full_name",
        &[
            ("fa", "نام و نام خانوادگی"),
            ("ar", "الاسم الكامل"),
            ("en", "Full name"),
            ("pt", "Nome completo"),
        ],
    ),
    (
        "bk_mobile",
        &[
            ("fa", "موبایل"),
            ("ar", "الجوال"),
            ("en", "Mobile"),
            ("pt", "Telemóvel"),
        ],
    ),
    (
        "bk_day_full",
        &[
            ("fa", "این روز وقت آزاد ندارد؛ روز دیگری را انتخاب کنید."),
            ("ar", "لا توجد مواعيد في هذا اليوم؛ اختر يومًا آخر."),
            ("en", "This day has no free time; pick another day."),
            ("pt", "Este dia não tem horas livres; escolha outro dia."),
        ],
    ),
    (
        "bk_earlier",
        &[
            ("fa", "روزهای قبل"),
            ("ar", "الأيام السابقة"),
            ("en", "Earlier days"),
            ("pt", "Dias anteriores"),
        ],
    ),
    (
        "bk_later",
        &[
            ("fa", "روزهای بعد"),
            ("ar", "الأيام التالية"),
            ("en", "Later days"),
            ("pt", "Dias seguintes"),
        ],
    ),
    (
        "bk_back",
        &[
            ("fa", "بازگشت"),
            ("ar", "رجوع"),
            ("en", "Back"),
            ("pt", "Voltar"),
        ],
    ),
    (
        "bk_back_home",
        &[
            ("fa", "بازگشت به صفحهٔ اصلی"),
            ("ar", "العودة إلى الصفحة الرئيسية"),
            ("en", "Back to the home page"),
            ("pt", "Voltar à página inicial"),
        ],
    ),
    (
        "bk_tracking",
        &[
            ("fa", "کد پیگیری"),
            ("ar", "رمز المتابعة"),
            ("en", "Tracking code"),
            ("pt", "Código de acompanhamento"),
        ],
    ),
    (
        "bk_track_note",
        &[
            (
                "fa",
                "کد پیگیری را نگه دارید؛ برای پیگیری یا تغییر نوبت آن را به ما بگویید.",
            ),
            (
                "ar",
                "احتفظ برمز المتابعة؛ أخبرنا به لمتابعة موعدك أو تغييره.",
            ),
            (
                "en",
                "Keep the tracking code; tell us when you follow up or change the appointment.",
            ),
            (
                "pt",
                "Guarde o código de acompanhamento; indique-o quando nos contactar ou alterar a marcação.",
            ),
        ],
    ),
    (
        "bk_your_appt",
        &[
            ("fa", "نوبت شما"),
            ("ar", "موعدك"),
            ("en", "Your appointment"),
            ("pt", "A sua marcação"),
        ],
    ),
    (
        "bk_ticket",
        &[
            ("fa", "برگهٔ نوبت"),
            ("ar", "قسيمة الموعد"),
            ("en", "Appointment ticket"),
            ("pt", "Comprovativo de marcação"),
        ],
    ),
    (
        "bk_ticket_link",
        &[
            ("fa", "برگهٔ نوبت (قابل چاپ)"),
            ("ar", "قسيمة الموعد (للطباعة)"),
            ("en", "Appointment ticket (printable)"),
            ("pt", "Comprovativo de marcação (para imprimir)"),
        ],
    ),
    (
        "bk_print",
        &[
            ("fa", "چاپ"),
            ("ar", "طباعة"),
            ("en", "Print"),
            ("pt", "Imprimir"),
        ],
    ),
    (
        "bk_provider",
        &[
            ("fa", "پزشک / مسئول"),
            ("ar", "المسؤول"),
            ("en", "With"),
            ("pt", "Com"),
        ],
    ),
    (
        "bk_place",
        &[
            ("fa", "نشانی"),
            ("ar", "العنوان"),
            ("en", "Address"),
            ("pt", "Morada"),
        ],
    ),
    (
        "bk_ticket_note",
        &[
            ("fa", "این برگه را همراه داشته باشید و کد پیگیری را بگویید."),
            ("ar", "أحضر هذه القسيمة معك واذكر رمز المتابعة."),
            ("en", "Bring this ticket and give the tracking code."),
            (
                "pt",
                "Traga este comprovativo e indique o código de acompanhamento.",
            ),
        ],
    ),
    (
        "bk_cancel_t",
        &[
            ("fa", "لغو نوبت"),
            ("ar", "إلغاء الموعد"),
            ("en", "Cancel appointment"),
            ("pt", "Cancelar a marcação"),
        ],
    ),
    (
        "bk_cancelled_now",
        &[
            ("fa", "نوبت لغو شد"),
            ("ar", "أُلغي الموعد"),
            ("en", "The appointment was cancelled"),
            ("pt", "A marcação foi cancelada"),
        ],
    ),
    (
        "bk_cancel_ask",
        &[
            (
                "fa",
                "اگر نمی‌توانید بیایید، نوبت را لغو کنید تا وقت برای دیگران آزاد شود.",
            ),
            ("ar", "إن لم تستطع الحضور، ألغِ الموعد ليتاح الوقت لغيرك."),
            (
                "en",
                "If you cannot come, cancel so the time is free for others.",
            ),
            (
                "pt",
                "Se não puder comparecer, cancele para libertar a hora para outra pessoa.",
            ),
        ],
    ),
    (
        "bk_cancel_no",
        &[
            ("fa", "لغو آنلاین این نوبت دیگر ممکن نیست؛ لطفاً تماس بگیرید"),
            ("ar", "لم يعد الإلغاء عبر الإنترنت ممكنًا؛ يرجى الاتصال بنا"),
            (
                "en",
                "Cancelling this appointment online is no longer possible; please call us",
            ),
            (
                "pt",
                "Já não é possível cancelar esta marcação online; ligue-nos",
            ),
        ],
    ),
    (
        "bk_code_title",
        &[
            ("fa", "کد تأیید"),
            ("ar", "رمز التأكيد"),
            ("en", "Confirmation code"),
            ("pt", "Código de confirmação"),
        ],
    ),
    (
        "bk_code_h",
        &[
            ("fa", "کد تأیید را وارد کنید"),
            ("ar", "أدخل رمز التأكيد"),
            ("en", "Enter the confirmation code"),
            ("pt", "Introduza o código de confirmação"),
        ],
    ),
    (
        "bk_code_p",
        &[
            (
                "fa",
                "کد ۶ رقمی‌ای را که با پیامک فرستادیم وارد کنید. این وقت چند دقیقه برای شما نگه داشته می‌شود.",
            ),
            (
                "ar",
                "أدخل الرمز المكوّن من 6 أرقام الذي أرسلناه بالرسالة. نحجز لك هذا الوقت لبضع دقائق.",
            ),
            (
                "en",
                "Enter the 6-digit code we sent by text message. We hold this time for you for a few minutes.",
            ),
            (
                "pt",
                "Introduza o código de 6 dígitos que enviámos por SMS. Guardamos esta hora para si durante alguns minutos.",
            ),
        ],
    ),
    (
        "bk_code_label",
        &[
            ("fa", "کد تأیید"),
            ("ar", "رمز التأكيد"),
            ("en", "Confirmation code"),
            ("pt", "Código de confirmação"),
        ],
    ),
    (
        "bk_confirm",
        &[
            ("fa", "تأیید نوبت"),
            ("ar", "تأكيد الموعد"),
            ("en", "Confirm appointment"),
            ("pt", "Confirmar a marcação"),
        ],
    ),
    (
        "bk_expired_t",
        &[
            ("fa", "مهلت تمام شد"),
            ("ar", "انتهت المهلة"),
            ("en", "Time ran out"),
            ("pt", "O tempo acabou"),
        ],
    ),
    (
        "bk_expired_h",
        &[
            ("fa", "مهلت نگه‌داشتن این وقت تمام شد"),
            ("ar", "انتهت مهلة حجز هذا الوقت"),
            ("en", "The hold on this time has run out"),
            ("pt", "A reserva desta hora terminou"),
        ],
    ),
    (
        "bk_expired_p",
        &[
            (
                "fa",
                "این وقت آزاد شد. اگر هنوز می‌خواهید، دوباره روز و ساعت را انتخاب کنید.",
            ),
            (
                "ar",
                "أُتيح هذا الوقت. إن كنت ما زلت تريده، اختر اليوم والساعة من جديد.",
            ),
            (
                "en",
                "This time was released. If you still want it, choose the day and time again.",
            ),
            (
                "pt",
                "Esta hora foi libertada. Se ainda a quiser, escolha de novo o dia e a hora.",
            ),
        ],
    ),
    (
        "bk_again",
        &[
            ("fa", "انتخاب دوباره"),
            ("ar", "اختر من جديد"),
            ("en", "Choose again"),
            ("pt", "Escolher de novo"),
        ],
    ),
    (
        "bk_taken_t",
        &[
            ("fa", "این زمان گرفته شد"),
            ("ar", "هذا الوقت محجوز"),
            ("en", "This time was taken"),
            ("pt", "Essa hora foi ocupada"),
        ],
    ),
    (
        "bk_taken_h",
        &[
            ("fa", "این زمان همین حالا گرفته شد"),
            ("ar", "حُجز هذا الوقت للتو"),
            ("en", "This time was just taken"),
            ("pt", "Essa hora acabou de ser ocupada"),
        ],
    ),
    (
        "bk_taken_p",
        &[
            (
                "fa",
                "کس دیگری زودتر این ساعت را گرفت یا دیگر قابل رزرو نیست. انتخاب‌های شما مانده است؛ ساعت دیگری را بزنید.",
            ),
            (
                "ar",
                "حجزه شخص آخر قبلك أو لم يعد متاحًا. اختياراتك محفوظة؛ اضغط على ساعة أخرى.",
            ),
            (
                "en",
                "Someone else took it first, or it can no longer be booked. Your choices are kept; tap another time.",
            ),
            (
                "pt",
                "Alguém a marcou primeiro, ou já não pode ser marcada. As suas escolhas foram mantidas; escolha outra hora.",
            ),
        ],
    ),
    (
        "bk_other_time",
        &[
            ("fa", "انتخاب ساعت دیگر"),
            ("ar", "اختر ساعة أخرى"),
            ("en", "Choose another time"),
            ("pt", "Escolher outra hora"),
        ],
    ),
];
