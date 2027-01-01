//! `GET /v1/brief`: the morning brief as the dashboard home shows it, for the
//! owner. What is in it is the engine's ([`karb_engine::brief_today`]).

use karb_core::sdk::{Address, Answer, Refuse, Request, Who, async_trait, json};
use karb_engine::brief_today::{Reader, SITE_STATUS};

pub(crate) struct Today(pub Reader);

#[async_trait]
impl Address for Today {
    fn path(&self) -> &'static str {
        "/v1/brief"
    }

    fn who(&self) -> Who {
        Who::Person(&[SITE_STATUS])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let host = self.0.get();
        let host = host.ok_or_else(|| Refuse::Failed("the brief has no site yet".to_owned()))?;
        let brief = host.today(req.person()?.clone(), req.now()).await;
        let brief = brief.map_err(|e| Refuse::Failed(format!("{e:#}")))?;
        let body = json!(brief);
        Ok(Answer::Data { status: 200, body })
    }
}
