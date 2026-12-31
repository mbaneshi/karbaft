//! A signed-in customer's own tickets, to read. Whose they are comes from the
//! kernel ([`Request::member`]), never from what was asked; another customer's
//! ticket is not there.

use crate::record::Ticket;
use karb_core::sdk::{Address, Answer, Find, Refuse, Request, Value, Who, async_trait, json};

/// The right a customer holds on their own tickets.
const RIGHT: &str = "ticket:own";
/// The most tickets one answer lists, newest change first.
const LISTED: u32 = 100;

/// What of a ticket its customer is told: not who on the staff has it, not the
/// subject id.
fn told(row: &Value, ticket: Ticket) -> Value {
    json!({
        "id": row["id"],
        "subject": ticket.subject,
        "body": ticket.body,
        "status": ticket.status,
        "replies": ticket.replies,
        "created_at": row["created_at"],
        "updated_at": row["updated_at"],
    })
}

/// The customer's tickets that `find` names.
async fn theirs(req: &Request, find: Find) -> Result<Vec<Value>, Refuse> {
    let me = req.member().ok_or(Refuse::NotFound)?.to_owned();
    let mut read = req.read().await.map_err(Refuse::Command)?;
    let find = find.eq("subject_id", me);
    let rows = read.records().find("ticket", &find).await;
    let rows = rows.map_err(Refuse::Command)?;
    let told = rows.iter().filter_map(|row| {
        let ticket = serde_json::from_value(row["data"].clone()).ok()?;
        Some(told(row, ticket))
    });
    Ok(told.collect())
}

/// `GET /v1/tickets/mine`: my tickets.
pub(crate) struct Mine;

#[async_trait]
impl Address for Mine {
    fn path(&self) -> &'static str {
        "/v1/tickets/mine"
    }
    fn who(&self) -> Who {
        Who::Member(RIGHT)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let find = Find::all()
            .order_by("updated_at")
            .descending()
            .limit(LISTED);
        let body = json!({"tickets": theirs(&req, find).await?});
        Ok(Answer::Data { status: 200, body })
    }
}

/// `GET /v1/tickets/mine/{id}`: one of them.
pub(crate) struct One;

#[async_trait]
impl Address for One {
    fn path(&self) -> &'static str {
        "/v1/tickets/mine/{id}"
    }
    fn who(&self) -> Who {
        Who::Member(RIGHT)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let find = Find::all().eq("id", req.param("id").to_owned());
        let body = theirs(&req, find).await?.pop().ok_or(Refuse::NotFound)?;
        Ok(Answer::Data { status: 200, body })
    }
}
