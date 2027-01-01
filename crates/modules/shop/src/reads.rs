//! What others may read of the catalogue, by name: which product addresses
//! the site shows. No word of a product, and no price.

use karb_core::sdk::{CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("shop.unpublished")
            .rows("products")
            .gives(&["slug", "unpublished"])
            .load(|read, _| Box::pin(unpublished(read))),
    );
}

/// Every product with an address. The site shows one when it is published and
/// its category, when it has one, is too.
async fn unpublished(read: &mut Read) -> Result<Value, CommandError> {
    let hidden = Find::all().eq("published", false);
    let hidden = read.records().find("shop_category", &hidden).await?;
    let mut products = Vec::new();
    for row in read.records().find("shop_product", &Find::all()).await? {
        let data = &row["data"];
        if data.is_null() {
            return Err(anyhow::anyhow!("product {}: its data is not JSON", row["id"]).into());
        }
        let Some(slug) = data["slug"].as_str() else {
            continue;
        };
        let away = hidden.iter().any(|c| c["id"] == data["category"]);
        let shown = data["published"] == true && !away;
        products.push(json!({"slug": slug, "unpublished": !shown}));
    }
    Ok(json!({ "products": products }))
}
