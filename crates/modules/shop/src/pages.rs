//! The store on the public site (ADR 0026): `/products` (the catalogue),
//! `/products/{slug}` (one product with a "request to buy" form that
//! creates a `shop_request`) and their sitemap entries. The loaders are
//! [`load_catalogue`] and [`load_product`], the same reads the
//! `shop.catalogue` and `shop.product` commands wrap, on a read-only
//! snapshot: a page view writes nothing.
//!
//! **Finding.** Everything is in the address of `/products`, so a filtered
//! list can be shared, and the form is a plain GET form (no script):
//!
//! - `category=<slug>`: one published category;
//! - `q=<words>`: every word in the product's name or code;
//! - `sort=newest|cheapest|dearest`;
//! - `min=<toman>`, `max=<toman>`: the price range, in toman as the page
//!   shows prices (Persian or Latin digits, thousands separators allowed);
//! - `stock=1`: only what is in stock;
//! - `after=<slug>`: the page after that product, in the chosen order.
//!
//! **A value the page cannot read is ignored**, as if it were not there: an
//! unknown sort name, a price that is not a whole number, a `stock` other
//! than `1`. The list is then simply wider, never an error, so an old or
//! mistyped link still opens the store. Two things stay not-found, as
//! before: a category and a cursor that name nothing.

use crate::attributes::fold;
use crate::catalogue::{CatalogueInput, MAX_QUERY_CHARS, Sort, load_catalogue, load_product};
use karb_core::sdk::{
    Currency, ModuleBuilder, Money, PageError, PageFuture, PageInput, PublicPage, Read,
    SitemapEntry, SitemapFuture, SqliteConnection, Value, anyhow, currency_in, json, parse_major,
    sqlx,
};

/// The shop pages' fixed wording, by language code (ADR 0028, slice 4).
const WORDING: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[
            ("shop.products", "محصولات"),
            ("shop.path", "مسیر"),
            ("shop.categories", "دسته‌ها"),
            ("shop.all", "همه"),
            ("shop.none", "هنوز کالایی اینجا نیست."),
            (
                "shop.none_preview",
                "هنوز محصولی منتشر نشده است؛ بازدیدکننده این بخش را نمی‌بیند.",
            ),
            (
                "shop.none_in_category",
                "در این دسته هنوز محصولی منتشر نشده است؛ بازدیدکننده این بخش را نمی‌بیند.",
            ),
            ("shop.empty", "فهرست ما هنوز اینجا قرار نگرفته است."),
            ("shop.call", "تماس بگیرید"),
            ("shop.in", "موجود"),
            ("shop.no_photo", "بدون عکس"),
            ("shop.call_title", "قیمت با تماس"),
            (
                "shop.call_note",
                "خدمات و کالاهایی که قیمتشان را با یک تماس می‌گوییم.",
            ),
            ("shop.find", "یافتن کالا"),
            ("shop.search", "جست‌وجو"),
            ("shop.search_hint", "نام یا کد کالا"),
            ("shop.sort", "ترتیب"),
            ("shop.sort.newest", "تازه‌ترین"),
            ("shop.sort.cheapest", "ارزان‌ترین"),
            ("shop.sort.dearest", "گران‌ترین"),
            ("shop.min", "از قیمت (تومان)"),
            ("shop.max", "تا قیمت (تومان)"),
            ("shop.only_in", "فقط کالاهای موجود"),
            ("shop.filters", "قیمت و موجودی"),
            ("shop.apply", "نمایش"),
            ("shop.clear", "پاک کردن فیلترها"),
            ("shop.count", "کالا"),
            ("shop.no_match", "کالایی با این مشخصات پیدا نشد."),
            ("shop.photos", "عکس‌های کالا"),
            ("shop.photo", "عکس"),
            ("shop.specs", "مشخصات"),
            ("shop.about", "توضیحات"),
            ("shop.related", "کالاهای مرتبط"),
            ("shop.out", "ناموجود"),
            ("shop.more", "کالاهای بیشتر"),
            ("shop.code", "کد کالا"),
            ("shop.has", "دارد"),
            ("shop.hasnt", "ندارد"),
            ("shop.request", "درخواست خرید"),
            ("shop.thanks", "درخواست شما رسید؛ به‌زودی تماس می‌گیریم."),
            ("shop.name", "نام"),
            ("shop.phone", "تلفن"),
            ("shop.message", "پیام"),
            ("shop.send", "فرستادن درخواست"),
        ],
    ),
    (
        "ar",
        &[
            ("shop.products", "المنتجات"),
            ("shop.path", "المسار"),
            ("shop.categories", "الفئات"),
            ("shop.all", "الكل"),
            ("shop.none", "لا توجد منتجات هنا بعد."),
            (
                "shop.none_preview",
                "لم يُنشر أي منتج بعد؛ لا يرى الزائر هذا القسم.",
            ),
            (
                "shop.none_in_category",
                "لم يُنشر أي منتج في هذه الفئة بعد؛ لا يرى الزائر هذا القسم.",
            ),
            ("shop.empty", "قائمتنا ليست هنا بعد."),
            ("shop.call", "اتصل بنا"),
            ("shop.in", "متوفر"),
            ("shop.no_photo", "بدون صورة"),
            ("shop.call_title", "السعر عند الاتصال"),
            ("shop.call_note", "خدمات ومنتجات نخبرك بسعرها عند الاتصال."),
            ("shop.find", "البحث عن منتج"),
            ("shop.search", "بحث"),
            ("shop.search_hint", "اسم المنتج أو رمزه"),
            ("shop.sort", "الترتيب"),
            ("shop.sort.newest", "الأحدث"),
            ("shop.sort.cheapest", "الأرخص"),
            ("shop.sort.dearest", "الأغلى"),
            ("shop.min", "السعر من (تومان)"),
            ("shop.max", "السعر إلى (تومان)"),
            ("shop.only_in", "المتوفر فقط"),
            ("shop.filters", "السعر والتوفر"),
            ("shop.apply", "عرض"),
            ("shop.clear", "مسح الفلاتر"),
            ("shop.count", "منتج"),
            ("shop.no_match", "لم نجد منتجًا بهذه المواصفات."),
            ("shop.photos", "صور المنتج"),
            ("shop.photo", "صورة"),
            ("shop.specs", "المواصفات"),
            ("shop.about", "الوصف"),
            ("shop.related", "منتجات ذات صلة"),
            ("shop.out", "غير متوفر"),
            ("shop.more", "المزيد من المنتجات"),
            ("shop.code", "رمز المنتج"),
            ("shop.has", "نعم"),
            ("shop.hasnt", "لا"),
            ("shop.request", "طلب شراء"),
            ("shop.thanks", "وصلنا طلبك، وسنتواصل معك قريبًا."),
            ("shop.name", "الاسم"),
            ("shop.phone", "الهاتف"),
            ("shop.message", "الرسالة"),
            ("shop.send", "إرسال الطلب"),
        ],
    ),
    (
        "en",
        &[
            ("shop.products", "Products"),
            ("shop.path", "Breadcrumb"),
            ("shop.categories", "Categories"),
            ("shop.all", "All"),
            ("shop.none", "No products here yet."),
            (
                "shop.none_preview",
                "Nothing is published yet, so visitors do not see this section.",
            ),
            (
                "shop.none_in_category",
                "Nothing in this category is published yet, so visitors do not see this section.",
            ),
            ("shop.empty", "Our list is not here yet."),
            ("shop.call", "Contact us"),
            ("shop.in", "In stock"),
            ("shop.no_photo", "No photo"),
            ("shop.call_title", "Price on request"),
            (
                "shop.call_note",
                "Services and products we quote when you contact us.",
            ),
            ("shop.find", "Find a product"),
            ("shop.search", "Search"),
            ("shop.search_hint", "Product name or code"),
            ("shop.sort", "Sort by"),
            ("shop.sort.newest", "Newest"),
            ("shop.sort.cheapest", "Cheapest"),
            ("shop.sort.dearest", "Most expensive"),
            ("shop.min", "Price from (toman)"),
            ("shop.max", "Price to (toman)"),
            ("shop.only_in", "In stock only"),
            ("shop.filters", "Price and stock"),
            ("shop.apply", "Show"),
            ("shop.clear", "Clear filters"),
            ("shop.count", "products"),
            ("shop.no_match", "No product matches these filters."),
            ("shop.photos", "Product photos"),
            ("shop.photo", "Photo"),
            ("shop.specs", "Specifications"),
            ("shop.about", "Description"),
            ("shop.related", "Related products"),
            ("shop.out", "Out of stock"),
            ("shop.more", "More products"),
            ("shop.code", "Product code"),
            ("shop.has", "Yes"),
            ("shop.hasnt", "No"),
            ("shop.request", "Request to buy"),
            (
                "shop.thanks",
                "Thank you, we received your request and will be in touch soon.",
            ),
            ("shop.name", "Name"),
            ("shop.phone", "Phone"),
            ("shop.message", "Message"),
            ("shop.send", "Send request"),
        ],
    ),
];

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.wording(WORDING);
    m.public_page(PublicPage {
        path: "/products",
        load: catalogue_page,
        template: "shop/catalogue.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/products/{slug}",
        load: product_page,
        template: "shop/product.html",
        intake: Some("shop_request"),
    });
    m.templates(&[
        (
            "shop/catalogue.html",
            include_str!("../templates/catalogue.html"),
        ),
        (
            "shop/product.html",
            include_str!("../templates/product.html"),
        ),
        (
            "shop/products_block.html",
            include_str!("../templates/products_block.html"),
        ),
        ("shop/card.html", include_str!("../templates/card.html")),
        ("shop/style.html", include_str!("../templates/style.html")),
        (
            "shop/page_style.html",
            include_str!("../templates/page_style.html"),
        ),
    ]);
    m.sitemap(addresses);
    m.source(crate::block::products_source());
    m.block(crate::block::products_section());
}

fn failed(e: sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

/// A query value, or `None` when absent or blank (an empty form field).
fn query(input: &PageInput, key: &str) -> Option<String> {
    input
        .query
        .get(key)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

/// A price a visitor typed, in toman, as whole rials: digits in Persian,
/// Arabic or Latin, with `,`, `٬` or spaces between them. `None` for
/// anything else (the filter is then ignored) and for a number too long to
/// be a price.
fn toman_to_rial(text: &str) -> Option<i64> {
    let digits: String = fold(text)
        .chars()
        .filter(|c| !matches!(c, ',' | '\u{066C}' | ' '))
        .collect();
    if digits.is_empty() || digits.len() > 15 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok()?.checked_mul(10)
}

/// `key=value` pairs as a query string, percent-encoded.
fn query_string(pairs: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (key, value) in pairs {
        if !out.is_empty() {
            out.push('&');
        }
        out.push_str(key);
        out.push('=');
        for b in value.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(b as char);
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
    }
    out
}

/// Whether any product is on sale: published, in no hidden category.
pub async fn on_sale(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM shop_shop_product p
         LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
         WHERE json_extract(p.data, '$.published') = 1
           AND COALESCE(json_extract(c.data, '$.published'), 1) = 1)",
    )
    .fetch_one(conn)
    .await?)
}

/// [`load_catalogue`] for the address's filters (see the module text), plus
/// what the page draws around the list: `current`, the chosen category
/// (`{slug, name}`); `filter`, what was asked as the form shows it again
/// (`q`, `sort`, `min` and `max` in toman, `stock`); `filtered`, whether
/// anything but the category narrows the list; `sorts`, the sort names;
/// and `more`, the query string of the next page (null on the last one).
pub fn catalogue_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let q = query(&input, "q").map(|q| q.chars().take(MAX_QUERY_CHARS).collect::<String>());
        let sort = query(&input, "sort").and_then(|name| Sort::parse(&name));
        // A visitor types toman on a rial site and major units (euros) on any
        // other; the catalogue compares the stored minor units.
        let currency = currency_in(read.conn()).await.map_err(PageError::Failed)?;
        let typed = |v: String| match currency {
            Currency::IRR => toman_to_rial(&v),
            other => parse_major(&v, other),
        };
        let min = query(&input, "min").and_then(typed);
        let max = query(&input, "max").and_then(typed);
        let stock = query(&input, "stock").is_some_and(|v| v == "1");
        let wanted = CatalogueInput {
            category: query(&input, "category"),
            limit: None,
            after: query(&input, "after"),
            q: q.clone(),
            sort,
            min_price: min,
            max_price: max,
            in_stock: stock.then_some(true),
        };
        let mut data = load_catalogue(read.conn(), &wanted).await?;
        let current = data["categories"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| wanted.category.as_deref() == c["slug"].as_str())
            .cloned();
        data["current"] = current.unwrap_or(Value::Null);
        // Whether a visitor could see anything at all, whatever was asked.
        let any = on_sale(read.conn()).await.map_err(PageError::Failed)?;
        data["any"] = json!(any);

        // What was asked, as the next page's address carries it on.
        let mut pairs: Vec<(&str, String)> = vec![];
        if let Some(category) = &wanted.category {
            pairs.push(("category", category.clone()));
        }
        if let Some(q) = &q {
            pairs.push(("q", q.clone()));
        }
        if let Some(sort) = sort.filter(|s| *s != Sort::default()) {
            pairs.push(("sort", sort.as_str().to_owned()));
        }
        if let Some(min) = min {
            pairs.push(("min", (min / 10).to_string()));
        }
        if let Some(max) = max {
            pairs.push(("max", (max / 10).to_string()));
        }
        if stock {
            pairs.push(("stock", "1".to_owned()));
        }
        data["filtered"] = json!(pairs.iter().any(|(key, _)| *key != "category"));
        data["filter"] = json!({
            "q": q.unwrap_or_default(),
            "sort": sort.unwrap_or_default().as_str(),
            "min": min.map(|n| shown(n, currency)),
            "max": max.map(|n| shown(n, currency)),
            "stock": stock,
        });
        data["sorts"] = json!(Sort::ALL.map(Sort::as_str));
        data["ordering"] = json!(
            crate::cart::ordering(read.conn())
                .await
                .map_err(PageError::Failed)?
        );
        data["more"] = match data["next"].as_str() {
            Some(next) => {
                pairs.push(("after", next.to_owned()));
                json!(query_string(&pairs))
            }
            None => Value::Null,
        };
        Ok(data)
    })
}

/// [`load_product`] plus the product's `id` (the request form's hidden
/// field) and `ld`, its schema.org `Product` for price-comparison crawlers.
pub fn product_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let slug = input.params.get("slug").cloned().unwrap_or_default();
        let mut data = load_product(read.conn(), &slug).await?;
        let id: String = sqlx::query_scalar(
            "SELECT id FROM shop_shop_product WHERE json_extract(data, '$.slug') = ?",
        )
        .bind(&slug)
        .fetch_one(read.conn())
        .await
        .map_err(failed)?;
        data["id"] = json!(id);
        data["ordering"] = json!(
            crate::cart::ordering(read.conn())
                .await
                .map_err(PageError::Failed)?
        );
        let currency = currency_in(read.conn()).await.map_err(PageError::Failed)?;
        data["ld"] = json_ld(&data, currency);
        Ok(data)
    })
}

/// What a filter field shows again: toman on a rial site, major units elsewhere.
fn shown(minor: i64, currency: Currency) -> Value {
    match currency {
        Currency::IRR => json!(minor / 10),
        other => json!(Money::new(minor, other).major_decimal()),
    }
}

/// schema.org `Product`: on a rial site the price in whole rials (IRR); on any
/// other the site's currency code and the price in major units as text
/// (`"19.99"`, never cents). A price of 0 means "call us", so the offer then
/// carries no price.
fn json_ld(p: &Value, currency: Currency) -> Value {
    let photos = p["photos"].as_array().into_iter().flatten();
    let images: Vec<String> = photos
        .filter_map(|ph| ph["image"].as_str())
        .map(|id| format!("/media/{id}?w=640"))
        .collect();
    let stock = if p["in_stock"] == true {
        "InStock"
    } else {
        "OutOfStock"
    };
    let mut offer = json!({
        "@type": "Offer",
        "priceCurrency": currency.code(),
        "availability": format!("https://schema.org/{stock}"),
    });
    if let Some(minor) = p["price_rial"].as_i64().filter(|r| *r > 0) {
        offer["price"] = match currency {
            Currency::IRR => p["price_rial"].clone(),
            other => json!(Money::new(minor, other).major_decimal()),
        };
    }
    json!({
        "@context": "https://schema.org",
        "@type": "Product",
        "name": p["name"],
        "sku": p["code"],
        "description": p["description"],
        "image": images,
        "category": p["category"]["name"],
        "offers": offer,
    })
}

/// `/products` (dated by its newest product) and every published product in
/// a published category, with its `updated_at`. Nothing while the store has
/// no published product.
pub fn addresses(read: &mut Read) -> SitemapFuture<'_> {
    Box::pin(async move {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT json_extract(p.data, '$.slug'), p.updated_at FROM shop_shop_product p
             LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
             WHERE json_extract(p.data, '$.published') = 1
               AND COALESCE(json_extract(c.data, '$.published'), 1) = 1
             ORDER BY p.updated_at DESC, json_extract(p.data, '$.slug')",
        )
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let index = rows.first().map(|(_, newest)| SitemapEntry {
            path: "/products".to_owned(),
            lastmod: newest.clone(),
        });
        let products = rows.into_iter().map(|(slug, lastmod)| SitemapEntry {
            path: format!("/products/{slug}"),
            lastmod,
        });
        Ok(index.into_iter().chain(products).collect())
    })
}

#[cfg(test)]
mod tests {
    use super::WORDING;

    /// Shop step 1 has no cart, checkout, payment or order: the way to buy
    /// is «درخواست خرید». A Persian or Arabic stem is refused anywhere in a
    /// word («سفارشی» too); an English word as a whole word («border» is
    /// not «order»).
    const STEMS: [&str; 8] = [
        "سبد",
        "پرداخت",
        "سفارش",
        "تسویه",
        "سلة",
        "الدفع",
        "طلبية",
        "تسوية",
    ];
    const WORDS: [&str; 10] = [
        "cart", "carts", "basket", "baskets", "checkout", "payment", "payments", "pay", "order",
        "orders",
    ];

    fn buying_words(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| {
                STEMS.iter().any(|s| w.contains(s)) || WORDS.contains(&w.to_lowercase().as_str())
            })
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_check_itself_finds_the_words() {
        assert_eq!(
            buying_words("سبد خرید، سفارشی؛ Add to Cart, order-now; border"),
            ["سبد", "سفارشی", "Cart", "order"]
        );
    }

    /// The wording of step 1 (the catalogue and the request form). The cart
    /// and order have their own table (`order_pages`).
    #[test]
    fn the_wording_says_request_never_cart_or_order() {
        for (key, texts) in WORDING {
            for (_, text) in *texts {
                assert_eq!(buying_words(text), [""; 0], "{key}: {text}");
            }
        }
        let fa = |key: &str| {
            let (_, texts) = WORDING.iter().find(|(code, _)| *code == "fa").unwrap();
            texts.iter().find(|(k, _)| *k == key).unwrap().1
        };
        assert_eq!(fa("shop.request"), "درخواست خرید");
    }

    /// The cards and the section an owner puts on a page still speak of no
    /// buying. The catalogue and product pages left this list with step 2:
    /// where a store takes orders they offer the cart (`order_pages`).
    #[test]
    fn the_templates_say_neither() {
        for (name, source) in [
            (
                "products_block",
                include_str!("../templates/products_block.html"),
            ),
            ("card", include_str!("../templates/card.html")),
            ("style", include_str!("../templates/style.html")),
            ("page_style", include_str!("../templates/page_style.html")),
        ] {
            assert_eq!(buying_words(source), [""; 0], "{name}.html");
        }
    }
}
