//! The site-request commands. Each one writes through the module's [`Db`]
//! in one transaction with its own event; none of them calls a host: the
//! control room's job follower does that, after the founder's accept.

use crate::{RequestState, SiteRequest};
use chrono::{DateTime, Duration};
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
    /// The landline the site shows (digits, `+`, `-`, spaces). Not `phone`.
    #[serde(default)]
    pub public_phone: Option<String>,
    /// The mobile the site shows, in the same form. Not `phone`.
    #[serde(default)]
    pub public_mobile: Option<String>,
    /// The address the site shows; one line, at most 200 characters.
    #[serde(default)]
    pub address: Option<String>,
    /// A link to a map service, `https://` only.
    #[serde(default)]
    pub map_link: Option<String>,
    /// The Instagram page: its name, `@name` or its address.
    #[serde(default)]
    pub instagram: Option<String>,
    /// Working hours in one line, at most 80 characters.
    #[serde(default)]
    pub hours: Option<String>,
    /// One line under the business name, at most 100 characters.
    #[serde(default)]
    pub tagline: Option<String>,
    /// One of the pack's looks, by id (`karb pack directions`); none = the
    /// pack as written.
    #[serde(default)]
    pub look: Option<String>,
    /// What the site is: `sample` (to show someone) or `client` (a real
    /// customer's). Unsaid counts as not a sample.
    #[serde(default)]
    pub purpose: Option<String>,
    /// Also fill the demo with the pack's made-up sample rows; only with
    /// `purpose` = `sample`.
    #[serde(default)]
    pub sample_data: bool,
    /// The business's own colours, `#RRGGBB`.
    #[serde(default)]
    pub primary_color: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
    /// The lead this request is made from; one lead makes one request.
    #[serde(default)]
    pub lead_id: Option<String>,
    /// The owner's own mobile: the setup link goes here. Never shown on
    /// the site.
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
    const DESCRIPTION: &'static str = "Record a request for a new site (name, pack, business name, city, owner's phone, consent; optionally the public phone, mobile, address, map link, Instagram, hours, tagline, one of the pack's looks, the business's two colours, whether it is a sample or a real customer's site, and, for a sample only, made-up data; optionally the lead it is made from, once per lead); nothing is built until the founder accepts it.";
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
        // A blank is the same as none; `default` is the pack as written.
        let given = |v: Option<String>| v.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
        let look = given(input.look).filter(|l| l != "default");
        let data = json!({
            "site": input.site, "pack": input.pack, "release": input.release,
            "business_name": input.business_name, "city": input.city,
            "public_phone": given(input.public_phone), "public_mobile": given(input.public_mobile),
            "address": given(input.address), "map_link": given(input.map_link),
            "instagram": given(input.instagram), "hours": given(input.hours),
            "tagline": given(input.tagline), "look": look,
            "purpose": given(input.purpose), "sample_data": input.sample_data,
            "primary_color": given(input.primary_color), "accent_color": given(input.accent_color),
            "lead_id": given(input.lead_id),
            "phone": input.phone, "consent": true, "host_id": input.host_id,
            "state": RequestState::Requested,
        });
        let mut tx = self.db.write(Self::NAME).await?;
        // Created first, so the phone is compared in its normalised form;
        // a refusal below rolls the row back with the transaction.
        let (id, _) = tx.create(ctx, SiteRequest::TYPE, data).await?;
        // A failed request no longer counts for its lead only when nothing
        // can send it again, so the lead is never left without a way forward.
        let retryable = RETRYABLE_STEPS
            .iter()
            .map(|s| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(",");
        let (same_phone, same_site, same_lead): (i64, i64, i64) =
            sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "SELECT
               (SELECT COUNT(*) FROM {TABLE} o
                 WHERE o.id != n.id
                   AND json_extract(o.data, '$.phone') = json_extract(n.data, '$.phone')
                   AND julianday(o.created_at) > julianday(n.created_at) - 1),
               (SELECT COUNT(*) FROM {TABLE} o
                 WHERE o.id != n.id
                   AND json_extract(o.data, '$.site') = json_extract(n.data, '$.site')
                   AND (json_extract(o.data, '$.state') != 'failed'
                        OR json_extract(o.data, '$.holds_name') = 1)),
               (SELECT COUNT(*) FROM {TABLE} o
                 WHERE o.id != n.id
                   AND json_extract(o.data, '$.lead_id') = json_extract(n.data, '$.lead_id')
                   AND (json_extract(o.data, '$.state') != 'failed'
                        OR json_extract(o.data, '$.holds_name') = 1
                        OR json_extract(o.data, '$.failed_step') IN ({retryable})))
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
        // Before the site name: a second press is about the lead.
        if same_lead > 0 {
            return Err(invalid(
                "/lead_id",
                "lead_used",
                "a request was already made from this message",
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
    // Only `fleet.site.retry` acts on a failed request.
    if req.state == RequestState::Failed {
        let step = req.failed_step.as_deref().unwrap_or_default();
        if !RETRYABLE_STEPS.contains(&step) {
            return Err(invalid(
                "/id",
                "ran",
                "this failure is not one that building again can put right",
            ));
        }
        // The name may have been asked for again since it failed.
        let others: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {TABLE}
             WHERE id != ?1 AND json_extract(data, '$.site') = ?2
               AND (json_extract(data, '$.state') != 'failed'
                    OR json_extract(data, '$.holds_name') = 1)"
        )))
        .bind(id)
        .bind(&req.site)
        .fetch_one(tx.conn())
        .await
        .map_err(anyhow::Error::from)?;
        if others > 0 {
            return Err(invalid(
                "/site",
                "taken",
                "this site name is already asked for",
            ));
        }
    }
    // Where the control room cannot know that the host ran the job, the number
    // is kept: a host that did get it takes the repeat as the same job, so a
    // site is never made twice. A job the host reported as failed is over, and
    // building again is a new one.
    let step = req.failed_step.as_deref().unwrap_or_default();
    let job_id = match req.job_id.clone() {
        Some(job_id) if req.state == RequestState::Failed && NEVER_RAN_STEPS.contains(&step) => {
            job_id
        }
        _ => new_job_id(ctx)?,
    };
    if to == RequestState::Accepted {
        req.job_step = None;
        req.waiting = None;
        req.link_sent = false;
        req.since = Some(ctx.clock.now().to_rfc3339());
    }
    req.state = to;
    req.job_id = Some(job_id.clone());
    req.failed_step = None;
    req.failed_reason = None;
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

/// The failed steps after which the host may still hold the job unfinished, or
/// never had it: it was too old, refused it, or is not listed. Trying again
/// sends the same job.
pub const NEVER_RAN_STEPS: &[&str] = &["host_old", "refused", "host", "host_later", STOPPED];

/// The step of a request a person stopped waiting for.
pub const STOPPED: &str = "stopped_waiting";

/// How long a host must have been silent before a person may stop waiting.
pub const STOP_AFTER: Duration = Duration::hours(1);

/// The failed steps `fleet.site.retry` takes: those above, and those where the
/// host's runner said the job stopped. It clears a half-built site of its own
/// before it builds again, and leaves any other holder of the name alone.
pub const RETRYABLE_STEPS: &[&str] = &[
    "host_old",
    "refused",
    "host",
    "host_later",
    STOPPED,
    "host_config",
    "preflight",
    "old_pack",
    "old_release",
    "allocated",
    "provisioned",
    "pack_applied",
    "owner_created",
    "ready",
];

/// `fleet.site.stop_waiting`: the way out of a build no host answers for.
/// The row stops being followed and keeps its name and its job number, so
/// sending it again asks the host about that same job. Nothing is deleted,
/// here or on the host. People only.
pub struct StopWaiting {
    pub db: Db,
}

#[async_trait]
impl Command for StopWaiting {
    const NAME: &'static str = "fleet.site.stop_waiting";
    const DESCRIPTION: &'static str = "Stop waiting for a host that has not answered about a build for an hour. The site name stays taken until the host has been asked again (fleet.site.retry); nothing is deleted.";
    const PERMISSION: &'static str = "fleet:accept";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<JobOutput, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let (version, mut req) = load(&mut tx, &input.id).await?;
        let silent = matches!(
            req.state,
            RequestState::Accepted | RequestState::Provisioning | RequestState::Connecting
        ) && req.waiting.is_some()
            && req
                .since
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .is_some_and(|since| ctx.clock.now().signed_duration_since(since) >= STOP_AFTER);
        let Some(job_id) = req.job_id.clone().filter(|_| silent) else {
            return Err(invalid(
                "/id",
                "state",
                "only work no host has answered about for an hour can be stopped",
            ));
        };
        if req.state == RequestState::Connecting {
            // A built site stays ready; whether it moved is not known.
            if req.domain.is_some() && req.wanted_domain == req.domain {
                req.domain_error = Some("redirect".to_owned());
                req.certificate = Some("failed".to_owned());
            } else {
                req.domain_error = Some(STOPPED.to_owned());
            }
            req.state = RequestState::Ready;
            req.wanted_domain = None;
        } else {
            req.state = RequestState::Failed;
            req.failed_step = Some(STOPPED.to_owned());
            req.failed_reason = None;
            req.holds_name = true;
        }
        req.waiting = None;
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

/// `fleet.site.retry`: send a failed request again, as it is. People only.
pub struct Retry {
    pub db: Db,
}

#[async_trait]
impl Command for Retry {
    const NAME: &'static str = "fleet.site.retry";
    const DESCRIPTION: &'static str = "Send a failed site request to its host again, unchanged; the host first clears a half-built site of that earlier job.";
    const PERMISSION: &'static str = "fleet:accept";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<JobOutput, CommandError> {
        let from = [RequestState::Failed];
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

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetHostInput {
    /// The site request's id.
    pub id: String,
    /// The business's own domain; none = back to `<site>.<zone>`.
    #[serde(default)]
    pub host: Option<String>,
}

/// `fleet.site.set_host`: give a built site the name it answers on. The
/// follower looks at the DNS records before it asks the host, and the record's
/// domain changes only when the host reports the job done.
pub struct SetHost {
    pub db: Db,
}

#[async_trait]
impl Command for SetHost {
    const NAME: &'static str = "fleet.site.set_host";
    const DESCRIPTION: &'static str = "Connect a built site to the business's own domain, or (with no host) take it back to its <name>.<zone> address. The old address is served beside a new domain until its certificate is there, then redirects to it.";
    const PERMISSION: &'static str = "fleet:lifecycle";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetHostInput;
    type Output = JobOutput;

    async fn execute(&self, ctx: &Ctx, input: SetHostInput) -> Result<JobOutput, CommandError> {
        let host = input
            .host
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| !h.is_empty());
        if let Some(h) = &host
            && !karb_fleet_proto::valid_host(h)
        {
            return Err(invalid(
                "/host",
                "host",
                "a domain name such as example.ir, without www or https://",
            ));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        if let Some(h) = &host
            && let Some(zone) = crate::demo::provision_zone(tx.conn()).await?
            && (*h == zone || h.ends_with(&format!(".{zone}")))
        {
            return Err(invalid(
                "/host",
                "own_zone",
                "this name is one of ours, not the business's own domain",
            ));
        }
        let (version, mut req) = load(&mut tx, &input.id).await?;
        if req.state == RequestState::Connecting
            && req.wanted_domain == host
            && let Some(job_id) = req.job_id.clone()
        {
            return Ok(JobOutput {
                id: input.id,
                job_id,
            });
        }
        if req.state != RequestState::Ready {
            return Err(invalid(
                "/id",
                "state",
                "only a ready site's domain can be changed",
            ));
        }
        // One domain at a time: a second one waits for the way back, so the
        // first address handed out never stops redirecting.
        match (&host, &req.domain) {
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "/host",
                    "has_domain",
                    "take the site back to its own address first",
                ));
            }
            // After a failure the host may have moved even though the record
            // has no domain: the way back is always open then.
            (None, None) if req.domain_error.is_none() => {
                return Err(invalid("/host", "no_domain", "the site has no domain"));
            }
            _ => {}
        }
        if let Some(h) = &host {
            let others: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {TABLE}
                 WHERE id != ?1 AND (json_extract(data, '$.domain') = ?2
                                     OR json_extract(data, '$.wanted_domain') = ?2)"
            )))
            .bind(&input.id)
            .bind(h)
            .fetch_one(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
            if others > 0 {
                return Err(invalid("/host", "taken", "another site has this domain"));
            }
        }
        let job_id = new_job_id(ctx)?;
        req.state = RequestState::Connecting;
        req.job_id = Some(job_id.clone());
        req.wanted_domain = host;
        req.domain_error = None;
        req.waiting = None;
        req.job_step = None;
        req.since = Some(ctx.clock.now().to_rfc3339());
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

#[derive(Debug, Serialize)]
pub struct Checked {
    pub id: String,
}

/// `fleet.site.check_certificate`: start counting again after the checks of a
/// domain's certificate stopped.
pub struct CheckCertificate {
    pub db: Db,
}

#[async_trait]
impl Command for CheckCertificate {
    const NAME: &'static str = "fleet.site.check_certificate";
    const DESCRIPTION: &'static str =
        "Check a connected domain's certificate again after the checks stopped.";
    const PERMISSION: &'static str = "fleet:lifecycle";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = IdInput;
    type Output = Checked;

    async fn execute(&self, ctx: &Ctx, input: IdInput) -> Result<Checked, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let (version, mut req) = load(&mut tx, &input.id).await?;
        if req.domain.is_none() || req.certificate.as_deref() != Some("failed") {
            return Err(invalid(
                "/id",
                "state",
                "there is no stopped check to start",
            ));
        }
        req.certificate = Some("waiting".to_owned());
        req.domain_error = None;
        req.certificate_tries = 0;
        req.certificate_checked = None;
        let data = serde_json::to_value(&req).map_err(anyhow::Error::from)?;
        tx.update(ctx, SiteRequest::TYPE, &input.id, data, version)
            .await?;
        tx.commit().await?;
        Ok(Checked { id: input.id })
    }
}
