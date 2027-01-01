//! The assistant's doors: addresses over the engine. A shared program: always
//! built in, with no switch. The engine is a consumer of the kernel and so
//! declares no address; the host hands it what it reads.

use karb_core::sdk::{
    Address, Answer, Module, ModuleBuilder, Refuse, Request, Who, async_trait, json,
};
use karb_engine::brief_today::Reader;
use karb_engine::chat::History;
use karb_engine::desk::{Desk, Host};

mod brief;
mod links;

pub struct Assistant {
    history: History,
    brief: Reader,
    desk: Desk,
}

impl Assistant {
    /// `history` is the site's conversations, as the engine reads them;
    /// `brief` reads the morning brief and `desk` asks the assistant, once the
    /// host has filled them.
    pub fn new(history: History, brief: Reader, desk: Desk) -> Assistant {
        Assistant {
            history,
            brief,
            desk,
        }
    }
}

impl Module for Assistant {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Conversations(self.history.clone()));
        m.address(brief::Today(self.brief.clone()));
        m.address(Messages(self.history.clone()));
        m.address(Turn(self.desk.clone()));
        m.address(Tools(self.desk.clone()));
        m.address(links::Code(self.desk.clone()));
        m.address(links::List(self.desk.clone()));
        m.address(links::Remove(self.desk.clone()));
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

fn failed(e: anyhow::Error) -> Refuse {
    Refuse::Failed(format!("{e:#}"))
}

fn not_found(code: &'static str, text: &str) -> Refuse {
    let text = text.to_owned();
    Refuse::Said {
        status: 404,
        code,
        text,
    }
}

fn filled(desk: &Desk) -> Result<&Host, Refuse> {
    let none = || Refuse::Failed("the assistant has no site yet".to_owned());
    desk.get().ok_or_else(none)
}

/// `GET /v1/agent/conversations/{id}`, `{messages: [{role, content, pictures?,
/// view?}]}`, oldest first, without tool messages; `view` only on a reply that
/// carries one and still passes the check. 404
/// `agent.conversation_not_found` unless it is the caller's.
struct Messages(History);

#[async_trait]
impl Address for Messages {
    fn path(&self) -> &'static str {
        "/v1/agent/conversations/{id}"
    }

    fn who(&self) -> Who {
        Who::Person(&["agent:chat"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let found = self.0.messages(&req.person()?.sub, req.param("id")).await;
        let messages = found
            .map_err(failed)?
            .ok_or_else(|| not_found("agent.conversation_not_found", "conversation not found"))?;
        let body = json!({ "messages": messages });
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/agent/turns/{turn_ref}`: what the caller's turn marked `turn_ref`
/// is doing: `{state, steps: [{kind, tool, status}]}`. Only a turn on the
/// engine has steps. 404 `agent.turn_not_found` when the caller has no such
/// turn (yet).
struct Turn(Desk);

#[async_trait]
impl Address for Turn {
    fn path(&self) -> &'static str {
        "/v1/agent/turns/{turn_ref}"
    }

    fn who(&self) -> Who {
        Who::Person(&["agent:chat"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let assistant = &filled(&self.0)?.assistant;
        let found = assistant
            .turn_progress(&req.person()?.sub, req.param("turn_ref"))
            .await;
        let turn = found
            .map_err(failed)?
            .ok_or_else(|| not_found("agent.turn_not_found", "turn not found"))?;
        let body = json!(turn);
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/agent/tools`, `{tools}`: the caller's permitted commands as
/// OpenAI-style function tools.
struct Tools(Desk);

#[async_trait]
impl Address for Tools {
    fn path(&self) -> &'static str {
        "/v1/agent/tools"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let body = json!({ "tools": filled(&self.0)?.tools(req.person()?) });
        Ok(Answer::Data { status: 200, body })
    }
}
