//! `/b/cancel/{token}`: the page of the patient's cancel link. A GET only
//! shows the booking; the page's form runs the cancel. The token is a secret:
//! it is never logged, and the page is neither kept nor indexed. The cancel
//! burns it, so what the command gave is what the visitor sees next.

use crate::cancel::CancelByLink;
use karb_core::sdk::{
    Address, Answer, Command, CommandError, ModuleBuilder, PublicPage, Refuse, Request, Value, Who,
    async_trait, json,
};
use serde_json::Map;
use std::time::Duration;

const NOTICE: &str = "appointments/notice.html";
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

/// One sentence in the site's frame, from the words `bk_<name>_t` and `_m`.
/// It says so while the module is off too, and shows nothing of a booking.
fn notice(code: &str, name: &str) -> Value {
    json!({"code": code, "name": name, "readable_while_off": true})
}

fn missing(code: &str, name: &str) -> Answer {
    Answer::Page {
        status: 404,
        template: NOTICE,
        data: notice(code, name),
        path: "/b/cancel",
    }
}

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
    /// It cancels only with `cancel`, which a look never says.
    fn writes_on_get(&self) -> &'static [&'static str] {
        &[CancelByLink::NAME]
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
                Refuse::Full(wait) => Refuse::FullPage {
                    wait,
                    template: NOTICE,
                    data: notice("intake.rate_limited", "many"),
                },
                no => no,
            });
        }
        let look = json!({ "token": req.param("token") });
        match req.run(CancelByLink::NAME, look).await {
            Ok(data) => Ok(Answer::Published {
                template: PAGE.template,
                data,
            }),
            Err(CommandError::EntityNotFound | CommandError::Invalid(_)) => {
                Ok(missing("booking.link_invalid", "link"))
            }
            Err(
                CommandError::Forbidden { .. }
                | CommandError::NotFound(_)
                | CommandError::ModuleDisabled
                | CommandError::ModuleUnknown,
            ) => Ok(missing("booking.closed", "closed")),
            Err(e) => Err(e.into()),
        }
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    // Many phones share one address, and one cancel is a look and a send.
    m.limit(LIMIT, 20, Duration::from_secs(10 * 60));
    m.address(CancelLink);
    m.templates(&[
        (PAGE.template, include_str!("../templates/cancel.html")),
        (NOTICE, include_str!("../templates/notice.html")),
    ]);
}
