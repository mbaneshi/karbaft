//! Addresses a module answers. The server has checked who calls, and may
//! call, before the handler runs. GET only so far.

use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Who may call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Someone signed in who holds any one of these rights.
    Person(&'static [&'static str]),
    /// Anyone, as a visitor holding this right.
    Visitor(&'static str),
}

#[async_trait]
pub trait Address: Send + Sync + 'static {
    /// As the router takes it; under `/v1/` a refusal is JSON.
    const PATH: &'static str;
    const WHO: Who;
    /// Never stored, indexed or named to another site, refusals too.
    const PRIVATE: bool = false;
    /// The commands that may write although this is a GET.
    const WRITES_ON_GET: &'static [&'static str] = &[];
    /// May send the caller to another site.
    const LEAVES_SITE: bool = false;
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}

#[async_trait]
pub trait Handle: Send + Sync {
    async fn handle(&self, req: Request) -> Result<Answer, Refuse>;
}

#[async_trait]
impl<A: Address> Handle for A {
    async fn handle(&self, req: Request) -> Result<Answer, Refuse> {
        self.answer(req).await
    }
}

/// An [`Address`] as the server mounts it.
#[derive(Clone)]
pub struct Declared {
    pub path: &'static str,
    pub who: Who,
    pub private: bool,
    pub writes_on_get: &'static [&'static str],
    pub leaves_site: bool,
    pub handler: Arc<dyn Handle>,
}

impl Declared {
    pub fn of<A: Address>(address: A) -> Declared {
        Declared {
            path: A::PATH,
            who: A::WHO,
            private: A::PRIVATE,
            writes_on_get: A::WRITES_ON_GET,
            leaves_site: A::LEAVES_SITE,
            handler: Arc::new(address),
        }
    }
}

/// One address has one owner, a module page included.
pub(crate) fn one_owner(
    taken: &mut HashSet<&'static str>,
    pages: impl Iterator<Item = &'static str>,
    addresses: &[Declared],
) -> anyhow::Result<()> {
    for path in pages.chain(addresses.iter().map(|a| a.path)) {
        anyhow::ensure!(taken.insert(path), "{path} is declared twice");
    }
    Ok(())
}

pub struct Request {
    pub params: HashMap<String, String>,
    /// A HEAD: answered like a GET, noted like nothing.
    pub head: bool,
    pub user_agent: String,
    pub ctx: Ctx,
    pub commands: Arc<Commands>,
    pub writes: &'static [&'static str],
    /// This site's forms note nothing (a public sample).
    pub forms_closed: bool,
}

impl Request {
    pub fn param(&self, name: &str) -> &str {
        self.params.get(name).map_or("", String::as_str)
    }

    /// Runs a command as the caller. A GET writes nothing: only a command that
    /// reads, or one the address names in `WRITES_ON_GET`.
    pub async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        let reads = self.commands.authorize(&self.ctx, name)?.reads();
        if !reads && !self.writes.contains(&name) {
            let reason = format!("{name} writes, and this address is a GET");
            return Err(CommandError::Forbidden { reason });
        }
        self.commands.run(&self.ctx, name, input).await
    }
}

#[derive(Debug)]
pub enum Answer {
    /// A template of the module in the site's frame; `path` is what the
    /// template is told the page's address is.
    Page {
        template: &'static str,
        data: Value,
        path: &'static str,
    },
    /// To another site; only from an address with `LEAVES_SITE`.
    Leave(String),
}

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

pub fn link_preview(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    PREVIEW_AGENTS.split(' ').any(|p| ua.contains(p))
}
