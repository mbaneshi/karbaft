use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use crate::limits::{Limits, Refused, Used, opaque};
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// Who may call an address; the kernel checks it before the module's code runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Someone signed in who holds any one of these rights.
    Person(&'static [&'static str]),
    /// Anyone, as a visitor holding this right.
    Visitor(&'static str),
}

impl Who {
    pub(crate) fn names_a_right(&self) -> bool {
        match self {
            Who::Person(rights) => !rights.is_empty() && !rights.contains(&""),
            Who::Visitor(right) => !right.is_empty(),
        }
    }
}

/// One address a module answers: its path, who may call it, and what it does.
#[async_trait]
pub trait Address: Send + Sync + 'static {
    /// As the router takes it; under `/v1/` a refusal is JSON.
    fn path(&self) -> &'static str;
    fn who(&self) -> Who;
    /// Never stored, indexed or named to another site, refusals too.
    fn private(&self) -> bool {
        false
    }
    /// The commands that may write although this is a GET.
    fn writes_on_get(&self) -> &'static [&'static str] {
        &[]
    }
    fn leaves_site(&self) -> bool {
        false
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}

/// What an address said at the start, kept. Not a name of the sdk.
#[derive(Clone)]
pub struct Declared {
    pub path: &'static str,
    pub who: Who,
    pub private: bool,
    pub leaves_site: bool,
    writes_on_get: &'static [&'static str],
    address: Arc<dyn Address>,
    limits: Arc<Limits>,
}

impl Declared {
    pub fn of(address: Arc<dyn Address>) -> Declared {
        Declared {
            path: address.path(),
            who: address.who(),
            private: address.private(),
            leaves_site: address.leaves_site(),
            writes_on_get: address.writes_on_get(),
            address,
            limits: Arc::default(),
        }
    }

    /// The limits its module declared.
    pub(crate) fn limited_by(mut self, limits: Arc<Limits>) -> Declared {
        self.limits = limits;
        self
    }

    pub fn limits(&self) -> &Arc<Limits> {
        &self.limits
    }

    pub fn writes_on_get(&self) -> &'static [&'static str] {
        self.writes_on_get
    }

    pub async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        self.address.answer(req).await
    }

    /// The request for one call; what it may write is this address's own.
    pub fn request(&self, ctx: Ctx, commands: Arc<Commands>) -> Request {
        Request {
            params: HashMap::new(),
            head: false,
            user_agent: String::new(),
            forms_closed: false,
            ctx,
            commands,
            writes: self.writes_on_get,
            limits: self.limits.clone(),
            caller: String::new(),
        }
    }
}

/// What a caller asked, with the caller known; commands run as that caller.
/// ```compile_fail
/// fn around(req: karb_core::address::Request) {
///     let _ = (&req.commands, &req.ctx);
/// }
/// ```
pub struct Request {
    pub params: HashMap<String, String>,
    pub head: bool,
    pub user_agent: String,
    ctx: Ctx,
    commands: Arc<Commands>,
    writes: &'static [&'static str],
    limits: Arc<Limits>,
    caller: String,
    /// This site's forms note nothing (a public sample).
    pub forms_closed: bool,
}

impl Request {
    /// Who is calling, as a key that names no address.
    pub fn caller(&self) -> &str {
        &self.caller
    }

    /// The server says where the call came from; only a hash of it is kept.
    pub fn called_from(&mut self, address: &str) {
        self.caller = opaque(address);
    }

    /// One use of each `(limit, key)`, all or none. Refused, it is
    /// [`Refuse::Full`] with the longest of the waits.
    pub fn limit(&self, asks: &[(&str, &str)]) -> Result<Used, Refuse> {
        let taken = self.limits.take(asks, self.ctx.clock.now());
        taken.map_err(|no| match no {
            Refused::Full(wait) => Refuse::Full(wait),
            Refused::Unknown(name) => Refuse::Failed(format!("no limit is declared as {name}")),
        })
    }

    pub fn param(&self, name: &str) -> &str {
        self.params.get(name).map_or("", String::as_str)
    }

    /// Runs a command as the caller. A GET writes nothing: only a command that
    /// reads, or one the address names in `writes_on_get`.
    pub async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        let reads = self.commands.authorize(&self.ctx, name)?.reads();
        if !reads && !self.writes.contains(&name) {
            let reason = format!("{name} writes, and this address is a GET");
            return Err(CommandError::Forbidden { reason });
        }
        self.commands.run(&self.ctx, name, input).await
    }
}

/// What the module gives back; the kernel draws the page and sets the headers.
#[derive(Debug)]
pub enum Answer {
    /// A template of the module in the site's frame; `path` is what the
    /// template is told the page's address is.
    Page {
        template: &'static str,
        data: Value,
        path: &'static str,
    },
    Leave(String),
}

/// Why there is no answer; the kernel answers it the same way everywhere.
#[derive(Debug)]
pub enum Refuse {
    NotFound,
    /// A command's refusal, answered as the area answers it.
    Command(CommandError),
    /// A limit is used up: how long until it has room.
    Full(std::time::Duration),
    /// Something broke; the text is logged, never shown.
    Failed(String),
}

impl From<CommandError> for Refuse {
    fn from(e: CommandError) -> Refuse {
        Refuse::Command(e)
    }
}

/// Agents that only fetch a link to preview it; not `curl`, a person's test.
const PREVIEW_AGENTS: &str =
    "bot whatsapp facebookexternalhit telegrambot bale preview crawler spider slack";

/// Whether the agent only fetches the link to show a preview.
pub fn link_preview(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    PREVIEW_AGENTS.split(' ').any(|p| ua.contains(p))
}
