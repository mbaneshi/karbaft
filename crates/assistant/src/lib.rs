//! The assistant's doors: addresses over the engine. A shared program: always
//! built in, with no switch. The engine is a consumer of the kernel and so
//! declares no address; the host hands it what it reads.

use karb_core::sdk::{
    Address, Answer, Module, ModuleBuilder, Refuse, Request, Who, async_trait, json,
};
use karb_engine::chat::History;

pub struct Assistant {
    history: History,
}

impl Assistant {
    /// `history` is the site's conversations, as the engine reads them.
    pub fn new(history: History) -> Assistant {
        Assistant { history }
    }
}

impl Module for Assistant {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Conversations(self.history.clone()));
    }
}

/// `GET /v1/agent/conversations`, `{conversations: [{id, title, updated_at}]}`:
/// the caller's own newest, by the last message.
struct Conversations(History);

#[async_trait]
impl Address for Conversations {
    fn path(&self) -> &'static str {
        "/v1/agent/conversations"
    }

    fn who(&self) -> Who {
        Who::Person(&["agent:chat"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let listed = self.0.conversations(&req.person()?.sub).await;
        let conversations = listed.map_err(|e| Refuse::Failed(format!("{e:#}")))?;
        let body = json!({ "conversations": conversations });
        Ok(Answer::Data { status: 200, body })
    }
}
