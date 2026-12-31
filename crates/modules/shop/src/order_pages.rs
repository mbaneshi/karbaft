//! The buyer's side of an order (shop step 2): `/cart`, `/checkout`,
//! `/checkout/{key}/{items}` (the form's address) and `/orders/{token}`
//! (the status page, the link a buyer keeps). Everything works without
//! script: the cart is in the address, and nothing about a visitor is stored
//! until an order is placed. None of these pages is in the sitemap, and each
//! asks not to be indexed.

use crate::address;
use crate::cart::{self, Delivery, Line, Problem};
use crate::order::{
    MAX_CLAIMS, Order, OrderState, PaymentClaim, PaymentMethod, PaymentState, TOKEN_BYTES, hash,
    is_token, real_card,
};
use karb_core::sdk::{
    Address, Answer, Lang, ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read,
    Refuse, Request, Value, Who, anyhow, async_trait, country_in, json, sqlx,
};
use serde_json::Map;

/// The order pages' fixed wording, by language code.
const WORDING: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[
            ("shop.cart", "سبد خرید"),
            ("shop.cart.empty", "سبد خرید خالی است."),
            ("shop.cart.add", "افزودن به سبد"),
            ("shop.cart.added", "به سبد افزوده شد."),
            ("shop.cart.qty", "تعداد"),
            ("shop.cart.more", "یکی بیشتر"),
            ("shop.cart.less", "یکی کمتر"),
            ("shop.cart.remove", "حذف"),
            ("shop.cart.unit", "هر عدد"),
            (
                "shop.cart.gone",
                "این کالا دیگر فروخته نمی‌شود و در جمع نیامده است.",
            ),
            ("shop.cart.stock", "ناموجود است و در جمع نیامده است."),
            (
                "shop.cart.price",
                "قیمتش با تماس است و در جمع نیامده است. از صفحهٔ کالا درخواست بفرستید.",
            ),
            ("shop.cart.items", "جمع کالاها"),
            ("shop.order.this", "سفارش"),
            ("shop.order.go", "ادامهٔ سفارش"),
            ("shop.order.title", "ثبت سفارش"),
            ("shop.order.summary", "سفارش شما"),
            ("shop.order.edit", "تغییر سبد"),
            (
                "shop.order.changed",
                "فهرست کالاها تغییر کرده است. آن را ببینید و دوباره ثبت کنید.",
            ),
            (
                "shop.order.left_out",
                "سفارش ثبت نشد، چون این کالا اکنون فروخته نمی‌شود:",
            ),
            (
                "shop.order.rest",
                "بقیهٔ سبد و آنچه نوشتید همین‌جاست. اگر بدون آن می‌خواهید، دوباره ثبت کنید.",
            ),
            (
                "shop.order.price_changed",
                "قیمت کالا یا هزینهٔ ارسال تغییر کرده و سفارش ثبت نشد. اگر جمع تازه را می‌پذیرید، دوباره ثبت کنید. جمع تازه:",
            ),
            (
                "shop.order.closed",
                "این فروشگاه اکنون سفارش اینترنتی نمی‌گیرد.",
            ),
            ("shop.order.buyer", "مشخصات گیرنده"),
            ("shop.order.name", "نام و نام خانوادگی"),
            ("shop.order.mobile", "موبایل"),
            ("shop.order.province", "استان"),
            ("shop.order.city", "شهر"),
            ("shop.order.address", "نشانی"),
            ("shop.order.postal", "کد پستی (اختیاری)"),
            ("shop.order.postal_bad", "کد پستی ده رقم است."),
            (
                "shop.order.postal_bad_pt",
                "کد پستی چهار رقم، خط تیره و سه رقم است: 1000-001",
            ),
            ("shop.order.note", "توضیح (اختیاری)"),
            ("shop.order.delivery", "روش ارسال"),
            ("shop.order.free", "رایگان"),
            (
                "shop.order.before_delivery",
                "هزینهٔ ارسال در این مبلغ نیست؛ با انتخاب روش ارسال معلوم می‌شود.",
            ),
            (
                "shop.busy",
                "سایت الان کمی شلوغ است. نوشته‌هایتان همین‌جا مانده؛ چند لحظهٔ دیگر دوباره بفرستید.",
            ),
            (
                "shop.limit",
                "تلاش‌ها زیاد بود. آنچه نوشته‌اید همین‌جا مانده است؛ چند دقیقه بعد دوباره بفرستید.",
            ),
            ("shop.order.pick_delivery", "یک روش ارسال انتخاب کنید."),
            ("shop.order.pick_payment", "یک روش پرداخت انتخاب کنید."),
            ("shop.order.total", "مبلغ کل"),
            ("shop.order.payment", "روش پرداخت"),
            ("shop.order.on_delivery", "پرداخت هنگام تحویل"),
            ("shop.order.card", "کارت به کارت"),
            (
                "shop.order.agree",
                "می‌پذیرم که این مشخصات برای رساندن سفارش نگه داشته شود.",
            ),
            ("shop.order.privacy", "حریم خصوصی"),
            ("shop.order.place", "ثبت سفارش"),
            ("shop.order.placed", "سفارش شما ثبت شد."),
            (
                "shop.order.already",
                "این فرم پیش‌تر فرستاده شده است. برای سفارش تازه، دوباره از سبد شروع کنید.",
            ),
            (
                "shop.order.card_later",
                "همین الان پولی پرداخت نمی‌شود؛ شمارهٔ کارت را بعد از تأیید سفارش در صفحهٔ سفارش می‌بینید.",
            ),
            (
                "shop.order.delivery_pay",
                "کالا را تحویل بگیرید و همان‌جا پرداخت کنید.",
            ),
            ("shop.order.not_payment", "ثبت سفارش، پرداخت نیست."),
            ("shop.order.sum_with", "مبلغ کل با"),
            ("shop.order.optional", "کد پستی و توضیح (اختیاری)"),
            ("shop.order.province_pick", "استان را انتخاب کنید"),
            (
                "shop.order.next_card",
                "مبلغ را به کارت زیر بریزید، سپس چهار رقم آخر کارت خود را پایین همین صفحه بنویسید.",
            ),
            (
                "shop.order.next_delivery",
                "اکنون کاری لازم نیست؛ فروشگاه سفارش را آماده می‌کند و پول را هنگام تحویل می‌دهید.",
            ),
            ("shop.order.stock_first", "ابتدا موجودی را تأیید می‌کنیم."),
            (
                "shop.order.card_wait",
                "اول موجودی را تأیید می‌کنیم. تا آن وقت پولی واریز نکنید؛ شمارهٔ کارت بعد از تأیید در همین صفحه می‌آید.",
            ),
            (
                "shop.order.money_back",
                "سفارش لغو شده است؛ پول شما برگردانده می‌شود.",
            ),
            (
                "shop.order.money_returned",
                "پول شما برگردانده شد. تاریخ برگشت:",
            ),
            (
                "shop.order.lost",
                "اگر این نشانی گم شد، با شمارهٔ سفارش به فروشگاه زنگ بزنید.",
            ),
            (
                "shop.order.here_card",
                "شمارهٔ کارت و وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            ),
            (
                "shop.order.here",
                "وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            ),
            (
                "shop.order.cancelled_ask",
                "این سفارش لغو شده است. اگر پرسشی دارید با فروشگاه تماس بگیرید.",
            ),
            ("shop.order.contact", "تماس با فروشگاه"),
            ("shop.order.copy", "کپی نشانی"),
            ("shop.order.copied", "کپی شد"),
            ("shop.order.tracking", "کد رهگیری مرسوله"),
            ("shop.order.number", "سفارش شمارهٔ"),
            ("shop.order.state", "وضعیت"),
            ("shop.order.state.new", "ثبت شد"),
            ("shop.order.state.confirmed", "تأیید شد"),
            ("shop.order.state.packed", "بسته‌بندی شد"),
            ("shop.order.state.sent", "فرستاده شد"),
            ("shop.order.state.delivered", "تحویل شد"),
            ("shop.order.state.cancelled", "لغو شد"),
            ("shop.order.pay_state", "پرداخت"),
            ("shop.order.pay.unpaid", "پرداخت‌نشده"),
            ("shop.order.pay.claimed", "در انتظار بررسی"),
            ("shop.order.pay.paid", "پرداخت شد"),
            ("shop.order.pay.refunded", "بازپرداخت شد"),
            ("shop.order.to", "موبایل گیرنده"),
            ("shop.pay.how", "پرداخت کارت به کارت"),
            ("shop.pay.send", "این مبلغ را به این کارت بریزید:"),
            ("shop.pay.holder", "به نام"),
            ("shop.pay.digits", "چهار رقم آخر کارت شما یا شمارهٔ پیگیری"),
            ("shop.pay.said", "پرداخت کردم"),
            (
                "shop.pay.thanks",
                "اعلام پرداخت رسید؛ پس از بررسی، وضعیت همین‌جا تغییر می‌کند.",
            ),
            (
                "shop.pay.bad",
                "فقط چهار رقم آخر کارت خودتان یا شمارهٔ پیگیری (حداکثر ۱۲ رقم) را بنویسید، نه کل شمارهٔ کارت.",
            ),
        ],
    ),
    (
        "ar",
        &[
            ("shop.cart", "سلة المشتريات"),
            ("shop.cart.empty", "السلة فارغة."),
            ("shop.cart.add", "أضف إلى السلة"),
            ("shop.cart.added", "أضيف إلى السلة."),
            ("shop.cart.qty", "الكمية"),
            ("shop.cart.more", "واحد إضافي"),
            ("shop.cart.less", "واحد أقل"),
            ("shop.cart.remove", "إزالة"),
            ("shop.cart.unit", "للقطعة"),
            ("shop.cart.gone", "لم يعد هذا المنتج معروضًا ولم يُحتسب."),
            ("shop.cart.stock", "غير متوفر ولم يُحتسب."),
            (
                "shop.cart.price",
                "سعره عند الاتصال ولم يُحتسب. أرسل طلبًا من صفحة المنتج.",
            ),
            ("shop.cart.items", "مجموع المنتجات"),
            ("shop.order.this", "اطلب"),
            ("shop.order.go", "متابعة الطلب"),
            ("shop.order.title", "إتمام الطلب"),
            ("shop.order.summary", "طلبك"),
            ("shop.order.edit", "تعديل السلة"),
            (
                "shop.order.changed",
                "تغيّرت قائمة المنتجات. راجعها ثم أرسل الطلب من جديد.",
            ),
            (
                "shop.order.left_out",
                "لم يُسجَّل الطلب لأن هذا المنتج غير متاح الآن:",
            ),
            (
                "shop.order.rest",
                "بقية السلة وما كتبته باقية هنا. إن أردت الطلب بدونه فأرسله من جديد.",
            ),
            (
                "shop.order.price_changed",
                "تغيّر سعر منتج أو تكلفة التوصيل ولم يُسجَّل الطلب. إن قبلت الإجمالي الجديد فأرسل الطلب من جديد. الإجمالي الجديد:",
            ),
            (
                "shop.order.closed",
                "لا يستقبل هذا المتجر الطلبات عبر الإنترنت حاليًا.",
            ),
            ("shop.order.buyer", "بيانات المستلم"),
            ("shop.order.name", "الاسم الكامل"),
            ("shop.order.mobile", "الجوال"),
            ("shop.order.province", "المحافظة"),
            ("shop.order.city", "المدينة"),
            ("shop.order.address", "العنوان"),
            ("shop.order.postal", "الرمز البريدي (اختياري)"),
            ("shop.order.postal_bad", "الرمز البريدي عشرة أرقام."),
            (
                "shop.order.postal_bad_pt",
                "الرمز البريدي أربعة أرقام ثم شرطة ثم ثلاثة: 1000-001",
            ),
            ("shop.order.note", "ملاحظة (اختيارية)"),
            ("shop.order.delivery", "طريقة التوصيل"),
            ("shop.order.free", "مجانًا"),
            (
                "shop.order.before_delivery",
                "لا يشمل هذا المبلغ تكلفة التوصيل؛ تظهر عند اختيار طريقة التوصيل.",
            ),
            (
                "shop.busy",
                "الموقع مشغول الآن. ما كتبته باقٍ هنا؛ أرسله من جديد بعد لحظات.",
            ),
            (
                "shop.limit",
                "المحاولات كثيرة. ما كتبته باقٍ هنا؛ أرسله من جديد بعد بضع دقائق.",
            ),
            ("shop.order.pick_delivery", "اختر طريقة التوصيل."),
            ("shop.order.pick_payment", "اختر طريقة الدفع."),
            ("shop.order.total", "الإجمالي"),
            ("shop.order.payment", "طريقة الدفع"),
            ("shop.order.on_delivery", "الدفع عند الاستلام"),
            ("shop.order.card", "تحويل من بطاقة إلى بطاقة"),
            (
                "shop.order.agree",
                "أوافق على حفظ هذه البيانات لإيصال الطلب.",
            ),
            ("shop.order.privacy", "سياسة الخصوصية"),
            ("shop.order.place", "إرسال الطلب"),
            ("shop.order.placed", "تم تسجيل طلبك."),
            (
                "shop.order.already",
                "سبق إرسال هذا النموذج. لطلب جديد ابدأ من السلة.",
            ),
            (
                "shop.order.card_later",
                "لا تدفع شيئًا الآن؛ سترى رقم البطاقة في صفحة الطلب بعد تأكيده.",
            ),
            ("shop.order.delivery_pay", "استلم البضاعة وادفع حينها."),
            ("shop.order.not_payment", "تسجيل الطلب ليس دفعًا."),
            ("shop.order.sum_with", "الإجمالي مع"),
            ("shop.order.optional", "الرمز البريدي وملاحظة (اختياريان)"),
            ("shop.order.province_pick", "اختر المحافظة"),
            (
                "shop.order.next_card",
                "حوّل المبلغ إلى البطاقة أدناه، ثم اكتب آخر أربعة أرقام من بطاقتك أسفل هذه الصفحة.",
            ),
            (
                "shop.order.next_delivery",
                "لا يلزم شيء الآن؛ يجهّز المتجر طلبك وتدفع عند الاستلام.",
            ),
            ("shop.order.stock_first", "نؤكّد توفر البضاعة أولًا."),
            (
                "shop.order.card_wait",
                "نؤكّد توفر البضاعة أولًا. لا تحوّل أي مبلغ قبل ذلك؛ يظهر رقم البطاقة في هذه الصفحة بعد التأكيد.",
            ),
            ("shop.order.money_back", "أُلغي الطلب، وسيُعاد إليك مالك."),
            ("shop.order.money_returned", "أُعيد إليك مالك. تاريخ الإعادة:"),
            (
                "shop.order.lost",
                "إن فقدت هذا الرابط فاتصل بالمتجر واذكر رقم الطلب.",
            ),
            (
                "shop.order.here_card",
                "يظهر رقم البطاقة وحالة الطلب في هذا الرابط؛ احتفظ به.",
            ),
            (
                "shop.order.here",
                "تظهر حالة الطلب في هذا الرابط؛ احتفظ به.",
            ),
            (
                "shop.order.cancelled_ask",
                "أُلغي هذا الطلب. إن كان لديك سؤال فاتصل بالمتجر.",
            ),
            ("shop.order.contact", "التواصل مع المتجر"),
            ("shop.order.copy", "نسخ الرابط"),
            ("shop.order.copied", "تم النسخ"),
            ("shop.order.tracking", "رقم تتبع الشحنة"),
            ("shop.order.number", "الطلب رقم"),
            ("shop.order.state", "الحالة"),
            ("shop.order.state.new", "مسجل"),
            ("shop.order.state.confirmed", "مؤكد"),
            ("shop.order.state.packed", "تم التغليف"),
            ("shop.order.state.sent", "أُرسل"),
            ("shop.order.state.delivered", "تم التسليم"),
            ("shop.order.state.cancelled", "أُلغي"),
            ("shop.order.pay_state", "الدفع"),
            ("shop.order.pay.unpaid", "غير مدفوع"),
            ("shop.order.pay.claimed", "قيد المراجعة"),
            ("shop.order.pay.paid", "مدفوع"),
            ("shop.order.pay.refunded", "أُعيد المبلغ"),
            ("shop.order.to", "جوال المستلم"),
            ("shop.pay.how", "الدفع بالتحويل"),
            ("shop.pay.send", "حوّل هذا المبلغ إلى هذه البطاقة:"),
            ("shop.pay.holder", "باسم"),
            (
                "shop.pay.digits",
                "آخر أربعة أرقام من بطاقتك أو رقم المتابعة",
            ),
            ("shop.pay.said", "لقد دفعت"),
            (
                "shop.pay.thanks",
                "وصلنا إشعار الدفع، وستتغير الحالة هنا بعد التحقق.",
            ),
            (
                "shop.pay.bad",
                "اكتب آخر أربعة أرقام من بطاقتك فقط أو رقم المتابعة (١٢ رقماً على الأكثر)، لا رقم البطاقة كاملاً.",
            ),
        ],
    ),
    (
        "en",
        &[
            ("shop.cart", "Cart"),
            ("shop.cart.empty", "Your cart is empty."),
            ("shop.cart.add", "Add to cart"),
            ("shop.cart.added", "Added to your cart."),
            ("shop.cart.qty", "Quantity"),
            ("shop.cart.more", "One more"),
            ("shop.cart.less", "One less"),
            ("shop.cart.remove", "Remove"),
            ("shop.cart.unit", "Each"),
            (
                "shop.cart.gone",
                "This product is no longer sold and is not in the total.",
            ),
            ("shop.cart.stock", "Out of stock and not in the total."),
            (
                "shop.cart.price",
                "Its price is on request and is not in the total. Send a request from its page.",
            ),
            ("shop.cart.items", "Items total"),
            ("shop.order.this", "Order this"),
            ("shop.order.go", "Continue to order"),
            ("shop.order.title", "Checkout"),
            ("shop.order.summary", "Your order"),
            ("shop.order.edit", "Change the cart"),
            (
                "shop.order.changed",
                "The list has changed. Check it and place the order again.",
            ),
            (
                "shop.order.left_out",
                "The order was not placed: this product cannot be bought now:",
            ),
            (
                "shop.order.rest",
                "The rest of your cart and what you typed are still here. To order without it, place the order again.",
            ),
            (
                "shop.order.price_changed",
                "A price or the delivery cost has changed and the order was not placed. If you accept the new total, place the order again. New total:",
            ),
            (
                "shop.order.closed",
                "This store is not taking online orders right now.",
            ),
            ("shop.order.buyer", "Who receives it"),
            ("shop.order.name", "Full name"),
            ("shop.order.mobile", "Mobile"),
            ("shop.order.province", "Province"),
            ("shop.order.city", "City"),
            ("shop.order.address", "Address"),
            ("shop.order.postal", "Postal code (optional)"),
            ("shop.order.postal_bad", "A postal code has ten digits."),
            (
                "shop.order.postal_bad_pt",
                "A postal code looks like 1000-001.",
            ),
            ("shop.order.note", "Note (optional)"),
            ("shop.order.delivery", "Delivery"),
            ("shop.order.free", "Free"),
            (
                "shop.order.before_delivery",
                "Delivery is not in this amount; it shows once you choose a way of delivery.",
            ),
            (
                "shop.busy",
                "The site is busy right now. What you typed is still here; please send it again in a moment.",
            ),
            (
                "shop.limit",
                "Too many tries. What you typed is still here; send it again in a few minutes.",
            ),
            ("shop.order.pick_delivery", "Choose a way of delivery."),
            ("shop.order.pick_payment", "Choose a way to pay."),
            ("shop.order.total", "Total"),
            ("shop.order.payment", "Payment"),
            ("shop.order.on_delivery", "Pay on delivery"),
            ("shop.order.card", "Card-to-card transfer"),
            (
                "shop.order.agree",
                "I agree that these details are kept to deliver my order.",
            ),
            ("shop.order.privacy", "Privacy"),
            ("shop.order.place", "Place order"),
            ("shop.order.placed", "Your order is placed."),
            (
                "shop.order.already",
                "This form was already sent. For a new order, start again from the cart.",
            ),
            (
                "shop.order.card_later",
                "Nothing is paid now; you see the card number on the order's page once the order is confirmed.",
            ),
            (
                "shop.order.delivery_pay",
                "Receive the goods and pay there and then.",
            ),
            (
                "shop.order.not_payment",
                "Placing the order is not a payment.",
            ),
            ("shop.order.sum_with", "Total with"),
            ("shop.order.optional", "Postal code and note (optional)"),
            ("shop.order.province_pick", "Choose a province"),
            (
                "shop.order.next_card",
                "Transfer the amount to the card below, then write your card's last four digits further down.",
            ),
            (
                "shop.order.next_delivery",
                "Nothing to do now; the store prepares your order and you pay on delivery.",
            ),
            (
                "shop.order.stock_first",
                "We confirm the goods are available first.",
            ),
            (
                "shop.order.card_wait",
                "We confirm the goods are available first. Do not transfer any money until then; the card number appears on this page once confirmed.",
            ),
            (
                "shop.order.money_back",
                "The order is cancelled; your money will be returned.",
            ),
            (
                "shop.order.money_returned",
                "Your money was returned. Date:",
            ),
            (
                "shop.order.lost",
                "If you lose this address, call the store with the order number.",
            ),
            (
                "shop.order.here_card",
                "The card number and the state of your order appear at this address; keep it.",
            ),
            (
                "shop.order.here",
                "The state of your order appears at this address; keep it.",
            ),
            (
                "shop.order.cancelled_ask",
                "This order was cancelled. If you have a question, contact the store.",
            ),
            ("shop.order.contact", "Contact the store"),
            ("shop.order.copy", "Copy the address"),
            ("shop.order.copied", "Copied"),
            ("shop.order.tracking", "Parcel tracking code"),
            ("shop.order.number", "Order"),
            ("shop.order.state", "Status"),
            ("shop.order.state.new", "Received"),
            ("shop.order.state.confirmed", "Confirmed"),
            ("shop.order.state.packed", "Packed"),
            ("shop.order.state.sent", "Sent"),
            ("shop.order.state.delivered", "Delivered"),
            ("shop.order.state.cancelled", "Cancelled"),
            ("shop.order.pay_state", "Payment"),
            ("shop.order.pay.unpaid", "Not paid"),
            ("shop.order.pay.claimed", "Being checked"),
            ("shop.order.pay.paid", "Paid"),
            ("shop.order.pay.refunded", "Refunded"),
            ("shop.order.to", "Recipient's mobile"),
            ("shop.pay.how", "Paying by transfer"),
            ("shop.pay.send", "Transfer this amount to this card:"),
            ("shop.pay.holder", "In the name of"),
            (
                "shop.pay.digits",
                "Your card's last four digits or the tracking number",
            ),
            ("shop.pay.said", "I have paid"),
            (
                "shop.pay.thanks",
                "We have your note; the status changes here once it is checked.",
            ),
            (
                "shop.pay.bad",
                "Write only the last four digits of your card, or the tracking number (at most 12 digits), not the whole card number.",
            ),
        ],
    ),
    (
        "pt",
        &[(
            "shop.order.postal_bad_pt",
            "O código postal tem o formato 1000-001.",
        )],
    ),
];

/// What the buyer's tick agreed to, in the page's language; stored on the
/// order.
pub(crate) fn consent_text(lang: Option<Lang>) -> &'static str {
    let code = match lang.unwrap_or_default() {
        Lang::Fa => "fa",
        Lang::Ar => "ar",
        _ => "en",
    };
    WORDING
        .iter()
        .find(|(block, _)| *block == code)
        .and_then(|(_, texts)| texts.iter().find(|(key, _)| *key == "shop.order.agree"))
        .map_or("", |(_, text)| text)
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    // An order stores this sentence as what the buyer agreed to. `consent_text`
    // reads three blocks: a site does not start with one of them lacking it,
    // nor with a fourth, whose page would show what no order records.
    let blocks = WORDING.iter().filter(|(_, texts)| {
        texts
            .iter()
            .any(|(key, text)| *key == "shop.order.agree" && !text.is_empty())
    });
    assert!(
        blocks.count() == 3,
        "shop.order.agree: a language is without it, or one is new"
    );
    m.wording(WORDING);
    m.address(PublicPage {
        path: "/cart",
        load: cart_page,
        template: "shop/cart.html",
        intake: None,
    });
    m.address(Checkout);
    m.address(OrderForm);
    m.address(PublicPage {
        path: "/orders/{token}",
        load: order_page,
        template: "shop/order.html",
        intake: Some(<PaymentClaim as karb_core::sdk::Entity>::TYPE),
    });
    m.templates(&[
        ("shop/cart.html", include_str!("../templates/cart.html")),
        (
            "shop/checkout.html",
            include_str!("../templates/checkout.html"),
        ),
        ("shop/order.html", include_str!("../templates/order.html")),
        (
            "shop/order_link.html",
            include_str!("../templates/order_link.html"),
        ),
        ("shop/tray.html", include_str!("../templates/tray.html")),
        (
            "shop/order_style.html",
            include_str!("../templates/order_style.html"),
        ),
    ]);
}

fn failed(e: anyhow::Error) -> PageError {
    PageError::Failed(e)
}

fn line_json(line: &Line) -> Value {
    json!({
        "slug": line.slug,
        "name": line.name,
        "photo": line.photo,
        "price_rial": line.price_rial,
        "qty": line.qty,
        "total_rial": line.total_rial,
        "problem": line.problem.map(|p| match p {
            Problem::Gone => "gone",
            Problem::OutOfStock => "stock",
            Problem::NoPrice => "price",
        }),
    })
}

/// A cart address: the items and the chosen delivery method.
fn address(lines: &[(String, u32)], delivery: Option<&str>) -> String {
    let items = cart::write_items(lines.iter().map(|(s, q)| (s.as_str(), *q)));
    match delivery {
        Some(id) => format!("items={items}&delivery={id}"),
        None => format!("items={items}"),
    }
}

/// The list priced from the catalogue, with the address of every change a
/// plain link can make to it. `items` is what can be bought now, as the
/// order form posts it: a line that cannot is shown and left out.
async fn quote(
    read: &mut Read,
    wanted: &[(String, u32)],
    delivery: Option<&str>,
) -> Result<Value, PageError> {
    let methods: Vec<Delivery> = cart::deliveries(read.conn()).await.map_err(failed)?;
    // The way the buyer chose (`?delivery=`), or the only one there is. With
    // several and none chosen there is none: nothing is chosen for the buyer.
    let chosen = delivery
        .and_then(|id| methods.iter().find(|m| m.id == id))
        .or(match methods.as_slice() {
            [only] => Some(only),
            _ => None,
        });
    let chosen_id = chosen.map(|m| m.id.as_str());

    let mut lines = vec![];
    let mut buyable = vec![];
    let mut total: i64 = 0;
    for (at, (slug, qty)) in wanted.iter().enumerate() {
        let line = cart::line(read.conn(), slug, *qty).await.map_err(failed)?;
        if line.problem.is_none() {
            buyable.push((slug.clone(), *qty));
            total = total.saturating_add(line.total_rial);
        }
        let with = |qty: u32| {
            let mut next = wanted.to_vec();
            next[at].1 = qty;
            address(&next, chosen_id)
        };
        let mut without = wanted.to_vec();
        without.remove(at);
        let mut row = line_json(&line);
        row["less"] = json!((*qty > 1).then(|| with(qty - 1)));
        row["more"] = json!((*qty < cart::MAX_QTY).then(|| with(qty + 1)));
        row["without"] = json!(address(&without, chosen_id));
        lines.push(row);
    }
    let delivery_rial = chosen.map_or(0, |m| m.price_rial);
    let deliveries: Vec<Value> = methods
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "name": m.name,
                "price_rial": m.price_rial,
                "total_rial": total.saturating_add(m.price_rial),
                "chosen": Some(m.id.as_str()) == chosen_id,
                "query": address(wanted, Some(&m.id)),
            })
        })
        .collect();
    let items = cart::write_items(buyable.iter().map(|(s, q)| (s.as_str(), *q)));
    Ok(json!({
        // Everything asked for, as the browser's own cart keeps it.
        "cart": cart::write_items(wanted.iter().map(|(s, q)| (s.as_str(), *q))),
        "items": items,
        "lines": lines,
        "items_rial": total,
        "delivery": deliveries,
        "delivery_rial": delivery_rial,
        "delivery_chosen": chosen_id.is_some(),
        "total_rial": total.saturating_add(delivery_rial),
        "checkout": match chosen_id {
            Some(id) => format!("items={items}&delivery={id}"),
            None => format!("items={items}"),
        },
    }))
}

fn cart_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let given = input.query.get("items");
        let wanted = cart::read_items(given.map_or("", String::as_str));
        let mut data = quote(
            read,
            &wanted,
            input.query.get("delivery").map(String::as_str),
        )
        .await?;
        data["given"] = json!(given.is_some());
        data["ordering"] = json!(cart::ordering(read.conn()).await.map_err(failed)?);
        Ok(data)
    })
}

/// What the order form needs, for a one-time key and a list.
async fn form(
    read: &mut Read,
    key: String,
    items: &str,
    delivery: Option<&str>,
) -> Result<Value, PageError> {
    let wanted = cart::read_items(items);
    let mut data = quote(read, &wanted, delivery).await?;
    let settings = cart::settings(read.conn()).await.map_err(failed)?;
    data["on_delivery"] = json!(settings.allows(PaymentMethod::OnDelivery));
    data["card"] = json!(settings.allows(PaymentMethod::Card));
    data["ordering"] = json!(cart::ordering(read.conn()).await.map_err(failed)?);
    data["action"] = json!(format!("/checkout/{key}/{}", items_in_path(&wanted)));
    data["key"] = json!(key);
    let country = country_in(read.conn()).await.map_err(failed)?;
    let rule = address::of(country).map_err(failed)?;
    data["provinces"] = json!(rule.regions);
    data["postal_bad"] = json!(rule.postal_bad);
    Ok(data)
}

/// The list as a path segment (`slug:qty,...`, never empty).
fn items_in_path(wanted: &[(String, u32)]) -> String {
    match cart::write_items(wanted.iter().map(|(s, q)| (s.as_str(), *q))) {
        items if items.is_empty() => "-".to_owned(),
        items => items,
    }
}

/// A new order form's secret key: `TOKEN_BYTES` random bytes in lowercase hex.
fn form_key() -> String {
    rand::random::<[u8; TOKEN_BYTES]>()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

static CHECKOUT: PublicPage = PublicPage {
    path: "/checkout",
    load: checkout_page,
    template: "shop/checkout.html",
    intake: None,
};

/// Where a cart becomes an order: it leads on to a form with a key of its own.
struct Checkout;

#[async_trait]
impl Address for Checkout {
    fn path(&self) -> &'static str {
        CHECKOUT.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&CHECKOUT)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let query = |name: &str| req.query.get(name).map(String::as_str);
        let wanted = cart::read_items(query("items").unwrap_or(""));
        let failed = |e: anyhow::Error| Refuse::Failed(e.to_string());
        let mut read = req.read().await?;
        if wanted.is_empty() || !cart::ordering(read.conn()).await.map_err(failed)? {
            drop(read);
            return CHECKOUT.answer(req).await;
        }
        // The form lives at an address that holds its key, so Back returns to
        // the same key and a second send is recognised.
        let chosen = query("delivery")
            .filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
            .map_or_else(String::new, |id| format!("?delivery={id}"));
        let (key, items) = (form_key(), items_in_path(&wanted));
        Ok(Answer::Go(format!("/checkout/{key}/{items}{chosen}")))
    }
}

/// The checkout of an empty cart, or of a shop that takes no orders.
fn checkout_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let items = input.query.get("items").map_or("", String::as_str);
        let delivery = input.query.get("delivery").map(String::as_str);
        form(read, form_key(), items, delivery).await
    })
}

/// The order with this token, if there is one.
async fn by_token(read: &mut Read, token: &str) -> Result<Option<Order>, PageError> {
    let data: Option<String> = sqlx::query_scalar(
        "SELECT data FROM shop_shop_order WHERE json_extract(data, '$.token_hash') = ?",
    )
    .bind(hash(token))
    .fetch_optional(read.conn())
    .await
    .map_err(|e| failed(e.into()))?;
    data.map(|d| serde_json::from_str(&d))
        .transpose()
        .map_err(|e| failed(e.into()))
}

/// The form's own address. It shows the form and nothing of any order.
static ORDER_FORM: PublicPage = PublicPage {
    path: "/checkout/{key}/{items}",
    load: checkout_form_page,
    template: "shop/checkout.html",
    intake: Some("shop_order"),
};

/// The checkout with the buyer's form: a stored order has an address only its
/// token opens.
struct OrderForm;

#[async_trait]
impl Address for OrderForm {
    fn path(&self) -> &'static str {
        ORDER_FORM.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&ORDER_FORM)
    }
    fn fill(&self, sent: &mut Map<String, Value>, _path: &str, key: &str) {
        // The server's own: whatever was posted here is written over. The
        // record keeps only a hash of it.
        sent.insert("token".to_owned(), json!(key));
        // A way to pay is the buyer's to name: a send without one is refused
        // under its field rather than given the record's default.
        sent.entry("payment_method").or_insert_with(|| json!(""));
    }
    fn then(&self, sent: &Map<String, Value>, _path: &str) -> String {
        let token = sent.get("token").and_then(Value::as_str).unwrap_or("");
        format!("/orders/{token}?placed=1")
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        ORDER_FORM.answer(req).await
    }
}

fn checkout_form_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let key = input.params.get("key").cloned().unwrap_or_default();
        if !is_token(&key) {
            return Err(PageError::NotFound);
        }
        let items = input.params.get("items").map_or("", String::as_str);
        let delivery = input.query.get("delivery").map(String::as_str);
        form(read, key, items, delivery).await
    })
}

/// `••••••••567`: the last three digits of a number, and nothing of one that
/// is not a number.
fn masked(mobile: &str) -> Option<String> {
    let tail = mobile.get(mobile.len().checked_sub(3)?..)?;
    (mobile.len() >= 10).then(|| format!("{}{tail}", "•".repeat(mobile.len() - 3)))
}

/// Still owed something: its goods, or its money back. Such an order's page
/// stays readable while the shop is switched off.
fn open(order: &Order) -> bool {
    match order.state {
        OrderState::Delivered => false,
        OrderState::Cancelled => matches!(
            order.payment_state,
            PaymentState::Claimed | PaymentState::Paid
        ),
        _ => true,
    }
}

fn order_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let token = input.params.get("token").cloned().unwrap_or_default();
        if !is_token(&token) {
            return Err(PageError::NotFound);
        }
        let order = by_token(read, &token).await?.ok_or(PageError::NotFound)?;
        let settings = cart::settings(read.conn()).await.map_err(failed)?;
        let owes = order.payment_method == PaymentMethod::Card
            && order.state != OrderState::Cancelled
            && matches!(
                order.payment_state,
                PaymentState::Unpaid | PaymentState::Claimed
            );
        // The form goes once the order has taken all the claims it takes.
        let claims: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM shop_shop_payment_claim c
             JOIN shop_shop_order o ON o.id = json_extract(c.data, '$.order')
             WHERE json_extract(o.data, '$.token_hash') = ?",
        )
        .bind(hash(&token))
        .fetch_one(read.conn())
        .await
        .map_err(|e| failed(e.into()))?;
        // Only once the store has confirmed the order: nothing is to be paid
        // for goods it may not have.
        let card = (owes && order.state != OrderState::New && real_card(&settings.card_number))
            .then(|| json!({"number": settings.card_number, "holder": settings.card_holder}));
        Ok(json!({
            "token": token,
            "number": order.number,
            "state": order.state,
            "payment_state": order.payment_state,
            "payment_method": order.payment_method,
            "returned_on": order.returned_on,
            "tracking_code": order.tracking_code,
            "lines": order.lines,
            "items_rial": order.items_rial,
            "delivery_name": order.delivery_name,
            "delivery_rial": order.delivery_rial,
            "total_rial": order.total_rial,
            "mobile": order.mobile.as_deref().and_then(masked),
            "card": card,
            "claimable": claims < MAX_CLAIMS,
            "readable_while_off": open(&order),
            "ordering": cart::ordering(read.conn()).await.map_err(failed)?,
            "placed": input.query.get("placed").is_some_and(|v| v == "1"),
            "note": settings.after_note,
        }))
    })
}

#[cfg(test)]
mod form_key_tests {
    use super::{PageInput, Read, checkout_page, form_key, is_token, order_page};
    use karb_core::sdk::json;
    use karb_core::sdk::testkit::TestSite;

    #[test]
    fn a_form_key_is_a_token_and_no_two_are_alike() {
        let keys: std::collections::HashSet<String> = (0..64).map(|_| form_key()).collect();
        assert_eq!(keys.len(), 64);
        assert!(keys.iter().all(|k| is_token(k)), "{keys:?}");
    }

    #[tokio::test]
    async fn the_checkout_page_gives_its_form_a_new_key_each_time() {
        let s = TestSite::new(vec![Box::new(crate::Shop)]).await;
        let mut keys = Vec::new();
        for _ in 0..2 {
            let mut read = Read::begin(s.pool()).await.unwrap();
            let data = checkout_page(&mut read, PageInput::default())
                .await
                .unwrap();
            keys.push(data["key"].as_str().unwrap().to_owned());
        }
        assert!(keys.iter().all(|k| is_token(k)), "{keys:?}");
        assert_ne!(keys[0], keys[1]);
    }

    #[tokio::test]
    async fn the_order_page_shows_the_tracking_code_the_order_holds() {
        let s = TestSite::new(vec![Box::new(crate::Shop)]).await;
        let category = json!({"name": "c", "slug": "c", "position": 1, "attributes": [],
            "published": true});
        let category = s.create("shop_category", category).await.unwrap();
        let product = json!({"name": "x", "slug": "x", "code": "x", "category": category,
            "price_rial": 1_000,
            "in_stock": true, "photos": [], "description": "", "attributes": [],
            "published": true});
        s.create("shop_product", product).await.unwrap();
        let courier = json!({"name": "c", "price_rial": 0, "position": 1, "active": true});
        let courier = s.create("shop_delivery_method", courier).await.unwrap();
        let settings = json!({"key": "site", "on_delivery": true, "card": false,
            "card_number": "", "card_holder": "", "after_note": ""});
        s.create("shop_settings", settings).await.unwrap();
        let token = "ab".repeat(24);
        let data = json!({"items": "x:1", "delivery": courier, "payment_method": "on_delivery",
            "name": "n", "mobile": "09121234567", "province": "فارس", "city": "c",
            "address": "a", "postal_code": "", "note": "", "agree": "1",
            "token": token, "key": token, "quoted": format!("{courier}=1000")});
        let visitor = s.visitor();
        let out = s
            .run_as(&visitor, "shop_order.intake", json!({ "data": data }))
            .await
            .unwrap();
        let id = out["id"].as_str().unwrap();
        let shown = async || {
            let mut read = Read::begin(s.pool()).await.unwrap();
            let mut input = PageInput::default();
            input.params.insert("token".into(), token.clone());
            order_page(&mut read, input).await.unwrap()["tracking_code"].clone()
        };
        assert_eq!(shown().await, "");
        for (state, seen, code) in [
            ("confirmed", "new", ""),
            ("packed", "confirmed", ""),
            ("sent", "packed", "21130-4455"),
        ] {
            let input = json!({"id": id, "state": state, "tracking_code": code,
                "seen_state": seen, "seen_payment": "unpaid"});
            s.run("shop_order.set_state", input).await.unwrap();
        }
        assert_eq!(shown().await, "21130-4455");
    }
}
