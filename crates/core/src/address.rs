use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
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
    /// May send the caller to another site.
    fn leaves_site(&self) -> bool {
        false
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}

impl dyn Address {
    /// The request for one call; what it may write is this address's own.
    pub fn request(&self, ctx: Ctx, commands: Arc<Commands>) -> Request {
        Request {
            params: HashMap::new(),
            head: false,
            user_agent: String::new(),
            forms_closed: false,
            ctx,
            commands,
            writes: self.writes_on_get(),
        }
    }
}

/// What a caller asked, with the caller already known; commands run through it
/// as that caller, and a GET writes only what its address names.
/// ```compile_fail
/// fn around(req: karb_core::address::Request) {
///     let _ = (&req.commands, &req.ctx);
/// }
/// ```
pub struct Request {
    pub params: HashMap<String, String>,
    /// A HEAD: answered like a GET, noted like nothing.
    pub head: bool,
    pub user_agent: String,
    ctx: Ctx,
    commands: Arc<Commands>,
    writes: &'static [&'static str],
    /// This site's forms note nothing (a public sample).
    pub forms_closed: bool,
}

impl Request {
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
    /// To another site; only from an address that `leaves_site`.
    Leave(String),
}

/// Why there is no answer; the kernel turns it into the same page or error
/// everywhere.
#[derive(Debug)]
pub enum Refuse {
    /// The site's "not found" page.
    NotFound,
    /// A command's refusal, answered as the area answers it.
    Command(CommandError),
    /// Something broke; the text is logged, never shown.
    Failed(String),
}

impl From<CommandError> for Refuse {
    fn from(e: CommandError) -> Refuse {
        Refuse::Command(e)
    }
}

/// Parts of the agents that only fetch a link to show a preview. `curl` is
/// deliberately absent: the founder tests a link with it.
const PREVIEW_AGENTS: &str =
    "bot whatsapp facebookexternalhit telegrambot bale preview crawler spider slack";

/// Whether the agent only fetches the link to show a preview.
pub fn link_preview(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    PREVIEW_AGENTS.split(' ').any(|p| ua.contains(p))
}
