//! What is asked about the piece library over HTTP (UI primitives stage 5c-2,
//! ADR 0039): the pieces the program ships, and where a piece is used. Both
//! only read. Adopting another version proposes a change set and is still the
//! server's.

use crate::library;
use karb_core::sdk::{
    Address, Answer, CommandError, ModuleBuilder, Refuse, Request, Who, async_trait, json,
};
use karb_core::site::composition;

pub(super) fn register(m: &mut ModuleBuilder) {
    m.address(Shipped);
    m.address(Uses);
}

const READS_PAGES: Who = Who::Person(&["page:read"]);

/// `GET /v1/compositions/shipped`, `[{type, version, label, variants}]`: the
/// latest version of each piece whose type has a template block, the base
/// catalogue's twins (stage 5d), for the editor's picker and its convert.
struct Shipped;

#[async_trait]
impl Address for Shipped {
    fn path(&self) -> &'static str {
        "/v1/compositions/shipped"
    }

    fn who(&self) -> Who {
        READS_PAGES
    }

    async fn answer(&self, _req: Request) -> Result<Answer, Refuse> {
        let twins = composition::latest_each().into_iter();
        let twins = twins.filter(|p| composition::has_template(&p.type_));
        let body = twins
            .map(|p| {
                let variants: Vec<&str> = p.variants.iter().map(|v| v.id.as_str()).collect();
                json!({"type": p.type_, "version": p.version, "label": p.label, "variants": variants})
            })
            .collect::<Vec<_>>();
        let body = json!(body);
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/compositions/{type}/uses`,
/// `{items: [{page_id, slug, title, instance, version}]}`: every linked use.
struct Uses;

#[async_trait]
impl Address for Uses {
    fn path(&self) -> &'static str {
        "/v1/compositions/{type}/uses"
    }

    fn who(&self) -> Who {
        READS_PAGES
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let type_ = req.params.get("type").map_or("", String::as_str);
        let mut read = req.read().await?;
        let items = library::uses(read.conn(), type_)
            .await
            .map_err(CommandError::from)?;
        let body = json!({ "items": items });
        Ok(Answer::Data { status: 200, body })
    }
}
