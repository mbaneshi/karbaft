//! Daftar's part of the program: the seven routes of the data dashboard, as
//! addresses. Always built in, with no switch.
//!
//! | Method and path | Request | Response | Permission |
//! |---|---|---|---|
//! | `GET /v1/daftar/tables` | | `Catalogue` | signed in |
//! | `GET /v1/daftar/tables/{table}/rows` | `BrowseQuery` | `BrowsePage` | signed in |
//! | `GET /v1/daftar/tables/{table}/rows/{key}` | | `Row` | signed in |
//! | `GET /v1/daftar/tables/{table}/rows/{key}/history` | | `RowHistory` | signed in |
//! | `POST /v1/daftar/reveal` | `RevealRequest` | `RevealResponse` | `data:reveal` |
//! | `POST /v1/daftar/export` | `ExportRequest` | `text/csv` | `data:export` |
//! | `POST /v1/daftar/query` | `QueryRequest` | `QueryResponse` | `data:query` |
//!
//! Entity tables also need `<type>:read`, as on `/v1/entities`. Reveal, export
//! and query hard-refuse an agent whatever its permissions (ruling 2); they are
//! routes, not commands, so they never appear in an agent's tool list. Writes
//! are not here: Daftar edits entities through their own commands (ruling 4).
//! TypeScript mirror: `web/dashboard/src/lib/api/daftar.ts`.

use crate::open::{self, Asker};
use crate::types::*;
use crate::{DaftarError, TableSpec, browse, history, owner_only, query};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::command::{Command, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::entitlement::Purchase;
use karb_core::entity::EntityDef;
use karb_core::ids::IdGen;
use karb_core::module::ModuleRegistry;
use karb_core::sdk::{
    Address, Answer, CommandError, Method, Module, ModuleBuilder, Refuse, Request, Takes, Who,
    async_trait,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, Weak};

/// What the host gives. The module list is built after the parts, so it is
/// bound later, and weakly, for it holds this part; it is read at every request, for locks and switches change.
#[derive(Clone)]
pub struct Host {
    pub modules: Arc<OnceLock<Weak<ModuleRegistry>>>,
    pub pool: SqlitePool,
    pub data_dir: PathBuf,
    /// What the events of a reveal, an export and a query are written with.
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
}

/// The largest body a call takes.
const BODY: usize = 2 * 1024 * 1024;

pub struct Daftar {
    host: Host,
}

impl Daftar {
    pub fn new(host: Host) -> Daftar {
        Daftar { host }
    }
}

impl Module for Daftar {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Tables(self.host.clone()));
        m.address(Rows(self.host.clone()));
        m.address(OneRow(self.host.clone()));
        m.address(History(self.host.clone()));
        m.address(Reveal(self.host.clone()));
        m.address(Export(self.host.clone()));
        m.address(Query(self.host.clone()));
    }
}

/// Every registered entity, enabled or not.
fn records(modules: &ModuleRegistry) -> Vec<Arc<EntityDef>> {
    modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["entities"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["type"].as_str().and_then(|t| modules.entity(t)))
        .collect()
}

/// The tables `user` may open, as `GET /v1/daftar/tables` lists them; the
/// assistant offers from the same list.
pub async fn tables_of(
    modules: &ModuleRegistry,
    pool: &SqlitePool,
    user: &Actor,
) -> Result<Vec<Table>, DaftarError> {
    let may = |right: &str| user.can(right);
    let on = |module: &str| modules.is_enabled(module);
    let asker = Asker {
        may: &may,
        buys: <Purchase as Command>::PERMISSION,
        records: records(modules),
    };
    open::readable_tables(pool, &asker, &on).await
}

impl Host {
    fn modules(&self) -> Result<Arc<ModuleRegistry>, Refuse> {
        let none = || Refuse::Failed("the module list is not bound".into());
        self.modules.get().and_then(Weak::upgrade).ok_or_else(none)
    }

    /// The table, if `user` may open it.
    async fn spec_for(&self, user: &Actor, table: &str) -> Result<TableSpec, Refuse> {
        let modules = self.modules()?;
        let may = |right: &str| user.can(right);
        let asker = Asker {
            may: &may,
            buys: <Purchase as Command>::PERMISSION,
            records: records(&modules),
        };
        let withheld = modules.withheld_tables();
        let got = open::spec_for(&self.pool, &asker, &withheld, table).await;
        got.map_err(refused)
    }
}

/// How each of Daftar's errors is answered.
fn refused(e: DaftarError) -> Refuse {
    let said = |status, code, text: String| Refuse::Said { status, code, text };
    match e {
        DaftarError::TableNotFound => said(404, "data.table_not_found", "unknown table".into()),
        DaftarError::RowNotFound => said(404, "data.row_not_found", "row not found".into()),
        DaftarError::Invalid {
            pointer,
            code,
            message,
        } => {
            let mut errors = FieldErrors::default();
            errors.insert(pointer, code, message);
            CommandError::Invalid(errors).into()
        }
        DaftarError::NoRight => {
            let reason = "no right to this table".to_owned();
            CommandError::Forbidden { reason }.into()
        }
        DaftarError::Forbidden(why) => said(403, "data.forbidden", why),
        why @ DaftarError::QueryJoin => said(422, "data.query_join", why.to_string()),
        DaftarError::QueryRejected(why) => said(422, "data.query_rejected", why),
        DaftarError::QueryTimeout => {
            let why = "the query took longer than 2 seconds".into();
            said(422, "data.query_timeout", why)
        }
        DaftarError::QueryFailed(why) => said(422, "data.query_failed", why),
        DaftarError::Other(err) => Refuse::Failed(format!("{err:#}")),
    }
}

fn answer(got: impl Serialize) -> Result<Answer, Refuse> {
    let body = serde_json::to_value(got).map_err(|e| Refuse::Failed(e.to_string()))?;
    Ok(Answer::Data { status: 200, body })
}

/// The body as `T`. A value that was sent never comes back in the refusal:
/// of what does not fit, only a missing field is named.
fn sent<T: DeserializeOwned>(req: &Request) -> Result<T, Refuse> {
    let read: Value = req.body()?;
    serde_json::from_value(read).map_err(|e| {
        let why = e.to_string();
        let mut said = "the body is not what this address takes".to_owned();
        if why.starts_with("missing field") {
            said = format!("{said}: {why}");
        }
        CommandError::Invalid(FieldErrors::root("invalid", said)).into()
    })
}

/// The rows' query. A value that cannot be read is said in the words a query
/// string is refused in elsewhere.
fn browse_query(req: &Request) -> Result<BrowseQuery, Refuse> {
    let text = |key: &str| req.query.get(key).cloned();
    let unread = |why: String| Refuse::Said {
        status: 400,
        code: "request.malformed",
        text: format!("Failed to deserialize query string: {why}"),
    };
    let limit = text("limit").map(|v| v.parse::<u32>());
    let desc = text("desc").map(|v| v.parse::<bool>());
    Ok(BrowseQuery {
        after: text("after"),
        limit: limit
            .transpose()
            .map_err(|e| unread(format!("limit: {e}")))?,
        sort: text("sort"),
        desc: desc
            .transpose()
            .map_err(|e| unread(format!("desc: {e}")))?
            .unwrap_or(false),
        q: text("q"),
        filters: text("filters"),
        columns: text("columns"),
    })
}

impl Host {
    fn acting(&self, user: &Actor) -> Ctx {
        Ctx {
            lang: None,
            actor: user.clone(),
            clock: self.clock.clone(),
            ids: self.ids.clone(),
            cause: None,
        }
    }
}

struct Tables(Host);

#[async_trait]
impl Address for Tables {
    fn path(&self) -> &'static str {
        "/v1/daftar/tables"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let got = tables_of(&*self.0.modules()?, &self.0.pool, req.person()?).await;
        answer(Catalogue {
            tables: got.map_err(refused)?,
        })
    }
}

struct Rows(Host);

#[async_trait]
impl Address for Rows {
    fn path(&self) -> &'static str {
        "/v1/daftar/tables/{table}/rows"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        // The right to the table is asked before the query is read.
        let spec = self.0.spec_for(req.person()?, req.param("table")).await?;
        let query = browse_query(&req)?;
        let params = browse::BrowseParams::from_query(&query).map_err(refused)?;
        let got = browse::browse(&self.0.pool, &spec, &params).await;
        answer(got.map_err(refused)?)
    }
}

struct OneRow(Host);

#[async_trait]
impl Address for OneRow {
    fn path(&self) -> &'static str {
        "/v1/daftar/tables/{table}/rows/{key}"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let spec = self.0.spec_for(req.person()?, req.param("table")).await?;
        let got = browse::row(&self.0.pool, &spec, req.param("key")).await;
        answer(got.map_err(refused)?)
    }
}

struct History(Host);

#[async_trait]
impl Address for History {
    fn path(&self) -> &'static str {
        "/v1/daftar/tables/{table}/rows/{key}/history"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let spec = self.0.spec_for(req.person()?, req.param("table")).await?;
        let got = history::history(&self.0.pool, &spec, req.param("key")).await;
        answer(got.map_err(refused)?)
    }
}

/// Ruling 2: an agent is refused before anything else is looked at. The right
/// itself the server has asked, from [`Address::who`].
fn owner(req: &Request) -> Result<&Actor, Refuse> {
    let user = req.person()?;
    owner_only(user).map_err(refused)?;
    Ok(user)
}

struct Reveal(Host);

#[async_trait]
impl Address for Reveal {
    fn path(&self) -> &'static str {
        "/v1/daftar/reveal"
    }

    fn who(&self) -> Who {
        Who::Person(&[PERM_REVEAL])
    }

    fn method(&self) -> Method {
        Method::Post
    }

    fn takes(&self) -> Takes {
        Takes::Json(BODY)
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let user = owner(&req)?;
        let asked: RevealRequest = sent(&req)?;
        let spec = self.0.spec_for(user, &asked.table).await?;
        let ctx = self.0.acting(user);
        let got = browse::reveal(&self.0.pool, &ctx, &spec, &asked.key, &asked.column).await;
        answer(RevealResponse {
            value: got.map_err(refused)?,
        })
    }
}

struct Export(Host);

#[async_trait]
impl Address for Export {
    fn path(&self) -> &'static str {
        "/v1/daftar/export"
    }

    fn who(&self) -> Who {
        Who::Person(&[PERM_EXPORT])
    }

    fn method(&self) -> Method {
        Method::Post
    }

    fn takes(&self) -> Takes {
        Takes::Json(BODY)
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let user = owner(&req)?;
        let asked: ExportRequest = sent(&req)?;
        let spec = self.0.spec_for(user, &asked.table).await?;
        let ctx = self.0.acting(user);
        let csv = browse::export_csv(&self.0.pool, &ctx, &spec, &asked).await;
        Ok(Answer::File {
            name: format!("{}.csv", spec.name),
            content_type: "text/csv".to_owned(),
            bytes: csv.map_err(refused)?.into_bytes(),
        })
    }
}

struct Query(Host);

#[async_trait]
impl Address for Query {
    fn path(&self) -> &'static str {
        "/v1/daftar/query"
    }

    fn who(&self) -> Who {
        Who::Person(&[PERM_QUERY])
    }

    fn method(&self) -> Method {
        Method::Post
    }

    fn takes(&self) -> Takes {
        Takes::Json(BODY)
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let user = owner(&req)?;
        let asked: QueryRequest = sent(&req)?;
        let withheld = self.0.modules()?.withheld_tables();
        let ctx = self.0.acting(user);
        let got = query::run(&self.0.pool, &self.0.data_dir, &ctx, &asked.sql, &withheld).await;
        answer(got.map_err(refused)?)
    }
}
