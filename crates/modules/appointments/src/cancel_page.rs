//! `/b/cancel/{token}`: the page of the patient's cancel link. A GET only
//! shows the booking; the page's form runs the cancel. The token is a secret:
//! it is never logged, and the page is neither kept nor indexed. The cancel
//! burns it, so what the command gave is what the visitor sees next.

use crate::cancel::{CancelByLink, look};
use crate::notice;
use karb_core::sdk::{
    Address, Answer, Command, CommandError, ModuleBuilder, PublicPage, Refuse, Request, Value, Who,
    async_trait, json,
};
use serde_json::Map;
use std::time::Duration;

/// Looks and cancels together, by one address in ten minutes.
const LIMIT: &str = "cancel_links";

static PAGE: PublicPage = PublicPage {
    path: "/b/cancel/{token}",
    // Asked through `CancelLink::answer` alone.
    load: |_, _| Box::pin(async { Ok(Value::Null) }),
    template: "appointments/cancel.html",
    intake: None,
};

struct CancelLink;

#[async_trait]
impl Address for CancelLink {
    fn path(&self) -> &'static str {
        PAGE.path
    }
    fn who(&self) -> Who {
        Who::Visitor(CancelByLink::PERMISSION)
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&PAGE)
    }
    fn private(&self) -> bool {
        true
    }
    fn runs(&self) -> Option<&'static str> {
        Some(CancelByLink::NAME)
    }
    fn fill(&self, sent: &mut Map<String, Value>, _path: &str, _key: &str) {
        sent.retain(|name, _| name == "token");
        sent.insert("cancel".to_owned(), json!(true));
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        if let Err(no) = req.limit(&[(LIMIT, req.caller())]) {
            return Err(match no {
                Refuse::Full(wait) => {
                    let mut data = notice::data("intake.rate_limited", "many");
                    // Nothing ran: whoever pressed "cancel" is told so.
                    data["same"] = json!(true);
                    let template = notice::TEMPLATE;
                    Refuse::FullPage {
                        wait,
                        template,
                        data,
                    }
                }
                no => no,
            });
        }
        let mut read = req.read().await?;
        match look(&mut read, req.param("token"), req.now()).await {
            Ok(shown) => {
                let mut data = json!(shown);
                // Off, the template says so in its place.
                data["readable_while_off"] = json!(true);
                Ok(Answer::Published {
                    template: PAGE.template,
                    data,
                })
            }
            Err(CommandError::EntityNotFound) => {
                let mut said = notice::data("booking.link_invalid", "link");
                said["closes"] = json!(true);
                Ok(notice::not_there(said))
            }
            Err(e) => Err(e.into()),
        }
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    // Many phones share one address, and one cancel is a look and a send.
    m.limit(LIMIT, 20, Duration::from_secs(10 * 60));
    m.address(CancelLink);
    m.templates(&[(PAGE.template, include_str!("../templates/cancel.html"))]);
}
