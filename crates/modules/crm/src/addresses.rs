//! The addresses of offers and demo links: a draft offer's preview for the
//! person about to make it ready, and the public demo tracking link.

use karb_core::sdk::{
    Address, Answer, CommandError, Refuse, Request, Who, async_trait, link_preview,
};
use serde_json::json;

/// `GET /v1/offers/{id}/preview`: the page's data comes from
/// `crm.offer.preview` and is drawn with the public page's own template; the
/// button does nothing.
pub(crate) struct OfferPreview;

#[async_trait]
impl Address for OfferPreview {
    const PATH: &'static str = "/v1/offers/{id}/preview";
    const WHO: Who = Who::Person(&["crm_opportunity:read"]);
    const PRIVATE: bool = true;

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let id: i64 = req.param("id").parse().map_err(|_| Refuse::NotFound)?;
        let mut data = req.run("crm.offer.preview", json!({ "id": id })).await?;
        data["preview"] = json!(true);
        // The button is shown and does nothing: it has no address yet.
        data["path"] = json!("");
        Ok(Answer::Page {
            template: "crm/offer.html",
            data,
            path: "/proposal",
        })
    }
}

/// `GET /d/{tag}`: the tag's shape is checked first, so a junk tag never
/// reaches the write lock; the target is exactly the `demo_url` the command
/// returned, so nothing from the request can change it. A HEAD or a
/// link-preview agent is redirected but not recorded.
pub(crate) struct DemoOpen;

fn tag_shape_ok(tag: &str) -> bool {
    tag.len() == 12 && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[async_trait]
impl Address for DemoOpen {
    const PATH: &'static str = "/d/{tag}";
    const WHO: Who = Who::Visitor("crm:demo_open");
    const PRIVATE: bool = true;
    const WRITES_ON_GET: &'static [&'static str] = &["crm.demo_link.open"];
    const LEAVES_SITE: bool = true;

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let tag = req.param("tag");
        if !tag_shape_ok(tag) {
            return Err(Refuse::NotFound);
        }
        // A public sample notes nothing about a visitor.
        let record = !req.head && !link_preview(&req.user_agent) && !req.forms_closed;
        let input = json!({ "tag": tag, "record": record });
        match req.run("crm.demo_link.open", input).await {
            Ok(v) => match v["demo_url"].as_str() {
                Some(url) => Ok(Answer::Leave(url.to_owned())),
                None => Err(Refuse::Failed("no demo_url".to_owned())),
            },
            // Whatever is not there answers alike.
            Err(
                CommandError::EntityNotFound
                | CommandError::NotFound(_)
                | CommandError::Forbidden { .. }
                | CommandError::ModuleDisabled
                | CommandError::ModuleUnknown,
            ) => Err(Refuse::NotFound),
            Err(e) => Err(Refuse::Failed(format!("{e:?}"))),
        }
    }
}
