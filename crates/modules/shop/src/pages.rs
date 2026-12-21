//! The store on the public site (ADR 0026): `/products` (the catalogue,
//! `?category=<slug>&after=<slug>`), `/products/{slug}` (one product with a
//! "request to buy" form that creates a `shop_request`) and their sitemap
//! entries. The loaders are [`load_catalogue`] and [`load_product`], the
//! same reads the `shop.catalogue` and `shop.product` commands wrap, on a
//! read-only snapshot: a page view writes nothing.

use crate::catalogue::{CatalogueInput, load_catalogue, load_product};
use karb_core::sdk::{
    ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read, SitemapEntry, SitemapFuture,
    Value, json, sqlx,
};

/// The shop pages' fixed wording, `[fa, ar, en]` (ADR 0028, slice 4).
const WORDING: &[(&str, [&str; 3])] = &[
    ("shop.products", ["محصولات", "المنتجات", "Products"]),
    ("shop.path", ["مسیر", "المسار", "Breadcrumb"]),
    ("shop.categories", ["دسته‌ها", "الفئات", "Categories"]),
    ("shop.all", ["همه", "الكل", "All"]),
    (
        "shop.none",
        [
            "هنوز کالایی اینجا نیست.",
            "لا توجد منتجات هنا بعد.",
            "No products here yet.",
        ],
    ),
    ("shop.call", ["تماس بگیرید", "اتصل بنا", "Contact us"]),
    ("shop.out", ["ناموجود", "غير متوفر", "Out of stock"]),
    (
        "shop.more",
        ["کالاهای بیشتر", "المزيد من المنتجات", "More products"],
    ),
    ("shop.code", ["کد کالا", "رمز المنتج", "Product code"]),
    ("shop.has", ["دارد", "نعم", "Yes"]),
    ("shop.hasnt", ["ندارد", "لا", "No"]),
    (
        "shop.request",
        ["درخواست خرید", "طلب شراء", "Request to buy"],
    ),
    (
        "shop.thanks",
        [
            "درخواست شما رسید؛ به‌زودی تماس می‌گیریم.",
            "وصلنا طلبك، وسنتواصل معك قريبًا.",
            "Thank you, we received your request and will be in touch soon.",
        ],
    ),
    ("shop.name", ["نام", "الاسم", "Name"]),
    ("shop.phone", ["تلفن", "الهاتف", "Phone"]),
    ("shop.message", ["پیام", "الرسالة", "Message"]),
    (
        "shop.send",
        ["فرستادن درخواست", "إرسال الطلب", "Send request"],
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

/// [`load_catalogue`] plus `current`, the chosen category (`{slug, name}`).
pub fn catalogue_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let wanted = CatalogueInput {
            category: query(&input, "category"),
            limit: None,
            after: query(&input, "after"),
        };
        let mut data = load_catalogue(read.conn(), &wanted).await?;
        let current = data["categories"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| wanted.category.as_deref() == c["slug"].as_str())
            .cloned();
        data["current"] = current.unwrap_or(Value::Null);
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
        data["ld"] = json_ld(&data);
        Ok(data)
    })
}

/// schema.org `Product`: price in whole rials (IRR); a price of 0 means
/// "call us", so the offer then carries no price.
fn json_ld(p: &Value) -> Value {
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
        "priceCurrency": "IRR",
        "availability": format!("https://schema.org/{stock}"),
    });
    if p["price_rial"].as_i64().is_some_and(|r| r > 0) {
        offer["price"] = p["price_rial"].clone();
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
             JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
             WHERE json_extract(p.data, '$.published') = 1
               AND json_extract(c.data, '$.published') = 1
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
