//! The chat links of the signed-in person: a code to make one, the list, and
//! removing one.

use crate::{failed, kept, not_found};
use karb_core::sdk::{Address, Answer, Method, Refuse, Request, Who, async_trait, json};
use karb_engine::desk::Host;
use std::sync::{OnceLock, Weak};

/// `POST /v1/bot/link-codes`, `{code, expires_at}`; the code is shown once.
/// Nothing sent with it is read.
pub(crate) struct Code(pub Weak<OnceLock<Host>>);

#[async_trait]
impl Address for Code {
    fn path(&self) -> &'static str {
        "/v1/bot/link-codes"
    }

    fn who(&self) -> Who {
        Who::Person(&["agent:chat"])
    }

    fn method(&self) -> Method {
        Method::Post
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let desk = kept(&self.0)?;
        let host = desk.get().expect("filled");
        let issued = host.link_code(&req.person()?.sub).await;
        let issued = issued.map_err(failed)?;
        let body = json!({ "code": issued.code, "expires_at": issued.expires_at });
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/bot/links`, `{links: [{id, external_ref, created_at, expires_at,
/// last_used_at}]}`: the caller's own active links, newest first.
pub(crate) struct List(pub Weak<OnceLock<Host>>);

#[async_trait]
impl Address for List {
    fn path(&self) -> &'static str {
        "/v1/bot/links"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let desk = kept(&self.0)?;
        let links = desk.get().expect("filled").links(&req.person()?.sub).await;
        let body = json!({ "links": links.map_err(failed)? });
        Ok(Answer::Data { status: 200, body })
    }
}

/// `DELETE /v1/bot/links/{id}`: 204, or 404 `bot.link_not_found` unless it is
/// the caller's active link.
pub(crate) struct Remove(pub Weak<OnceLock<Host>>);

#[async_trait]
impl Address for Remove {
    fn path(&self) -> &'static str {
        "/v1/bot/links/{id}"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    fn method(&self) -> Method {
        Method::Delete
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let desk = kept(&self.0)?;
        let host = desk.get().expect("filled");
        let revoked = host.unlink(&req.person()?.sub, req.param("id")).await;
        if !revoked.map_err(failed)? {
            return Err(not_found("bot.link_not_found", "link not found"));
        }
        let body = json!(null);
        Ok(Answer::Data { status: 204, body })
    }
}
