//! The assistant's doors: addresses over the engine. A shared program: always
//! built in, with no switch. The engine is a consumer of the kernel and so
//! declares no address; the host hands it what it reads.

use karb_core::sdk::{
    Address, Answer, Module, ModuleBuilder, Refuse, Request, Who, async_trait, json,
};
use karb_engine::brief_today::{self, Reader};
use karb_engine::chat::History;
use karb_engine::desk::{Desk, Host};
use std::sync::{Arc, OnceLock, Weak};

mod brief;
mod links;

pub struct Assistant {
    history: History,
    brief: Weak<OnceLock<brief_today::Host>>,
    desk: Weak<OnceLock<Host>>,
}

impl Assistant {
    /// `history` is the site's conversations, as the engine reads them;
    /// `brief` reads the morning brief and `desk` asks the assistant, once the
    /// host has filled them. Both are the host's to keep: what is in them
    /// leads back to the site's parts, so a part that held them would keep the
    /// site for ever.
    pub fn new(history: History, brief: Reader, desk: Desk) -> Assistant {
        Assistant {
            history,
            brief: Arc::downgrade(&brief),
            desk: Arc::downgrade(&desk),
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

/// What the host keeps for a door, while it keeps it and has filled it.
fn kept<T>(cell: &Weak<OnceLock<T>>) -> Result<Arc<OnceLock<T>>, Refuse> {
    let none = || Refuse::Failed("the assistant has no site yet".to_owned());
    cell.upgrade()
        .filter(|c| c.get().is_some())
        .ok_or_else(none)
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
struct Turn(Weak<OnceLock<Host>>);

#[async_trait]
impl Address for Turn {
    fn path(&self) -> &'static str {
        "/v1/agent/turns/{turn_ref}"
    }

    fn who(&self) -> Who {
        Who::Person(&["agent:chat"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let desk = kept(&self.0)?;
        let assistant = &desk.get().expect("filled").assistant;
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
struct Tools(Weak<OnceLock<Host>>);

#[async_trait]
impl Address for Tools {
    fn path(&self) -> &'static str {
        "/v1/agent/tools"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let desk = kept(&self.0)?;
        let tools = desk.get().expect("filled").tools(req.person()?);
        let body = json!({ "tools": tools });
        Ok(Answer::Data { status: 200, body })
    }
}
