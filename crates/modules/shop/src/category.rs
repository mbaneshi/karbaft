//! Categories and their attribute sets: what a product of the category is
//! described by (a phone has a brand and a storage size, a shirt a size).
//! The set is data, so a new kind of store needs no code (spec §5.6).

use karb_core::sdk::{Entity, PublicRule, Value};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What kind of value an attribute holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["متن", "عدد", "انتخاب از فهرست", "بله یا خیر"]))]
pub enum AttrKind {
    Text,
    Number,
    Choice,
    Boolean,
}

/// One value of a choice attribute. An object, not a bare string, and
/// inline in the schema: the dashboard's generated form edits lists of
/// objects and follows no `$ref` inside a nested form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(inline)]
pub struct Choice {
    #[schemars(length(min = 1, max = 60), extend("x-label" = "گزینه", "x-widget" = "text"))]
    pub value: String,
}

/// One attribute of a category's set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = [
    "key", "label", "kind", "unit", "choices", "required", "on_site", "varies"
]))]
pub struct AttributeDef {
    /// The name products store the value under.
    #[schemars(
        regex(pattern = "^[a-z][a-z0-9_]{0,30}$"),
        extend(
            "x-label" = "شناسه",
            "x-widget" = "text",
            "x-hint" = "حروف کوچک انگلیسی، رقم و زیرخط؛ مثلاً storage"
        )
    )]
    pub key: String,
    #[schemars(length(min = 1, max = 60), extend("x-label" = "نام ویژگی", "x-widget" = "text"))]
    pub label: String,
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: AttrKind,
    #[schemars(
        length(max = 20),
        extend("x-label" = "واحد", "x-widget" = "text", "x-hint" = "مثلاً گیگابایت یا ماه")
    )]
    pub unit: Option<String>,
    /// The values to pick from; only for [`AttrKind::Choice`].
    #[schemars(length(max = 50), extend("x-label" = "گزینه‌ها"))]
    pub choices: Vec<Choice>,
    #[schemars(extend("x-label" = "پر کردنش لازم است"))]
    pub required: bool,
    /// Shown on the public product page.
    #[schemars(extend("x-label" = "در سایت نشان داده شود"))]
    pub on_site: bool,
    /// Reserved for variants (colour and storage as separate sellable
    /// units): stored now so no data changes later, not used yet.
    #[schemars(extend(
        "x-label" = "در گونه‌های یک کالا فرق می‌کند",
        "x-hint" = "مثل رنگ یا حافظه."
    ))]
    pub varies: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "slug", "attributes", "published"],
    "x-icon" = "folder",
    "x-description" = "دسته‌های کالا و ویژگی‌هایی که کالاهای هر دسته با آن‌ها توصیف می‌شوند."
))]
#[schemars(extend("x-sample-text" = true))]
pub struct Category {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام دسته", "x-widget" = "text"))]
    pub name: String,
    #[schemars(
        regex(pattern = "^[a-z0-9-]{1,60}$"),
        extend(
            "x-label" = "نشانی",
            "x-widget" = "text",
            "x-hint" = "حروف کوچک انگلیسی، رقم و خط تیره؛ مثلاً phones"
        )
    )]
    pub slug: String,
    /// Kept for the list's order; not something to type by hand, so off the form.
    #[schemars(extend("x-label" = "ترتیب", "x-hidden" = true))]
    pub position: i64,
    #[schemars(length(max = 30), extend("x-label" = "ویژگی‌ها"))]
    pub attributes: Vec<AttributeDef>,
    #[schemars(extend("x-label" = "منتشر شود", "x-labels" = ["منتشرشده", "پیش‌نویس"]))]
    pub published: bool,
}

impl Entity for Category {
    const TYPE: &'static str = "shop_category";
    const LABEL: &'static str = "دسته";
    const LABEL_PLURAL: &'static str = "دسته‌های کالا";
    const TITLE_FIELD: &'static str = "name";
    /// A published category; its products are public only inside one.
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &[],
        fields: &["name", "slug"],
    });
    /// Not personal data, so values may be logged (K6).
    const AUDIT_VALUES: &'static [&'static str] =
        &["name", "slug", "position", "attributes", "published"];

    /// A key names one attribute; a choice has something to choose from,
    /// and nothing else lists choices.
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut errors = vec![];
        let mut seen: Vec<&str> = vec![];
        let attributes = data["attributes"].as_array().into_iter().flatten();
        for (i, a) in attributes.enumerate() {
            let key = a["key"].as_str().unwrap_or("");
            if seen.contains(&key) {
                errors.push((format!("/attributes/{i}/key"), "pattern".to_owned()));
            }
            seen.push(key);
            let choices = a["choices"].as_array().map_or(0, Vec::len);
            let is_choice = a["kind"] == "choice";
            if is_choice && choices == 0 {
                errors.push((format!("/attributes/{i}/choices"), "minItems".to_owned()));
            } else if !is_choice && choices > 0 {
                errors.push((format!("/attributes/{i}/choices"), "maxItems".to_owned()));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::sdk::json;

    /// The dashboard's nested form follows no `$ref`, so a choice's schema
    /// sits inline in the list: that is what lets the generated form edit it.
    #[test]
    fn the_choice_list_holds_inline_objects_the_form_can_edit() {
        let schema = serde_json::to_value(schemars::schema_for!(Category)).unwrap();
        let items = &schema["$defs"]["AttributeDef"]["properties"]["choices"]["items"];
        assert!(items.get("$ref").is_none(), "{items}");
        assert_eq!(items["type"], "object");
        assert_eq!(items["required"], json!(["value"]));
        assert_eq!(items["properties"]["value"]["x-label"], "گزینه");
        assert_eq!(items["properties"]["value"]["maxLength"], 60);
    }
}
