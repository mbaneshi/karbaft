use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use crate::entity::EntityDef;
use crate::limits::{Limits, Refused, Used, opaque};
use crate::module_db::Read;
use crate::public_page::{PageError, PageInput, PublicPage};
use async_trait::async_trait;
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Who may call an address; the kernel checks it before the module's code runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Someone signed in who holds any one of these rights.
    Person(&'static [&'static str]),
    /// Anyone, as a visitor holding this right.
    Visitor(&'static str),
    /// Anyone, with no right at all: it runs no command, it only reads.
    Anyone,
}

impl Who {
    pub(crate) fn names_a_right(&self) -> bool {
        match self {
            Who::Person(rights) => !rights.is_empty() && !rights.contains(&""),
            Who::Visitor(right) => !right.is_empty(),
            Who::Anyone => true,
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
    /// May send the caller to another site.
    fn leaves_site(&self) -> bool {
        false
    }
    /// A page of the public site, for [`Who::Anyone`]: the server draws it in
    /// the site's frame, under each language too, and takes the form it names.
    fn page(&self) -> Option<&PublicPage> {
        None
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
    pub page: Option<PublicPage>,
    writes_on_get: &'static [&'static str],
    address: Arc<dyn Address>,
    /// Its module's record types, for [`Request::read`].
    pub(crate) own: Vec<Arc<EntityDef>>,
    limits: Arc<Limits>,
}

impl Declared {
    pub fn of(address: Arc<dyn Address>) -> Declared {
        Declared {
            path: address.path(),
            who: address.who(),
            private: address.private(),
            leaves_site: address.leaves_site(),
            page: address.page().copied(),
            writes_on_get: address.writes_on_get(),
            address,
            own: Vec::new(),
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

    /// The request for one call. What it may write is this address's own;
    /// `reads` is a pool that cannot write.
    pub fn request(
        &self,
        ctx: Ctx,
        commands: Arc<Commands>,
        reads: SqlitePool,
        user_agent: &str,
    ) -> Request {
        Request {
            params: BTreeMap::new(),
            query: BTreeMap::new(),
            head: false,
            user_agent: user_agent.to_owned(),
            forms_closed: false,
            ctx,
            commands,
            writes: (self.who != Who::Anyone).then_some(self.writes_on_get),
            reads,
            own: self.own.clone(),
            limits: self.limits.clone(),
            caller: String::new(),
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
    pub params: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
    /// A HEAD: answered like a GET, noted like nothing.
    pub head: bool,
    user_agent: String,
    ctx: Ctx,
    commands: Arc<Commands>,
    /// `None` runs no command.
    writes: Option<&'static [&'static str]>,
    reads: SqlitePool,
    own: Vec<Arc<EntityDef>>,
    limits: Arc<Limits>,
    caller: String,
    /// This site's forms note nothing (a public sample).
    pub forms_closed: bool,
}

impl Request {
    /// Who is calling, as a key that names no address. It changes at every start:
    /// a module never stores it.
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
            Refused::NoKey(name) => Refuse::Failed(format!("the limit {name} got an empty key")),
        })
    }

    pub fn param(&self, name: &str) -> &str {
        self.params.get(name).map_or("", String::as_str)
    }

    /// Whether the caller only fetches the link to show a preview.
    pub fn link_preview(&self) -> bool {
        Request::is_preview(&self.user_agent)
    }

    /// The same, of an agent no address was asked by.
    pub fn is_preview(user_agent: &str) -> bool {
        let ua = user_agent.to_ascii_lowercase();
        PREVIEW_AGENTS.split(' ').any(|p| ua.contains(p))
    }

    /// A snapshot that cannot write, holding the module's own records.
    pub async fn read(&self) -> Result<Read, CommandError> {
        let mut read = Read::begin(&self.reads).await?;
        read.own.clone_from(&self.own);
        Ok(read)
    }

    /// Runs a command as the caller. A GET writes nothing: only a command that
    /// reads, or one the address names in `writes_on_get`.
    pub async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        let Some(writes) = self.writes else {
            let reason = format!("{name} is not run: this address is for anyone");
            return Err(CommandError::Forbidden { reason });
        };
        let reads = self.commands.authorize(&self.ctx, name)?.reads();
        if !reads && !writes.contains(&name) {
            let reason = format!("{name} writes, and this address is a GET");
            return Err(CommandError::Forbidden { reason });
        }
        self.commands.run(&self.ctx, name, input).await
    }
}

/// A module's public page is an address for anyone.
#[async_trait]
impl Address for PublicPage {
    fn path(&self) -> &'static str {
        self.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(self)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let input = PageInput {
            params: req.params,
            query: req.query,
        };
        let data = (self.load)(&mut read, input).await.map_err(|e| match e {
            PageError::NotFound => Refuse::NotFound,
            PageError::Failed(e) => Refuse::Failed(e.to_string()),
        })?;
        Ok(Answer::Published {
            template: self.template,
            data,
        })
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
    /// The data of a [`Address::page`], drawn with what a visitor's page holds.
    Published { template: &'static str, data: Value },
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
