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

/// The order pages' fixed wording, `[fa, ar, en]`.
const WORDING: &[(&str, [&str; 3])] = &[
    ("shop.cart", ["سبد خرید", "سلة المشتريات", "Cart"]),
    (
        "shop.cart.empty",
        ["سبد خرید خالی است.", "السلة فارغة.", "Your cart is empty."],
    ),
    (
        "shop.cart.add",
        ["افزودن به سبد", "أضف إلى السلة", "Add to cart"],
    ),
    (
        "shop.cart.added",
        [
            "به سبد افزوده شد.",
            "أضيف إلى السلة.",
            "Added to your cart.",
        ],
    ),
    ("shop.cart.qty", ["تعداد", "الكمية", "Quantity"]),
    ("shop.cart.more", ["یکی بیشتر", "واحد إضافي", "One more"]),
    ("shop.cart.less", ["یکی کمتر", "واحد أقل", "One less"]),
    ("shop.cart.remove", ["حذف", "إزالة", "Remove"]),
    ("shop.cart.unit", ["هر عدد", "للقطعة", "Each"]),
    (
        "shop.cart.gone",
        [
            "این کالا دیگر فروخته نمی‌شود و در جمع نیامده است.",
            "لم يعد هذا المنتج معروضًا ولم يُحتسب.",
            "This product is no longer sold and is not in the total.",
        ],
    ),
    (
        "shop.cart.stock",
        [
            "ناموجود است و در جمع نیامده است.",
            "غير متوفر ولم يُحتسب.",
            "Out of stock and not in the total.",
        ],
    ),
    (
        "shop.cart.price",
        [
            "قیمتش با تماس است و در جمع نیامده است. از صفحهٔ کالا درخواست بفرستید.",
            "سعره عند الاتصال ولم يُحتسب. أرسل طلبًا من صفحة المنتج.",
            "Its price is on request and is not in the total. Send a request from its page.",
        ],
    ),
    (
        "shop.cart.items",
        ["جمع کالاها", "مجموع المنتجات", "Items total"],
    ),
    ("shop.order.this", ["سفارش", "اطلب", "Order this"]),
    (
        "shop.order.go",
        ["ادامهٔ سفارش", "متابعة الطلب", "Continue to order"],
    ),
    ("shop.order.title", ["ثبت سفارش", "إتمام الطلب", "Checkout"]),
    ("shop.order.summary", ["سفارش شما", "طلبك", "Your order"]),
    (
        "shop.order.edit",
        ["تغییر سبد", "تعديل السلة", "Change the cart"],
    ),
    (
        "shop.order.changed",
        [
            "فهرست کالاها تغییر کرده است. آن را ببینید و دوباره ثبت کنید.",
            "تغيّرت قائمة المنتجات. راجعها ثم أرسل الطلب من جديد.",
            "The list has changed. Check it and place the order again.",
        ],
    ),
    (
        "shop.order.left_out",
        [
            "سفارش ثبت نشد، چون این کالا اکنون فروخته نمی‌شود:",
            "لم يُسجَّل الطلب لأن هذا المنتج غير متاح الآن:",
            "The order was not placed: this product cannot be bought now:",
        ],
    ),
    (
        "shop.order.rest",
        [
            "بقیهٔ سبد و آنچه نوشتید همین‌جاست. اگر بدون آن می‌خواهید، دوباره ثبت کنید.",
            "بقية السلة وما كتبته باقية هنا. إن أردت الطلب بدونه فأرسله من جديد.",
            "The rest of your cart and what you typed are still here. To order without it, place the order again.",
        ],
    ),
    (
        "shop.order.price_changed",
        [
            "قیمت کالا یا هزینهٔ ارسال تغییر کرده و سفارش ثبت نشد. اگر جمع تازه را می‌پذیرید، دوباره ثبت کنید. جمع تازه:",
            "تغيّر سعر منتج أو تكلفة التوصيل ولم يُسجَّل الطلب. إن قبلت الإجمالي الجديد فأرسل الطلب من جديد. الإجمالي الجديد:",
            "A price or the delivery cost has changed and the order was not placed. If you accept the new total, place the order again. New total:",
        ],
    ),
    (
        "shop.order.closed",
        [
            "این فروشگاه اکنون سفارش اینترنتی نمی‌گیرد.",
            "لا يستقبل هذا المتجر الطلبات عبر الإنترنت حاليًا.",
            "This store is not taking online orders right now.",
        ],
    ),
    (
        "shop.order.buyer",
        ["مشخصات گیرنده", "بيانات المستلم", "Who receives it"],
    ),
    (
        "shop.order.name",
        ["نام و نام خانوادگی", "الاسم الكامل", "Full name"],
    ),
    ("shop.order.mobile", ["موبایل", "الجوال", "Mobile"]),
    ("shop.order.province", ["استان", "المحافظة", "Province"]),
    ("shop.order.city", ["شهر", "المدينة", "City"]),
    ("shop.order.address", ["نشانی", "العنوان", "Address"]),
    (
        "shop.order.postal",
        [
            "کد پستی (اختیاری)",
            "الرمز البريدي (اختياري)",
            "Postal code (optional)",
        ],
    ),
    (
        "shop.order.postal_bad",
        [
            "کد پستی ده رقم است.",
            "الرمز البريدي عشرة أرقام.",
            "A postal code has ten digits.",
        ],
    ),
    (
        "shop.order.postal_bad_pt",
        [
            "کد پستی چهار رقم، خط تیره و سه رقم است: 1000-001",
            "الرمز البريدي أربعة أرقام ثم شرطة ثم ثلاثة: 1000-001",
            "A postal code looks like 1000-001.",
        ],
    ),
    (
        "shop.order.note",
        ["توضیح (اختیاری)", "ملاحظة (اختيارية)", "Note (optional)"],
    ),
    (
        "shop.order.delivery",
        ["روش ارسال", "طريقة التوصيل", "Delivery"],
    ),
    ("shop.order.free", ["رایگان", "مجانًا", "Free"]),
    (
        "shop.order.before_delivery",
        [
            "هزینهٔ ارسال در این مبلغ نیست؛ با انتخاب روش ارسال معلوم می‌شود.",
            "لا يشمل هذا المبلغ تكلفة التوصيل؛ تظهر عند اختيار طريقة التوصيل.",
            "Delivery is not in this amount; it shows once you choose a way of delivery.",
        ],
    ),
    (
        "shop.busy",
        [
            "سایت الان کمی شلوغ است. نوشته‌هایتان همین‌جا مانده؛ چند لحظهٔ دیگر دوباره بفرستید.",
            "الموقع مشغول الآن. ما كتبته باقٍ هنا؛ أرسله من جديد بعد لحظات.",
            "The site is busy right now. What you typed is still here; please send it again in a moment.",
        ],
    ),
    (
        "shop.limit",
        [
            "تلاش‌ها زیاد بود. آنچه نوشته‌اید همین‌جا مانده است؛ چند دقیقه بعد دوباره بفرستید.",
            "المحاولات كثيرة. ما كتبته باقٍ هنا؛ أرسله من جديد بعد بضع دقائق.",
            "Too many tries. What you typed is still here; send it again in a few minutes.",
        ],
    ),
    (
        "shop.order.pick_delivery",
        [
            "یک روش ارسال انتخاب کنید.",
            "اختر طريقة التوصيل.",
            "Choose a way of delivery.",
        ],
    ),
    (
        "shop.order.pick_payment",
        [
            "یک روش پرداخت انتخاب کنید.",
            "اختر طريقة الدفع.",
            "Choose a way to pay.",
        ],
    ),
    ("shop.order.total", ["مبلغ کل", "الإجمالي", "Total"]),
    (
        "shop.order.payment",
        ["روش پرداخت", "طريقة الدفع", "Payment"],
    ),
    (
        "shop.order.on_delivery",
        ["پرداخت هنگام تحویل", "الدفع عند الاستلام", "Pay on delivery"],
    ),
    (
        "shop.order.card",
        [
            "کارت به کارت",
            "تحويل من بطاقة إلى بطاقة",
            "Card-to-card transfer",
        ],
    ),
    (
        "shop.order.agree",
        [
            "می‌پذیرم که این مشخصات برای رساندن سفارش نگه داشته شود.",
            "أوافق على حفظ هذه البيانات لإيصال الطلب.",
            "I agree that these details are kept to deliver my order.",
        ],
    ),
    (
        "shop.order.privacy",
        ["حریم خصوصی", "سياسة الخصوصية", "Privacy"],
    ),
    (
        "shop.order.place",
        ["ثبت سفارش", "إرسال الطلب", "Place order"],
    ),
    (
        "shop.order.placed",
        [
            "سفارش شما ثبت شد.",
            "تم تسجيل طلبك.",
            "Your order is placed.",
        ],
    ),
    (
        "shop.order.already",
        [
            "این فرم پیش‌تر فرستاده شده است. برای سفارش تازه، دوباره از سبد شروع کنید.",
            "سبق إرسال هذا النموذج. لطلب جديد ابدأ من السلة.",
            "This form was already sent. For a new order, start again from the cart.",
        ],
    ),
    (
        "shop.order.card_later",
        [
            "همین الان پولی پرداخت نمی‌شود؛ شمارهٔ کارت را بعد از تأیید سفارش در صفحهٔ سفارش می‌بینید.",
            "لا تدفع شيئًا الآن؛ سترى رقم البطاقة في صفحة الطلب بعد تأكيده.",
            "Nothing is paid now; you see the card number on the order's page once the order is confirmed.",
        ],
    ),
    (
        "shop.order.delivery_pay",
        [
            "کالا را تحویل بگیرید و همان‌جا پرداخت کنید.",
            "استلم البضاعة وادفع حينها.",
            "Receive the goods and pay there and then.",
        ],
    ),
    (
        "shop.order.not_payment",
        [
            "ثبت سفارش، پرداخت نیست.",
            "تسجيل الطلب ليس دفعًا.",
            "Placing the order is not a payment.",
        ],
    ),
    (
        "shop.order.sum_with",
        ["مبلغ کل با", "الإجمالي مع", "Total with"],
    ),
    (
        "shop.order.optional",
        [
            "کد پستی و توضیح (اختیاری)",
            "الرمز البريدي وملاحظة (اختياريان)",
            "Postal code and note (optional)",
        ],
    ),
    (
        "shop.order.province_pick",
        ["استان را انتخاب کنید", "اختر المحافظة", "Choose a province"],
    ),
    (
        "shop.order.next_card",
        [
            "مبلغ را به کارت زیر بریزید، سپس چهار رقم آخر کارت خود را پایین همین صفحه بنویسید.",
            "حوّل المبلغ إلى البطاقة أدناه، ثم اكتب آخر أربعة أرقام من بطاقتك أسفل هذه الصفحة.",
            "Transfer the amount to the card below, then write your card's last four digits further down.",
        ],
    ),
    (
        "shop.order.next_delivery",
        [
            "اکنون کاری لازم نیست؛ فروشگاه سفارش را آماده می‌کند و پول را هنگام تحویل می‌دهید.",
            "لا يلزم شيء الآن؛ يجهّز المتجر طلبك وتدفع عند الاستلام.",
            "Nothing to do now; the store prepares your order and you pay on delivery.",
        ],
    ),
    (
        "shop.order.stock_first",
        [
            "ابتدا موجودی را تأیید می‌کنیم.",
            "نؤكّد توفر البضاعة أولًا.",
            "We confirm the goods are available first.",
        ],
    ),
    (
        "shop.order.card_wait",
        [
            "اول موجودی را تأیید می‌کنیم. تا آن وقت پولی واریز نکنید؛ شمارهٔ کارت بعد از تأیید در همین صفحه می‌آید.",
            "نؤكّد توفر البضاعة أولًا. لا تحوّل أي مبلغ قبل ذلك؛ يظهر رقم البطاقة في هذه الصفحة بعد التأكيد.",
            "We confirm the goods are available first. Do not transfer any money until then; the card number appears on this page once confirmed.",
        ],
    ),
    (
        "shop.order.money_back",
        [
            "سفارش لغو شده است؛ پول شما برگردانده می‌شود.",
            "أُلغي الطلب، وسيُعاد إليك مالك.",
            "The order is cancelled; your money will be returned.",
        ],
    ),
    (
        "shop.order.money_returned",
        [
            "پول شما برگردانده شد. تاریخ برگشت:",
            "أُعيد إليك مالك. تاريخ الإعادة:",
            "Your money was returned. Date:",
        ],
    ),
    (
        "shop.order.lost",
        [
            "اگر این نشانی گم شد، با شمارهٔ سفارش به فروشگاه زنگ بزنید.",
            "إن فقدت هذا الرابط فاتصل بالمتجر واذكر رقم الطلب.",
            "If you lose this address, call the store with the order number.",
        ],
    ),
    (
        "shop.order.here_card",
        [
            "شمارهٔ کارت و وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            "يظهر رقم البطاقة وحالة الطلب في هذا الرابط؛ احتفظ به.",
            "The card number and the state of your order appear at this address; keep it.",
        ],
    ),
    (
        "shop.order.here",
        [
            "وضعیت سفارش در همین نشانی نشان داده می‌شود؛ آن را نگه دارید.",
            "تظهر حالة الطلب في هذا الرابط؛ احتفظ به.",
            "The state of your order appears at this address; keep it.",
        ],
    ),
    (
        "shop.order.cancelled_ask",
        [
            "این سفارش لغو شده است. اگر پرسشی دارید با فروشگاه تماس بگیرید.",
            "أُلغي هذا الطلب. إن كان لديك سؤال فاتصل بالمتجر.",
            "This order was cancelled. If you have a question, contact the store.",
        ],
    ),
    (
        "shop.order.contact",
        ["تماس با فروشگاه", "التواصل مع المتجر", "Contact the store"],
    ),
    (
        "shop.order.copy",
        ["کپی نشانی", "نسخ الرابط", "Copy the address"],
    ),
    ("shop.order.copied", ["کپی شد", "تم النسخ", "Copied"]),
    (
        "shop.order.tracking",
        [
            "کد رهگیری مرسوله",
            "رقم تتبع الشحنة",
            "Parcel tracking code",
        ],
    ),
    ("shop.order.number", ["سفارش شمارهٔ", "الطلب رقم", "Order"]),
    ("shop.order.state", ["وضعیت", "الحالة", "Status"]),
    ("shop.order.state.new", ["ثبت شد", "مسجل", "Received"]),
    (
        "shop.order.state.confirmed",
        ["تأیید شد", "مؤكد", "Confirmed"],
    ),
    (
        "shop.order.state.packed",
        ["بسته‌بندی شد", "تم التغليف", "Packed"],
    ),
    ("shop.order.state.sent", ["فرستاده شد", "أُرسل", "Sent"]),
    (
        "shop.order.state.delivered",
        ["تحویل شد", "تم التسليم", "Delivered"],
    ),
    (
        "shop.order.state.cancelled",
        ["لغو شد", "أُلغي", "Cancelled"],
    ),
    ("shop.order.pay_state", ["پرداخت", "الدفع", "Payment"]),
    (
        "shop.order.pay.unpaid",
        ["پرداخت‌نشده", "غير مدفوع", "Not paid"],
    ),
    (
        "shop.order.pay.claimed",
        ["در انتظار بررسی", "قيد المراجعة", "Being checked"],
    ),
    ("shop.order.pay.paid", ["پرداخت شد", "مدفوع", "Paid"]),
    (
        "shop.order.pay.refunded",
        ["بازپرداخت شد", "أُعيد المبلغ", "Refunded"],
    ),
    (
        "shop.order.to",
        ["موبایل گیرنده", "جوال المستلم", "Recipient's mobile"],
    ),
    (
        "shop.pay.how",
        [
            "پرداخت کارت به کارت",
            "الدفع بالتحويل",
            "Paying by transfer",
        ],
    ),
    (
        "shop.pay.send",
        [
            "این مبلغ را به این کارت بریزید:",
            "حوّل هذا المبلغ إلى هذه البطاقة:",
            "Transfer this amount to this card:",
        ],
    ),
    ("shop.pay.holder", ["به نام", "باسم", "In the name of"]),
    (
        "shop.pay.digits",
        [
            "چهار رقم آخر کارت شما یا شمارهٔ پیگیری",
            "آخر أربعة أرقام من بطاقتك أو رقم المتابعة",
            "Your card's last four digits or the tracking number",
        ],
    ),
    ("shop.pay.said", ["پرداخت کردم", "لقد دفعت", "I have paid"]),
    (
        "shop.pay.thanks",
        [
            "اعلام پرداخت رسید؛ پس از بررسی، وضعیت همین‌جا تغییر می‌کند.",
            "وصلنا إشعار الدفع، وستتغير الحالة هنا بعد التحقق.",
            "We have your note; the status changes here once it is checked.",
        ],
    ),
    (
        "shop.pay.bad",
        [
            "فقط چهار رقم آخر کارت خودتان یا شمارهٔ پیگیری (حداکثر ۱۲ رقم) را بنویسید، نه کل شمارهٔ کارت.",
            "اكتب آخر أربعة أرقام من بطاقتك فقط أو رقم المتابعة (١٢ رقماً على الأكثر)، لا رقم البطاقة كاملاً.",
            "Write only the last four digits of your card, or the tracking number (at most 12 digits), not the whole card number.",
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
    let at = match lang.unwrap_or_default() {
        Lang::Fa => 0,
        Lang::Ar => 1,
        _ => 2,
    };
    texts.map_or("", |t| t[at])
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

/// A new order form's secret key: `TOKEN_BYTES` random bytes in lowercase hex.
fn form_key() -> String {
    rand::random::<[u8; TOKEN_BYTES]>()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn checkout_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let key = form_key();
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

#[cfg(test)]
mod form_key_tests {
    use super::{PageInput, Read, checkout_page, form_key, is_token};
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
}
