//! What a signed-in customer writes: a new ticket, and an answer on their own.
//! Both commands take the customer's id as input, so only a visitor may call
//! them: the address fills it from [`Request::member`], and no staff member or
//! assistant can name a customer.

use crate::record::{By, REPLIES_MAX, Reply, State, Ticket};
use karb_core::sdk::{
    Address, Answer, Autonomy, Caller, Command, CommandError, Ctx, Db, FieldErrors, Method, Refuse,
    Request, Takes, Value, Who, async_trait, json, to_db,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::time::Duration;

/// The right a customer holds on their own tickets.
pub(crate) const RIGHT: &str = "ticket:own";
/// A body in bytes: 4000 characters in any script, escaped or not.
const BODY_MAX: usize = 32_000;
/// New tickets and answers one customer may send, and in how long.
pub(crate) const NEW: (&str, u32, Duration) = ("ticket.new", 10, Duration::from_secs(24 * 3600));
pub(crate) const SAID: (&str, u32, Duration) = ("ticket.said", 30, Duration::from_secs(3600));

#[derive(Deserialize, JsonSchema)]
pub struct WriteIn {
    pub customer: String,
    #[schemars(length(min = 1, max = 120))]
    pub subject: String,
    #[schemars(length(min = 1, max = 4000))]
    pub body: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct ReplyIn {
    pub customer: String,
    pub id: String,
    #[schemars(length(min = 1, max = 4000))]
    pub text: String,
}

fn invalid(code: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message.to_owned()))
}

pub(crate) struct Write {
    pub db: Db,
}

#[async_trait]
impl Command for Write {
    const NAME: &'static str = "tickets.write";
    const DESCRIPTION: &'static str = "A signed-in customer opens a ticket of their own.";
    const PERMISSION: &'static str = RIGHT;
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    type Input = WriteIn;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: WriteIn) -> Result<Value, CommandError> {
        let ticket = Ticket {
            subject: input.subject.trim().to_owned(),
            body: input.body.trim().to_owned(),
            picture: None,
            status: State::Open,
            assignee: String::new(),
            replies: Vec::new(),
            subject_id: Some(input.customer),
        };
        let data = serde_json::to_value(&ticket).map_err(|e| CommandError::Other(e.into()))?;
        let mut tx = self.db.write(Self::NAME).await?;
        let (id, _) = tx.create(ctx, "ticket", data).await?;
        tx.commit().await?;
        Ok(json!({"id": id}))
    }
}

pub(crate) struct Say {
    pub db: Db,
}

#[async_trait]
impl Command for Say {
    const NAME: &'static str = "tickets.reply";
    const DESCRIPTION: &'static str = "A signed-in customer answers on a ticket of their own.";
    const PERMISSION: &'static str = RIGHT;
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    type Input = ReplyIn;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: ReplyIn) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let row = tx.records().get("ticket", &input.id).await?;
        let row = row.ok_or(CommandError::EntityNotFound)?;
        let mut ticket: Ticket = serde_json::from_value(row["data"].clone())
            .map_err(|_| invalid("ticket.unreadable", "این تیکت خوانده نشد."))?;
        // Somebody else's is not there, whatever its id.
        if ticket.subject_id.as_deref() != Some(input.customer.as_str()) {
            return Err(CommandError::EntityNotFound);
        }
        let text = input.text.trim().to_owned();
        let last = ticket.replies.last();
        // The same words sent twice (a second tap) are kept once.
        if !last.is_some_and(|r| r.by == By::Customer && r.text == text) {
            if ticket.replies.len() >= REPLIES_MAX {
                return Err(invalid(
                    "ticket.full",
                    "این تیکت پر شده است؛ تیکت تازه باز کنید.",
                ));
            }
            ticket.replies.push(Reply {
                at: to_db(ctx.clock.now()),
                by: By::Customer,
                text,
            });
            ticket.status = State::Open;
            let version = row["version"].as_i64().unwrap_or_default();
            let data = serde_json::to_value(&ticket).map_err(|e| CommandError::Other(e.into()))?;
            tx.update(ctx, "ticket", &input.id, data, version).await?;
        }
        tx.commit().await?;
        Ok(json!({"id": input.id, "status": ticket.status}))
    }
}

/// Runs `command` for the signed-in customer, counted under `limit`: what
/// was refused does not count.
async fn send(req: &Request, limit: &str, command: &str, input: Value) -> Result<Value, Refuse> {
    let me = req.member().ok_or(Refuse::NotFound)?;
    let used = req.limit(&[(limit, me)])?;
    match req.run(command, input).await {
        Ok(out) => Ok(out),
        Err(CommandError::EntityNotFound) => {
            used.give_back();
            Err(Refuse::NotFound)
        }
        Err(e) => {
            used.give_back();
            Err(Refuse::Command(e))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    subject: String,
    body: String,
}

/// `POST /v1/tickets/mine`: write a ticket.
pub(crate) struct New;

#[async_trait]
impl Address for New {
    fn path(&self) -> &'static str {
        "/v1/tickets/mine"
    }
    fn who(&self) -> Who {
        Who::Member(RIGHT)
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        Takes::Json(BODY_MAX)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let Written { subject, body } = req.body()?;
        let input = json!({"customer": req.member(), "subject": subject, "body": body});
        let body = send(&req, NEW.0, Write::NAME, input).await?;
        Ok(Answer::Data { status: 201, body })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    text: String,
}

/// `POST /v1/tickets/mine/{id}`: answer on my ticket.
pub(crate) struct Answering;

#[async_trait]
impl Address for Answering {
    fn path(&self) -> &'static str {
        "/v1/tickets/mine/{id}"
    }
    fn who(&self) -> Who {
        Who::Member(RIGHT)
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        Takes::Json(BODY_MAX)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let Said { text } = req.body()?;
        let input = json!({"customer": req.member(), "id": req.param("id"), "text": text});
        let body = send(&req, SAID.0, Say::NAME, input).await?;
        Ok(Answer::Data { status: 200, body })
    }
}
