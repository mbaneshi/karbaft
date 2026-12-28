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
    Lang, ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read, Value, anyhow,
    country_in, json, sqlx,
};

/// The order pages' fixed wording, by language code.
const WORDING: &[(&str, &[(&str, &str)])] = &[
    (
        "shop.cart",
        &[("fa", "سبد خرید"), ("ar", "سلة المشتريات"), ("en", "Cart")],
    ),
    (
        "shop.cart.empty",
        &[
            ("fa", "سبد خرید خالی است."),
            ("ar", "السلة فارغة."),
            ("en", "Your cart is empty."),
        ],
    ),
    (
        "shop.cart.add",
        &[
            ("fa", "افزودن به سبد"),
            ("ar", "أضف إلى السلة"),
            ("en", "Add to cart"),
        ],
    ),
    (
        "shop.cart.added",
        &[
            ("fa", "به سبد افزوده شد."),
            ("ar", "أضيف إلى السلة."),
            ("en", "Added to your cart."),
        ],
    ),
    (
        "shop.cart.qty",
        &[("fa", "تعداد"), ("ar", "الكمية"), ("en", "Quantity")],
    ),
    (
        "shop.cart.more",
        &[
            ("fa", "یکی بیشتر"),
            ("ar", "واحد إضافي"),
            ("en", "One more"),
        ],
    ),
    (
        "shop.cart.less",
        &[("fa", "یکی کمتر"), ("ar", "واحد أقل"), ("en", "One less")],
    ),
    (
        "shop.cart.remove",
        &[("fa", "حذف"), ("ar", "إزالة"), ("en", "Remove")],
    ),
    (
        "shop.cart.unit",
        &[("fa", "هر عدد"), ("ar", "للقطعة"), ("en", "Each")],
    ),
    (
        "shop.cart.gone",
        &[
            ("fa", "این کالا دیگر فروخته نمی‌شود و در جمع نیامده است."),
            ("ar", "لم يعد هذا المنتج معروضًا ولم يُحتسب."),
            (
                "en",
                "This product is no longer sold and is not in the total.",
            ),
        ],
    ),
    (
        "shop.cart.stock",
        &[
            ("fa", "ناموجود است و در جمع نیامده است."),
            ("ar", "غير متوفر ولم يُحتسب."),
            ("en", "Out of stock and not in the total."),
        ],
    ),
    (
        "shop.cart.price",
        &[
            (
                "fa",
                "قیمتش با تماس است و در جمع نیامده است. از صفحهٔ کالا درخواست بفرستید.",
            ),
            ("ar", "سعره عند الاتصال ولم يُحتسب. أرسل طلبًا من صفحة المنتج."),
            (
                "en",
                "Its price is on request and is not in the total. Send a request from its page.",
            ),
        ],
    ),
    (
        "shop.cart.items",
        &[
            ("fa", "جمع کالاها"),
            ("ar", "مجموع المنتجات"),
            ("en", "Items total"),
        ],
    ),
    (
        "shop.order.this",
        &[("fa", "سفارش"), ("ar", "اطلب"), ("en", "Order this")],
    ),
    (
        "shop.order.go",
        &[
            ("fa", "ادامهٔ سفارش"),
            ("ar", "متابعة الطلب"),
            ("en", "Continue to order"),
        ],
    ),
    (
        "shop.order.title",
        &[
            ("fa", "ثبت سفارش"),
            ("ar", "إتمام الطلب"),
            ("en", "Checkout"),
        ],
    ),
    (
        "shop.order.summary",
        &[("fa", "سفارش شما"), ("ar", "طلبك"), ("en", "Your order")],
    ),
    (
        "shop.order.edit",
        &[
            ("fa", "تغییر سبد"),
            ("ar", "تعديل السلة"),
            ("en", "Change the cart"),
        ],
    ),
    (
        "shop.order.changed",
        &[
            (
                "fa",
                "فهرست کالاها تغییر کرده است. آن را ببینید و دوباره ثبت کنید.",
            ),
            ("ar", "تغيّرت قائمة المنتجات. راجعها ثم أرسل الطلب من جديد."),
            (
                "en",
                "The list has changed. Check it and place the order again.",
            ),
        ],
    ),
    (
        "shop.order.left_out",
        &[
            ("fa", "سفارش ثبت نشد، چون این کالا اکنون فروخته نمی‌شود:"),
            ("ar", "لم يُسجَّل الطلب لأن هذا المنتج غير متاح الآن:"),
            (
                "en",
                "The order was not placed: this product cannot be bought now:",
            ),
        ],
    ),
    (
        "shop.order.rest",
        &[
            (
                "fa",
                "بقیهٔ سبد و آنچه نوشتید همین‌جاست. اگر بدون آن می‌خواهید، دوباره ثبت کنید.",
            ),
            (
                "ar",
                "بقية السلة وما كتبته باقية هنا. إن أردت الطلب بدونه فأرسله من جديد.",
            ),
            (
                "en",
                "The rest of your cart and what you typed are still here. To order without it, place the order again.",
            ),
        ],
    ),
    (
        "shop.order.price_changed",
        &[
            (
                "fa",
                "قیمت کالا یا هزینهٔ ارسال تغییر کرده و سفارش ثبت نشد. اگر جمع تازه را می‌پذیرید، دوباره ثبت کنید. جمع تازه:",
            ),
            (
                "ar",
                "تغيّر سعر منتج أو تكلفة التوصيل ولم يُسجَّل الطلب. إن قبلت الإجمالي الجديد فأرسل الطلب من جديد. الإجمالي الجديد:",
            ),
            (
                "en",
                "A price or the delivery cost has changed and the order was not placed. If you accept the new total, place the order again. New total:",
            ),
        ],
    ),
    (
        "shop.order.closed",
        &[
            ("fa", "این فروشگاه اکنون سفارش اینترنتی نمی‌گیرد."),
            ("ar", "لا يستقبل هذا المتجر الطلبات عبر الإنترنت حاليًا."),
            ("en", "This store is not taking online orders right now."),
        ],
    ),
    (
        "shop.order.buyer",
        &[
            ("fa", "مشخصات گیرنده"),
            ("ar", "بيانات المستلم"),
            ("en", "Who receives it"),
        ],
    ),
    (
        "shop.order.name",
        &[
            ("fa", "نام و نام خانوادگی"),
            ("ar", "الاسم الكامل"),
            ("en", "Full name"),
        ],
    ),
    (
        "shop.order.mobile",
        &[("fa", "موبایل"), ("ar", "الجوال"), ("en", "Mobile")],
    ),
    (
        "shop.order.province",
        &[("fa", "استان"), ("ar", "المحافظة"), ("en", "Province")],
    ),
    (
        "shop.order.city",
        &[("fa", "شهر"), ("ar", "المدينة"), ("en", "City")],
    ),
    (
        "shop.order.address",
        &[("fa", "نشانی"), ("ar", "العنوان"), ("en", "Address")],
    ),
    (
        "shop.order.postal",
        &[
            ("fa", "کد پستی (اختیاری)"),
            ("ar", "الرمز البريدي (اختياري)"),
            ("en", "Postal code (optional)"),
        ],
    ),
    (
        "shop.order.postal_bad",
        &[
            ("fa", "کد پستی ده رقم است."),
            ("ar", "الرمز البريدي عشرة أرقام."),
            ("en", "A postal code has ten digits."),
        ],
    ),
    (
        "shop.order.postal_bad_pt",
        &[
            ("fa", "کد پستی چهار رقم، خط تیره و سه رقم است: 1000-001"),
            ("ar", "الرمز البريدي أربعة أرقام ثم شرطة ثم ثلاثة: 1000-001"),
            ("en", "A postal code looks like 1000-001."),
            ("pt", "O código postal tem o formato 1000-001."),
        ],
    ),
    (
        "shop.order.note",
        &[
            ("fa", "توضیح (اختیاری)"),
            ("ar", "ملاحظة (اختيارية)"),
            ("en", "Note (optional)"),
        ],
    ),
    (
        "shop.order.delivery",
        &[
            ("fa", "روش ارسال"),
            ("ar", "طريقة التوصيل"),
            ("en", "Delivery"),
        ],
    ),
    (
        "shop.order.free",
        &[("fa", "رایگان"), ("ar", "مجانًا"), ("en", "Free")],
    ),
    (
        "shop.order.before_delivery",
        &[
            (
                "fa",
                "هزینهٔ ارسال در این مبلغ نیست؛ با انتخاب روش ارسال معلوم می‌شود.",
            ),
            (
                "ar",
                "لا يشمل هذا المبلغ تكلفة التوصيل؛ تظهر عند اختيار طريقة التوصيل.",
            ),
            (
                "en",
                "Delivery is not in this amount; it shows once you choose a way of delivery.",
            ),
        ],
    ),
    (
        "shop.busy",
        &[
            (
                "fa",
                "سایت الان کمی شلوغ است. نوشته‌هایتان همین‌جا مانده؛ چند لحظهٔ دیگر دوباره بفرستید.",
            ),
            (
                "ar",
                "الموقع مشغول الآن. ما كتبته باقٍ هنا؛ أرسله من جديد بعد لحظات.",
            ),
            (
                "en",
                "The site is busy right now. What you typed is still here; please send it again in a moment.",
            ),
        ],
    ),
    (
        "shop.limit",
        &[
            (
                "fa",
                "تلاش‌ها زیاد بود. آنچه نوشته‌اید همین‌جا مانده است؛ چند دقیقه بعد دوباره بفرستید.",
            ),
            (
                "ar",
                "المحاولات كثيرة. ما كتبته باقٍ هنا؛ أرسله من جديد بعد بضع دقائق.",
            ),
            (
                "en",
                "Too many tries. What you typed is still here; send it again in a few minutes.",
            ),
        ],
    ),
    (
        "shop.order.pick_delivery",
        &[
            ("fa", "یک روش ارسال انتخاب کنید."),
            ("ar", "اختر طريقة التوصيل."),
            ("en", "Choose a way of delivery."),
        ],
    ),
    (
        "shop.order.pick_payment",
        &[
            ("fa", "یک روش پرداخت انتخاب کنید."),
            ("ar", "اختر طريقة الدفع."),
            ("en", "Choose a way to pay."),
        ],
    ),
    (
        "shop.order.total",
        &[("fa", "مبلغ کل"), ("ar", "الإجمالي"), ("en", "Total")],
    ),
    (
        "shop.order.payment",
        &[
            ("fa", "روش پرداخت"),
            ("ar", "طريقة الدفع"),
            ("en", "Payment"),
        ],
    ),
    (
        "shop.order.on_delivery",
        &[
            ("fa", "پرداخت هنگام تحویل"),
            ("ar", "الدفع عند الاستلام"),
            ("en", "Pay on delivery"),
        ],
    ),
    (
        "shop.order.card",
        &[
            ("fa", "کارت به کارت"),
            ("ar", "تحويل من بطاقة إلى بطاقة"),
            ("en", "Card-to-card transfer"),
        ],
    ),
    (
        "shop.order.agree",
        &[
            (
                "fa",
                "می‌پذیرم که این مشخصات برای رساندن سفارش نگه داشته شود.",
            ),
            ("ar", "أوافق على حفظ هذه البيانات لإيصال الطلب."),
            (
                "en",
                "I agree that these details are kept to deliver my order.",
            ),
        ],
    ),
    (
        "shop.order.privacy",
        &[
            ("fa", "حریم خصوصی"),
            ("ar", "سياسة الخصوصية"),
            ("en", "Privacy"),
        ],
    ),
    (
        "shop.order.place",
        &[
            ("fa", "ثبت سفارش"),
            ("ar", "إرسال الطلب"),
            ("en", "Place order"),
        ],
    ),
    (
        "shop.order.placed",
        &[
            ("fa", "سفارش شما ثبت شد."),
            ("ar", "تم تسجيل طلبك."),
            ("en", "Your order is placed."),
        ],
    ),
    (
        "shop.order.already",
        &[
            (
                "fa",
                "این فرم پیش‌تر فرستاده شده است. برای سفارش تازه، دوباره از سبد شروع کنید.",
            ),
            ("ar", "سبق إرسال هذا النموذج. لطلب جديد ابدأ من السلة."),
            (
                "en",
                "This form was already sent. For a new order, start again from the cart.",
            ),
        ],
    ),
    (
        "shop.order.card_later",
        &[
            (
                "fa",
                "همین الان پولی پرداخت نمی‌شود؛ شمارهٔ کارت را بعد از تأیید سفارش در صفحهٔ سفارش می‌بینید.",
            ),
            (
                "ar",
                "لا تدفع شيئًا الآن؛ سترى رقم البطاقة في صفحة الطلب بعد تأكيده.",
            ),
            (
                "en",
                "Nothing is paid now; you see the card number on the order's page once the order is confirmed.",
            ),
        ],
    ),
    (
        "shop.order.delivery_pay",
        &[
            ("fa", "کالا را تحویل بگیرید و همان‌جا پرداخت کنید."),
            ("ar", "استلم البضاعة وادفع حينها."),
            ("en", "Receive the goods and pay there and then."),
        ],
    ),
    (
        "shop.order.not_payment",
        &[
            ("fa", "ثبت سفارش، پرداخت نیست."),
            ("ar", "تسجيل الطلب ليس دفعًا."),
            ("en", "Placing the order is not a payment."),
        ],
    ),
    (
        "shop.order.sum_with",
        &[
            ("fa", "مبلغ کل با"),
            ("ar", "الإجمالي مع"),
            ("en", "Total with"),
        ],
    ),
    (
        "shop.order.optional",
        &[
            ("fa", "کد پستی و توضیح (اختیاری)"),
            ("ar", "الرمز البريدي وملاحظة (اختياريان)"),
            ("en", "Postal code and note (optional)"),
        ],
    ),
    (
        "shop.order.province_pick",
        &[
            ("fa", "استان را انتخاب کنید"),
            ("ar", "اختر المحافظة"),
            ("en", "Choose a province"),
        ],
    ),
    (
        "shop.order.next_card",
        &[
            (
                "fa",
                "مبلغ را به کارت زیر بریزید، سپس چهار رقم آخر کارت خود را پایین همین صفحه بنویسید.",
            ),
            (
                "ar",
                "حوّل المبلغ إلى البطاقة أدناه، ثم اكتب آخر أربعة أرقام من بطاقتك أسفل هذه الصفحة.",
            ),
            (
                "en",
                "Transfer the amount to the card below, then write your card's last four digits further down.",
            ),
        ],
    ),
    (
        "shop.order.next_delivery",
        &[
            (
                "fa",
                "اکنون کاری لازم نیست؛ فروشگاه سفارش را آماده می‌کند و پول را هنگام تحویل می‌دهید.",
            ),
            ("ar", "لا يلزم شيء الآن؛ يجهّز المتجر طلبك وتدفع عند الاستلام."),
            (
                "en",
                "Nothing to do now; the store prepares your order and you pay on delivery.",
            ),
        ],
    ),
    (
        "shop.order.stock_first",
        &[
            ("fa", "ابتدا موجودی را تأیید می‌کنیم."),
            ("ar", "نؤكّد توفر البضاعة أولًا."),
            ("en", "We confirm the goods are available first."),
        ],
    ),
    (
        "shop.order.card_wait",
        &[
            (
                "fa",
                "اول موجودی را تأیید می‌کنیم. تا آن وقت پولی واریز نکنید؛ شمارهٔ کارت بعد از تأیید در همین صفحه می‌آید.",
            ),
            (
                "ar",
                "نؤكّد توفر البضاعة أولًا. لا تحوّل أي مبلغ قبل ذلك؛ يظهر رقم البطاقة في هذه الصفحة بعد التأكيد.",
            ),
            (
                "en",
                "We confirm the goods are available first. Do not transfer any money until then; the card number appears on this page once confirmed.",
            ),
        ],
    ),
    (
        "shop.order.money_back",
        &[
            ("fa", "سفارش لغو شده است؛ پول شما برگردانده می‌شود."),
            ("ar", "أُلغي الطلب، وسيُعاد إليك مالك."),
            ("en", "The order is cancelled; your money will be returned."),
        ],
    ),
    (
        "shop.order.money_returned",
        &[
            ("fa", "پول شما برگردانده شد. تاریخ برگشت:"),
            ("ar", "أُعيد إليك مالك. تاريخ الإعادة:"),
            ("en", "Your money was returned. Date:"),
        ],
    ),
    (
        "shop.order.lost",
        &[
            (
                "fa",
                "اگر این نشانی گم شد، با شمارهٔ سفارش به فروشگاه زنگ بزنید.",
            ),
            ("ar", "إن فقدت هذا الرابط فاتصل بالمتجر واذكر رقم الطلب."),
            (
                "en",
                "If you lose this address, call the store with the order number.",
            ),
        ],
    ),
    (
        "shop.order.here_card",
        &[
            (
                "fa",
                "شمارهٔ کارت و وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            ),
            (
                "ar",
                "يظهر رقم البطاقة وحالة الطلب في هذا الرابط؛ احتفظ به.",
            ),
            (
                "en",
                "The card number and the state of your order appear at this address; keep it.",
            ),
        ],
    ),
    (
        "shop.order.here",
        &[
            (
                "fa",
                "وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            ),
            ("ar", "تظهر حالة الطلب في هذا الرابط؛ احتفظ به."),
            (
                "en",
                "The state of your order appears at this address; keep it.",
            ),
        ],
    ),
    (
        "shop.order.cancelled_ask",
        &[
            (
                "fa",
                "این سفارش لغو شده است. اگر پرسشی دارید با فروشگاه تماس بگیرید.",
            ),
            ("ar", "أُلغي هذا الطلب. إن كان لديك سؤال فاتصل بالمتجر."),
            (
                "en",
                "This order was cancelled. If you have a question, contact the store.",
            ),
        ],
    ),
    (
        "shop.order.contact",
        &[
            ("fa", "تماس با فروشگاه"),
            ("ar", "التواصل مع المتجر"),
            ("en", "Contact the store"),
        ],
    ),
    (
        "shop.order.copy",
        &[
            ("fa", "کپی نشانی"),
            ("ar", "نسخ الرابط"),
            ("en", "Copy the address"),
        ],
    ),
    (
        "shop.order.copied",
        &[("fa", "کپی شد"), ("ar", "تم النسخ"), ("en", "Copied")],
    ),
    (
        "shop.order.tracking",
        &[
            ("fa", "کد رهگیری مرسوله"),
            ("ar", "رقم تتبع الشحنة"),
            ("en", "Parcel tracking code"),
        ],
    ),
    (
        "shop.order.number",
        &[("fa", "سفارش شمارهٔ"), ("ar", "الطلب رقم"), ("en", "Order")],
    ),
    (
        "shop.order.state",
        &[("fa", "وضعیت"), ("ar", "الحالة"), ("en", "Status")],
    ),
    (
        "shop.order.state.new",
        &[("fa", "ثبت شد"), ("ar", "مسجل"), ("en", "Received")],
    ),
    (
        "shop.order.state.confirmed",
        &[("fa", "تأیید شد"), ("ar", "مؤكد"), ("en", "Confirmed")],
    ),
    (
        "shop.order.state.packed",
        &[
            ("fa", "بسته‌بندی شد"),
            ("ar", "تم التغليف"),
            ("en", "Packed"),
        ],
    ),
    (
        "shop.order.state.sent",
        &[("fa", "فرستاده شد"), ("ar", "أُرسل"), ("en", "Sent")],
    ),
    (
        "shop.order.state.delivered",
        &[
            ("fa", "تحویل شد"),
            ("ar", "تم التسليم"),
            ("en", "Delivered"),
        ],
    ),
    (
        "shop.order.state.cancelled",
        &[("fa", "لغو شد"), ("ar", "أُلغي"), ("en", "Cancelled")],
    ),
    (
        "shop.order.pay_state",
        &[("fa", "پرداخت"), ("ar", "الدفع"), ("en", "Payment")],
    ),
    (
        "shop.order.pay.unpaid",
        &[
            ("fa", "پرداخت‌نشده"),
            ("ar", "غير مدفوع"),
            ("en", "Not paid"),
        ],
    ),
    (
        "shop.order.pay.claimed",
        &[
            ("fa", "در انتظار بررسی"),
            ("ar", "قيد المراجعة"),
            ("en", "Being checked"),
        ],
    ),
    (
        "shop.order.pay.paid",
        &[("fa", "پرداخت شد"), ("ar", "مدفوع"), ("en", "Paid")],
    ),
    (
        "shop.order.pay.refunded",
        &[
            ("fa", "بازپرداخت شد"),
            ("ar", "أُعيد المبلغ"),
            ("en", "Refunded"),
        ],
    ),
    (
        "shop.order.to",
        &[
            ("fa", "موبایل گیرنده"),
            ("ar", "جوال المستلم"),
            ("en", "Recipient's mobile"),
        ],
    ),
    (
        "shop.pay.how",
        &[
            ("fa", "پرداخت کارت به کارت"),
            ("ar", "الدفع بالتحويل"),
            ("en", "Paying by transfer"),
        ],
    ),
    (
        "shop.pay.send",
        &[
            ("fa", "این مبلغ را به این کارت بریزید:"),
            ("ar", "حوّل هذا المبلغ إلى هذه البطاقة:"),
            ("en", "Transfer this amount to this card:"),
        ],
    ),
    (
        "shop.pay.holder",
        &[("fa", "به نام"), ("ar", "باسم"), ("en", "In the name of")],
    ),
    (
        "shop.pay.digits",
        &[
            ("fa", "چهار رقم آخر کارت شما یا شمارهٔ پیگیری"),
            ("ar", "آخر أربعة أرقام من بطاقتك أو رقم المتابعة"),
            ("en", "Your card's last four digits or the tracking number"),
        ],
    ),
    (
        "shop.pay.said",
        &[
            ("fa", "پرداخت کردم"),
            ("ar", "لقد دفعت"),
            ("en", "I have paid"),
        ],
    ),
    (
        "shop.pay.thanks",
        &[
            (
                "fa",
                "اعلام پرداخت رسید؛ پس از بررسی، وضعیت همین‌جا تغییر می‌کند.",
            ),
            ("ar", "وصلنا إشعار الدفع، وستتغير الحالة هنا بعد التحقق."),
            (
                "en",
                "We have your note; the status changes here once it is checked.",
            ),
        ],
    ),
    (
        "shop.pay.bad",
        &[
            (
                "fa",
                "فقط چهار رقم آخر کارت خودتان یا شمارهٔ پیگیری (حداکثر ۱۲ رقم) را بنویسید، نه کل شمارهٔ کارت.",
            ),
            (
                "ar",
                "اكتب آخر أربعة أرقام من بطاقتك فقط أو رقم المتابعة (١٢ رقماً على الأكثر)، لا رقم البطاقة كاملاً.",
            ),
            (
                "en",
                "Write only the last four digits of your card, or the tracking number (at most 12 digits), not the whole card number.",
            ),
        ],
    ),
];

/// What the buyer's tick agreed to, in the page's language; stored on the
/// order.
pub(crate) fn consent_text(lang: Option<Lang>) -> &'static str {
    let texts = WORDING
        .iter()
        .find(|(key, _)| *key == "shop.order.agree")
        .map(|(_, texts)| texts);
    let code = match lang.unwrap_or_default() {
        Lang::Fa => "fa",
        Lang::Ar => "ar",
        _ => "en",
    };
    texts
        .and_then(|t| t.iter().find(|(c, _)| *c == code))
        .map_or("", |(_, text)| text)
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.wording(WORDING);
    m.public_page(PublicPage {
        path: "/cart",
        load: cart_page,
        template: "shop/cart.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/checkout",
        load: checkout_page,
        template: "shop/checkout.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/checkout/{key}/{items}",
        load: checkout_form_page,
        template: "shop/checkout.html",
        intake: Some("shop_order"),
    });
    m.public_page(PublicPage {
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
    let rule = address::of(country_in(read.conn()).await.map_err(failed)?);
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

fn checkout_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let key: String = sqlx::query_scalar("SELECT lower(hex(randomblob(?)))")
            .bind(TOKEN_BYTES as i64)
            .fetch_one(read.conn())
            .await
            .map_err(|e| failed(e.into()))?;
        let items = input.query.get("items").map_or("", String::as_str);
        let delivery = input.query.get("delivery").map(String::as_str);
        let wanted = cart::read_items(items);
        if wanted.is_empty() || !cart::ordering(read.conn()).await.map_err(failed)? {
            return form(read, key, items, delivery).await;
        }
        // The form lives at an address that holds its key, so Back returns to
        // the same key and a second send is recognised.
        let chosen = delivery
            .filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
            .map_or_else(String::new, |id| format!("?delivery={id}"));
        Ok(json!({"see_other": format!("/checkout/{key}/{}{chosen}", items_in_path(&wanted))}))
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
        // Read from the record itself: empty when the order carries none.
        let tracking_code: String = sqlx::query_scalar(
            "SELECT COALESCE(json_extract(data, '$.tracking_code'), '') FROM shop_shop_order
             WHERE json_extract(data, '$.token_hash') = ?",
        )
        .bind(hash(&token))
        .fetch_one(read.conn())
        .await
        .map_err(|e| failed(e.into()))?;
        Ok(json!({
            "tracking_code": tracking_code,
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
