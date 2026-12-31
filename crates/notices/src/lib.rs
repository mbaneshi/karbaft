//! What a signed-in person is told: what waits for them (`/v1/inbox`) and what
//! did not go out (`/v1/outbox/failures`). A shared program: always built in,
//! with no switch, and using only what `karb_core::sdk` offers.

use karb_core::sdk::{
    Address, Answer, CommandError, FieldErrors, Module, ModuleBuilder, Refuse, Request, Who,
    async_trait, json, outbox,
};

pub struct Notices;

impl Module for Notices {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Waiting);
        m.address(NotSent);
    }
}

/// `GET /v1/inbox`, `{items, failed}`: everything that waits for this person.
/// Each source returns nothing to who may not read it, so no right is asked
/// here. No total is sent: the kernel's count is not gated by permission.
/// Decisions go through each item's own `approve` or `reject` command.
struct Waiting;

#[async_trait]
impl Address for Waiting {
    fn path(&self) -> &'static str {
        "/v1/inbox"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let view = req.read().await?.inbox(&req).await?;
        let body = json!(view);
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/outbox/failures` (H0-9, K7): messages that failed for good, and
/// those sent that did not arrive, for whoever may retry them (the owner).
/// Metadata only, never the text; retry is the `outbox.retry` command.
/// `{items, total, undelivered, waiting, waiting_since}`, newest first,
/// `limit` 1..=200 (default 50).
struct NotSent;

#[async_trait]
impl Address for NotSent {
    fn path(&self) -> &'static str {
        "/v1/outbox/failures"
    }

    fn who(&self) -> Who {
        Who::Person(&["outbox:retry"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let limit = match req.query.get("limit") {
            None => 50,
            Some(n) => n.parse().map_err(|_| {
                let why = FieldErrors::root("invalid", "limit is a number".to_owned());
                CommandError::Invalid(why)
            })?,
        };
        let mut read = req.read().await?;
        let all = outbox::not_gone_out(&req, &mut read, limit).await?;
        let body = json!(all);
        Ok(Answer::Data { status: 200, body })
    }
}
