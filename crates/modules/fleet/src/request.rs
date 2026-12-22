//! The site-request commands. Each one writes through the module's [`Db`]
//! in one transaction with its own event; none of them calls a host: the
//! control room's job follower does that, after the founder's accept.

use crate::{RequestState, SiteRequest};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Tx, Value, anyhow, async_trait,
    json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const TABLE: &str = "fleet_fleet_site_request";

fn invalid(pointer: &str, code: &str, message: &str) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    CommandError::Invalid(e)
}

/// `(version, data)` of one request, read inside `tx`.
async fn load(tx: &mut Tx, id: &str) -> Result<(i64, SiteRequest), CommandError> {
    let row: Option<(i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT version, data FROM {TABLE} WHERE id = ?"
    )))
    .bind(id)
    .fetch_optional(tx.conn())
    .await
    .map_err(anyhow::Error::from)?;
    let (version, data) = row.ok_or(CommandError::EntityNotFound)?;
    let data = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    Ok((version, data))
}

/// A new host job id: 32 lowercase hex digits (`valid_job_id`).
fn new_job_id(ctx: &Ctx) -> Result<String, CommandError> {
    let id: String = ctx.ids.new_id().chars().filter(|c| *c != '-').collect();
    if karb_fleet_proto::valid_job_id(&id) {
        Ok(id)
    } else {
        Err(CommandError::Other(anyhow::anyhow!(
            "the id source gave no 32-digit hex id"
        )))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RequestInput {
    /// `^[a-z][a-z0-9-]{2,30}$`; the address becomes `<site>.<zone>`.
    pub site: String,
    /// A pack installed on the host, e.g. `professional`.
    pub pack: String,
    /// A release installed on the host; none = the host's default.
    #[serde(default)]
    pub release: Option<String>,
    /// Single line, at most 100 characters.
    pub business_name: String,
    /// Single line, at most 100 characters.
    pub city: String,
    /// The owner's mobile: the setup link goes here.
    pub phone: String,
    /// The owner agreed to the terms and to being contacted. Must be true.
    pub consent: bool,
    /// Which host builds the site (a `[[control_room.hosts]]` id).
    pub host_id: String,
}

/// `fleet.site.request`: records a request in state `requested`. Refuses a
/// second request from the same phone number within 24 hours (unless the
/// caller may accept requests, i.e. the operator), a site name
/// already asked for, and a request without consent.
pub struct RequestSite {
    pub db: Db,
}

#[async_trait]
impl Command for RequestSite {
    const NAME: &'static str = "fleet.site.request";
    const DESCRIPTION: &'static str = "Record a request for a new site (name, pack, business name, city, owner's phone, consent); nothing is built until the founder accepts it.";
    const PERMISSION: &'static str = "fleet:request";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RequestInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RequestInput) -> Result<Value, CommandError> {
        if !input.consent {
            return Err(invalid(
                "/consent",
                "consent",
                "the owner's consent is required",
            ));
        }
        let data = json!({
            "site": input.site, "pack": input.pack, "release": input.release,
            "business_name": input.business_name, "city": input.city,
            "phone": input.phone, "consent": true, "host_id": input.host_id,
            "state": RequestState::Requested,
        });
        let mut tx = self.db.write(Self::NAME).await?;
        // Created first, so the phone is compared in its normalised form;
        // a refusal below rolls the row back with the transaction.
        let (id, _) = tx.create(ctx, SiteRequest::TYPE, data).await?;
        let (same_phone, same_site): (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT
               (SELECT COUNT(*) FROM {TABLE} o
                 WHERE o.id != n.id
                   AND json_extract(o.data, '$.phone') = json_extract(n.data, '$.phone')
                   AND julianday(o.created_at) > julianday(n.created_at) - 1),
               (SELECT COUNT(*) FROM {TABLE} o
                 WHERE o.id != n.id
                   AND json_extract(o.data, '$.site') = json_extract(n.data, '$.site')
                   AND json_extract(o.data, '$.state') != 'failed')
             FROM {TABLE} n WHERE n.id = ?"
        )))
        .bind(&id)
        .fetch_one(tx.conn())
        .await
        .map_err(anyhow::Error::from)?;
        // The throttle guards self-serve sign-up. Whoever may accept
        // requests (the operator) could build the site anyway, and uses
        // their own number for every demo (#373).
        if same_phone > 0 && !ctx.actor.can("fleet:accept") {
            return Err(invalid(
                "/phone",
                "throttle",
                "this number already asked for a site in the last 24 hours",
            ));
        }
        if same_site > 0 {
            return Err(invalid(
                "/site",
                "taken",
                "this site name is already asked for",
            ));
        }
        tx.commit().await?;
        Ok(json!({ "id": id }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IdInput {
    /// The site request's id.
    pub id: String,
}

#[derive(Debug, Serialize)]
pub struct JobOutput {
    pub id: String,
    pub job_id: String,
}

/// Moves `id` from one of `from` to `to` with a new job id. Already in
/// `to`: the same job id, nothing written (a double tap is one job).
async fn start_job(
    db: &Db,
    ctx: &Ctx,
    command: &str,
    id: &str,
    from: &[RequestState],
    to: RequestState,
) -> Result<JobOutput, CommandError> {
    let mut tx = db.write(command).await?;
    let (version, mut req) = load(&mut tx, id).await?;
    if req.state == to
        && let Some(job_id) = req.job_id.clone()
    {
        return Ok(JobOutput {
            id: id.to_owned(),
            job_id,
        });
    }
    if !from.contains(&req.state) {
        return Err(invalid(
            "/id",
            "state",
            "the request is not in a state this command acts on",
        ));
    }
    let job_id = new_job_id(ctx)?;
    req.state = to;
    req.job_id = Some(job_id.clone());
    req.failed_step = None;
    req.link_error = None;
    let data = serde_json::to_value(&req).map_err(anyhow::Error::from)?;
    tx.update(ctx, SiteRequest::TYPE, id, data, version).await?;
    tx.commit().await?;
    Ok(JobOutput {
        id: id.to_owned(),
        job_id,
    })
}

/// `fleet.site.accept`: the founder's yes. Gives the request its host job
/// id; the job follower posts it to the host. People only: an agent must
/// ask.
pub struct Accept {
    pub db: Db,
}

#[async_trait]
impl Command for Accept {
    const NAME: &'static str = "fleet.site.accept";
    const DESCRIPTION: &'static str = "Accept a site request: the control room then asks its host to build the site and texts the owner a one-time setup link.";
    const PERMISSION: &'static str = "fleet:accept";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<JobOutput, CommandError> {
        let from = [RequestState::Requested];
        start_job(
            &self.db,
            ctx,
            Self::NAME,
            &input.id,
            &from,
            RequestState::Accepted,
        )
        .await
    }
}

/// `fleet.site.suspend`: stop a built site and show its paused page. Data
/// is kept.
pub struct Suspend {
    pub db: Db,
}

#[async_trait]
impl Command for Suspend {
    const NAME: &'static str = "fleet.site.suspend";
    const DESCRIPTION: &'static str = "Suspend a site built from a request: the host stops it and serves a paused page; nothing is deleted.";
    const PERMISSION: &'static str = "fleet:lifecycle";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<JobOutput, CommandError> {
        let from = [RequestState::Ready, RequestState::LinkFailed];
        start_job(
            &self.db,
            ctx,
            Self::NAME,
            &input.id,
            &from,
            RequestState::Suspending,
        )
        .await
    }
}

/// `fleet.site.resume`: start a suspended site again.
pub struct Resume {
    pub db: Db,
}

#[async_trait]
impl Command for Resume {
    const NAME: &'static str = "fleet.site.resume";
    const DESCRIPTION: &'static str = "Resume a suspended site built from a request.";
    const PERMISSION: &'static str = "fleet:lifecycle";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<JobOutput, CommandError> {
        let from = [RequestState::Suspended];
        start_job(
            &self.db,
            ctx,
            Self::NAME,
            &input.id,
            &from,
            RequestState::Resuming,
        )
        .await
    }
}

/// New setup links one request may ask for in 24 hours. The host's job
/// runner holds the same limit on its side.
pub const RELINKS_PER_DAY: usize = 3;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelinkInput {
    /// The site request's id.
    pub id: String,
    /// A corrected mobile number for the owner; none keeps the one on file.
    #[serde(default)]
    pub phone: Option<String>,
}

/// `fleet.site.relink` (#355): the owner's setup link never arrived. Asks
/// the host for a new link, which the job follower texts to the owner; the
/// old link stops working. Only for a request that is `link_failed`, at
/// most [`RELINKS_PER_DAY`] times in 24 hours. The number can be corrected
/// here and nowhere else. A resend is not a reset: an owner who already set
/// a password gets no link and the request becomes `ready`.
pub struct Relink {
    pub db: Db,
}

#[async_trait]
impl Command for Relink {
    const NAME: &'static str = "fleet.site.relink";
    const DESCRIPTION: &'static str = "Send the owner of a built site a new one-time setup link when the first one never arrived, optionally to a corrected mobile number; at most three times a day.";
    const PERMISSION: &'static str = "fleet:lifecycle";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RelinkInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: RelinkInput) -> Result<JobOutput, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let (version, mut req) = load(&mut tx, &input.id).await?;
        // A double tap is one job.
        if req.state == RequestState::Relinking
            && let Some(job_id) = req.job_id.clone()
        {
            return Ok(JobOutput {
                id: input.id,
                job_id,
            });
        }
        if req.state != RequestState::LinkFailed {
            return Err(invalid(
                "/id",
                "state",
                "a new link is sent only when the first one did not arrive",
            ));
        }
        let now = ctx.clock.now().timestamp();
        req.relinked_at.retain(|t| *t > now - 86_400);
        if req.relinked_at.len() >= RELINKS_PER_DAY {
            return Err(invalid(
                "/id",
                "relink_limit",
                "this site was already sent three new links in the last 24 hours",
            ));
        }
        req.relinked_at.push(now);
        if let Some(phone) = input.phone {
            req.phone = phone;
        }
        let job_id = new_job_id(ctx)?;
        req.state = RequestState::Relinking;
        req.job_id = Some(job_id.clone());
        req.failed_step = None;
        req.link_error = None;
        req.link_sent = false;
        let data = serde_json::to_value(&req).map_err(anyhow::Error::from)?;
        tx.update(ctx, SiteRequest::TYPE, &input.id, data, version)
            .await?;
        tx.commit().await?;
        Ok(JobOutput {
            id: input.id,
            job_id,
        })
    }
}
