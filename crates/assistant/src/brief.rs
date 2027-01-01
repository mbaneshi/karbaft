//! `GET /v1/brief`: the morning brief as the dashboard home shows it, for the
//! owner. What is in it is the engine's ([`karb_engine::brief_today`]).

use crate::kept;
use karb_core::sdk::{Address, Answer, Refuse, Request, Who, async_trait, json};
use karb_engine::brief_today::{Host, SITE_STATUS};
use std::sync::{OnceLock, Weak};

pub(crate) struct Today(pub Weak<OnceLock<Host>>);

#[async_trait]
impl Address for Today {
    fn path(&self) -> &'static str {
        "/v1/brief"
    }

    fn who(&self) -> Who {
        Who::Person(&[SITE_STATUS])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let cell = kept(&self.0)?;
        let host = cell.get().expect("filled");
        let brief = host.today(req.person()?.clone(), req.now()).await;
        let brief = brief.map_err(|e| Refuse::Failed(format!("{e:#}")))?;
        let body = json!(brief);
        Ok(Answer::Data { status: 200, body })
    }
}
