//! What is asked over HTTP about what a site stored, all of it reading: the
//! pieces the program ships and where a piece is used (UI primitives stage
//! 5c-2, ADR 0039), and the translator's view of a record. Adopting another
//! version of a piece proposes a change set and is still the server's.

use crate::{library, translation, translation_view};
use karb_core::command::FieldErrors;
use karb_core::sdk::{
    Address, Answer, CommandError, Lang, ModuleBuilder, Refuse, Request, Value, Who, async_trait,
    json,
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

/// `GET /v1/translations/{lang}/{type}/{id}`: the translation view for the
/// dashboard, base text beside the translation. Writing goes through the
/// `translation.set` and `translation.delete` commands.
pub(crate) struct Translations;

fn refused(pointer: &str, code: &str, message: &str) -> Refuse {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors).into()
}

#[async_trait]
impl Address for Translations {
    fn path(&self) -> &'static str {
        "/v1/translations/{lang}/{type}/{id}"
    }

    fn who(&self) -> Who {
        Who::Person(&["translation:write"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let lang = serde_json::from_value::<Lang>(Value::String(req.param("lang").to_owned()));
        let enabled = translation::languages_in(read.conn()).await?.enabled;
        let Some(lang) = lang.ok().filter(|l| enabled.contains(l)) else {
            let message = "this language is not enabled for the site";
            return Err(refused("/lang", "translation.lang_off", message));
        };
        match translation_view::view(read.conn(), req.param("type"), req.param("id"), lang).await {
            Ok(v) => {
                let body = json!(v);
                Ok(Answer::Data { status: 200, body })
            }
            Err(CommandError::Invalid(_)) => Err(refused(
                "/type",
                "translation.target",
                "translate a `page`, or `settings` `site` / `chrome`",
            )),
            Err(e) => Err(e.into()),
        }
    }
}
