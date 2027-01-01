//! `fleet.follow`: one look at the site requests with a host job. The program
//! decides when (after each status round, at once when a person accepts,
//! suspends or resumes, and every few seconds while a host is working); the
//! lock makes looks go one at a time, so one request is never sent twice at
//! the same moment. For a site request with a host job in flight it asks the
//! host:
//!
//! - `accepted`: posts `/v1/provision` (the job id makes a repeat the same
//!   job), then the request is `provisioning`;
//! - `provisioning`, `suspending`, `resuming`: `GET /v1/job?id=`; a job the
//!   host does not know (404) is posted again, same id.
//!
//! A job has succeeded when its last step is the runner's final step for its
//! verb: `ready` for provision, `suspended` and `resumed` for the others
//! (`deploy/karb-job-runner`);
//! it has failed when the host names a failed step. The owner's one-time
//! setup token comes back once, with whichever answer first carries it: the
//! link `https://<site>.<zone>/admin/setup?token=…` goes out by SMS there and
//! then, straight through the sms capability and never through the outbox,
//! so the token is never written anywhere. A send that fails marks the
//! request `link_failed` for a person. Nothing is retried on its own.
//!
//! Silence is not failure. A build no host has begun or ended in time stays in
//! flight, with `waiting` saying why: it keeps its name and is followed until
//! the host answers, since the host may still build it.
//!
//! State changes are updates of the record by the system actor with cause
//! `fleet:job`, so each is in the audit log. Errors are logged by kind; no
//! body, phone or token is logged.

use crate::settings::ControlRoomSettings;
use crate::status::provision_blockers;
use crate::store::{RequestRow, report_table};
use crate::{RequestState, Room, SiteRequest};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::{
    Autonomy, Caller, Command, CommandError, Ctx, Db, Entity, Find, Lane, Once, Read, Tx, Value,
    async_trait, json, to_db,
};
use karb_fleet_net::{FleetHost, Transport, TransportError, domain};
use karb_fleet_proto::{
    Capabilities, ClientDetails, JobState, ProvisionRequest, SetHostRequest, SiteJobRequest,
    StatusReport, clean_reason, valid_job_id,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// `event_log.cause` of every write the follower makes.
pub const JOB_CAUSE: &str = "fleet:job";
/// The step stored when the host refuses the request itself (422).
pub const REFUSED: &str = "refused";
/// The step stored when the request names a host the config does not list.
pub const NO_HOST: &str = "host";
/// The step stored when the host is too old for what the request carries:
/// it would build the site with the pack's sample details instead.
pub const HOST_OLD: &str = "host_old";
/// `waiting`: the host answers, but its runner has not taken the job in
/// [`QUEUED_LIMIT`].
pub const NO_ANSWER: &str = "no_answer";
/// `waiting`: the host has not been reached for that long.
pub const UNREACHABLE: &str = "unreachable";
/// `waiting`: the build began and has not ended in [`BUILD_LIMIT`].
pub const TOO_LONG: &str = "too_long";
/// How long a request waits for a host to begin, and to finish. A build takes
/// well under a minute; jobs run one at a time.
pub const QUEUED_LIMIT: Duration = Duration::minutes(5);
pub const BUILD_LIMIT: Duration = Duration::minutes(20);
/// The failed steps after which the host still has something under the name.
const LEFT_ON_HOST: &[&str] = &[
    "allocated",
    "provisioned",
    "pack_applied",
    "owner_created",
    "ready",
];
/// The first version of the `provision` verb that takes details and a look.
const PROVISION_WITH_DETAILS: u64 = 2;
/// The first that takes sample data and the business's colours.
const PROVISION_WITH_DEMO: u64 = 3;
/// The domain's records did not point to the host when the job was to go.
pub const DNS_NOT_READY: &str = "dns_not_ready";

/// Which requests a round takes up.
#[derive(Clone, Copy)]
pub enum Round<'a> {
    /// Every request in flight: the status poll's round, and the retry.
    All,
    /// One request a person has just accepted, suspended or resumed.
    Asked(&'a str),
    /// One request a host is working on, to show its steps as they arrive.
    Watch(&'a str),
}

impl Round<'_> {
    fn takes(self, row: &RequestRow) -> bool {
        use RequestState::{Accepted, Connecting, Provisioning, Resuming, Suspending};
        let state = row.data.state;
        match self {
            Round::All => true,
            Round::Asked(id) => {
                row.id == id && matches!(state, Accepted | Suspending | Resuming | Connecting)
            }
            // A silent one is asked about at the status poll's pace.
            Round::Watch(id) => {
                row.id == id
                    && (state == Accepted
                        || matches!(state, Provisioning | Suspending | Resuming | Connecting)
                            && row.data.waiting.is_none())
            }
        }
    }
}

/// Every request whose host job is in flight or whose domain's certificate is
/// still awaited, oldest change first. A row that does not parse (edited by
/// hand into a wrong shape) is skipped, never half-read.
async fn followed(read: &mut Read) -> Result<Vec<RequestRow>, CommandError> {
    let in_flight = [
        "accepted",
        "provisioning",
        "suspending",
        "resuming",
        "connecting",
    ];
    let mut finds = in_flight.map(|s| Find::all().eq("state", s)).to_vec();
    let awaited = Find::all().eq("state", "ready");
    finds.push(awaited.eq("certificate", "waiting"));
    let mut rows = Vec::new();
    for find in &finds {
        rows.extend(read.records().find(SiteRequest::TYPE, find).await?);
    }
    let key = |r: &Value| {
        let text = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
        (text("updated_at"), text("id"))
    };
    rows.sort_by_key(key);
    Ok(rows
        .into_iter()
        .filter_map(|mut row| {
            let (id, version) = (row["id"].as_str()?.to_owned(), row["version"].as_i64()?);
            let data = serde_json::from_value(row["data"].take())
                .inspect_err(|_| tracing::warn!(request = %id, "fleet jobs: request unreadable"))
                .ok()?;
            Some(RequestRow { id, version, data })
        })
        .collect())
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FollowInput {
    /// One request a person has just accepted, suspended or resumed, or
    /// whose job is being watched.
    #[serde(default)]
    pub request: Option<String>,
    /// The place of this look in the watch of that request; each that finds
    /// the host still working asks for the next.
    #[serde(default)]
    pub step: Option<u32>,
}

/// How long after a look the next one comes while a host is working.
pub(crate) const NEXT_STEP: Duration = Duration::seconds(5);

/// The looks one watch has, 20 minutes of them: each writes a job and its
/// event. The round every `poll_secs` goes on after it.
const MAX_LOOKS: u32 = 240;

/// Asks for look `n` of the watch of request `id`, `after` from now. The key
/// carries `n`: a look asks for the next while its own job still runs.
pub(crate) async fn watch(
    tx: &mut Tx,
    ctx: &Ctx,
    id: &str,
    n: u32,
    after: Duration,
) -> Result<(), CommandError> {
    let once = Once {
        key: &format!("follow:{id}:{n}"),
        command: Follow::NAME,
        input: &json!({"request": id, "step": n}),
        perms: &["fleet_site_request:write"],
        at: ctx.clock.now() + after,
        lane: Lane::Heavy,
        attempts: 1,
    };
    tx.at(ctx, once).await?;
    Ok(())
}

pub struct Follow {
    pub(crate) db: Db,
    pub(crate) room: Option<Room>,
    pub(crate) one_at_a_time: Arc<tokio::sync::Mutex<()>>,
}

#[async_trait]
impl Command for Follow {
    const NAME: &'static str = "fleet.follow";
    const DESCRIPTION: &'static str = "System only: look after the site requests with a host job.";
    const PERMISSION: &'static str = "fleet_site_request:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = Caller::JOBS;
    type Input = FollowInput;
    type Output = Value;

    /// `looked`: the requests this look read as its own, oldest change first.
    /// `reached` is false when they could not be read or a host could not be
    /// reached.
    async fn execute(&self, ctx: &Ctx, input: FollowInput) -> Result<Value, CommandError> {
        let round = match (&input.request, input.step) {
            (Some(id), Some(_)) => Round::Watch(id),
            (Some(id), None) => Round::Asked(id),
            (None, _) => Round::All,
        };
        let _turn = self.one_at_a_time.lock().await;
        let (looked, reached) = self.follow(ctx, round).await;
        if let (Some(id), Some(n)) = (&input.request, input.step)
            && reached
            && n < MAX_LOOKS
            && self.still_working(id).await?
        {
            let mut tx = self.db.write(Self::NAME).await?;
            watch(&mut tx, ctx, id, n + 1, NEXT_STEP).await?;
            tx.commit().await?;
        }
        Ok(json!({"looked": looked, "reached": reached}))
    }
}

impl Follow {
    /// Errors are logged per request and never stop the others. False when a
    /// host could not be reached.
    async fn follow(&self, ctx: &Ctx, round: Round<'_>) -> (Vec<String>, bool) {
        // No room, no watch: false asks for no next look.
        let Some(room) = self.room.as_ref() else {
            return (Vec::new(), false);
        };
        let Some(t) = room.transport.as_deref() else {
            return (Vec::new(), false);
        };
        let (mut rows, zone) = match self.to_follow().await {
            Ok(found) => found,
            Err(e) => {
                tracing::warn!(error = %e.code(), "fleet jobs: requests not read");
                return (Vec::new(), false);
            }
        };
        rows.retain(|row| round.takes(row));
        let looked = rows.iter().map(|row| row.id.clone()).collect();
        let f = Follower {
            db: &self.db,
            room,
            ctx,
            t,
            zone: zone.as_deref(),
            unreached: Default::default(),
        };
        for row in rows {
            // In the list for its certificate alone: no job to follow.
            if !row.data.state.in_flight() {
                f.certificate(&row).await;
                continue;
            }
            let Some(host) = room.hosts.iter().find(|h| h.id == row.data.host_id) else {
                f.fail(&row, NO_HOST).await;
                continue;
            };
            f.one(&row, host).await;
        }
        (looked, !f.unreached.load(Ordering::Relaxed))
    }

    /// Whether a host is still working on the request, has been heard of, and
    /// nothing of the control room's own holds its job back.
    async fn still_working(&self, id: &str) -> Result<bool, CommandError> {
        let (rows, zone) = self.to_follow().await?;
        let held = |state| match state {
            RequestState::Accepted => {
                !provision_blockers(zone.as_deref(), self.db.has("sms")).is_empty()
            }
            RequestState::Connecting => zone.is_none(),
            _ => false,
        };
        let mut watched = rows.iter().filter(|row| Round::Watch(id).takes(row));
        Ok(watched.any(|row| !held(row.data.state)))
    }

    async fn to_follow(&self) -> Result<(Vec<RequestRow>, Option<String>), CommandError> {
        let mut read = self.db.read().await?;
        let rows = followed(&mut read).await?;
        let settings = read.settings::<ControlRoomSettings>().await.ok();
        Ok((rows, settings.and_then(|s| s.provision_zone)))
    }
}

struct Follower<'a> {
    db: &'a Db,
    room: &'a Room,
    ctx: &'a Ctx,
    t: &'a dyn Transport,
    zone: Option<&'a str>,
    unreached: AtomicBool,
}

impl Follower<'_> {
    async fn one(&self, row: &RequestRow, host: &FleetHost) {
        let Some(job_id) = row.data.job_id.as_deref() else {
            tracing::warn!(request = %row.id, "fleet jobs: in flight without a job id");
            return;
        };
        if row.data.state == RequestState::Accepted {
            self.post(row, host, job_id).await;
            return;
        }
        match self.t.get(host, &format!("/v1/job?id={job_id}")).await {
            Ok(body) => match serde_json::from_slice::<JobState>(&body) {
                Ok(job) if job.job_id == job_id => self.apply(row, job).await,
                Ok(_) => tracing::warn!(request = %row.id, "fleet jobs: answer for another job"),
                Err(_) => tracing::warn!(request = %row.id, "fleet jobs: job answer unreadable"),
            },
            // The host lost or never took the job: post it again, same id.
            Err(TransportError::Status(404)) => self.post(row, host, job_id).await,
            Err(e) => {
                self.unreached.store(true, Ordering::Relaxed);
                tracing::warn!(request = %row.id, error = %e.kind(), "fleet jobs: job not read");
                self.note_unreached(row).await;
            }
        }
    }

    /// Posts the verb the request's state asks for.
    async fn post(&self, row: &RequestRow, host: &FleetHost, job_id: &str) {
        let r = &row.data;
        let (path, body) = match r.state {
            RequestState::Connecting => {
                let Some(zone) = self.zone else {
                    tracing::warn!(request = %row.id, "fleet jobs: a domain waits for control_room.provision_zone");
                    return;
                };
                // The proof is taken here, whatever the dashboard showed.
                // Not on the redirect pass: the certificate is there, and the
                // owner may have the CDN's cloud on again by now.
                if let Some(domain) = r.wanted_domain.as_deref().filter(|_| !redirect_pass(r)) {
                    let address = self.public_ipv4(&r.host_id).await;
                    let [a, b] = domain::names(domain);
                    let found = [self.t.resolve(&a).await, self.t.resolve(&b).await];
                    // No answer from DNS is not an answer about the name.
                    if found.iter().any(Option::is_none) {
                        return self.note_unreached(row).await;
                    }
                    if !domain::judge(domain, address, found).ready {
                        return self.fail(row, DNS_NOT_READY).await;
                    }
                }
                match self.verb_version(host, "set-host").await {
                    Some(0) => return self.fail(row, HOST_OLD).await,
                    Some(_) => {}
                    None => return,
                }
                let req = SetHostRequest {
                    job_id: job_id.to_owned(),
                    site: r.site.clone(),
                    host: r
                        .wanted_domain
                        .clone()
                        .unwrap_or_else(|| format!("{}.{zone}", r.site)),
                    redirect: redirect_pass(r),
                };
                ("/v1/set-host", serde_json::to_vec(&req))
            }
            RequestState::Accepted | RequestState::Provisioning => {
                // No token is minted while the link would have nowhere to
                // point, or no way to reach the owner.
                let missing = provision_blockers(self.zone, self.db.has("sms"));
                if !missing.is_empty() {
                    tracing::warn!(
                        request = %row.id,
                        missing = %missing.join(","),
                        "fleet jobs: provision waits (zone: control_room.provision_zone; sms: an sms provider)"
                    );
                    return;
                }
                // The newest thing the request carries decides.
                let needs =
                    if r.sample_data || r.primary_color.is_some() || r.accent_color.is_some() {
                        Some(PROVISION_WITH_DEMO)
                    } else if r.look.is_some() || r.details() != ClientDetails::default() {
                        Some(PROVISION_WITH_DETAILS)
                    } else {
                        None
                    };
                if let Some(needs) = needs {
                    match self.verb_version(host, "provision").await {
                        Some(v) if v >= needs => {}
                        Some(_) => return self.fail(row, HOST_OLD).await,
                        // Not read: asked again next round, like a failed post.
                        None => return self.note_unreached(row).await,
                    }
                }
                let req = ProvisionRequest {
                    job_id: job_id.to_owned(),
                    site: r.site.clone(),
                    pack: r.pack.clone(),
                    release: r.release.clone(),
                    business_name: r.business_name.clone(),
                    city: r.city.clone(),
                    details: r.details(),
                    look: r.look.clone(),
                    sample_data: r.sample_data,
                    primary_color: r.primary_color.clone(),
                    accent_color: r.accent_color.clone(),
                };
                ("/v1/provision", serde_json::to_vec(&req))
            }
            RequestState::Suspending | RequestState::Resuming => {
                let req = SiteJobRequest {
                    job_id: job_id.to_owned(),
                    site: r.site.clone(),
                };
                let path = if r.state == RequestState::Suspending {
                    "/v1/suspend"
                } else {
                    "/v1/resume"
                };
                (path, serde_json::to_vec(&req))
            }
            _ => return,
        };
        let Ok(body) = body else { return };
        match self.t.post(host, path, &body).await {
            Ok(_) if r.state == RequestState::Accepted => {
                let mut next = r.clone();
                next.state = RequestState::Provisioning;
                next.waiting = None;
                self.save(row, next).await;
            }
            Ok(_) => {}
            Err(TransportError::Status(422)) => self.fail(row, REFUSED).await,
            Err(e) => {
                self.unreached.store(true, Ordering::Relaxed);
                tracing::warn!(request = %row.id, error = %e.kind(), "fleet jobs: post failed");
                self.note_unreached(row).await;
            }
        }
    }

    /// The address a domain's records must point to, from the host's last
    /// report.
    async fn public_ipv4(&self, host_id: &str) -> Option<Ipv4Addr> {
        let mut read = self.db.read().await.ok()?;
        let row = read.row(&report_table(), host_id).await.ok()??;
        let report: StatusReport = serde_json::from_str(row["report_json"].as_str()?).ok()?;
        report.public_ipv4?.parse().ok()
    }

    /// The certificate of a connected domain, looked at now and then until it
    /// is there or the tries run out.
    async fn certificate(&self, row: &RequestRow) {
        let r = &row.data;
        let Some(domain) = r.domain.as_deref() else {
            return;
        };
        let now = self.ctx.clock.now();
        let due = r
            .certificate_checked
            .as_deref()
            .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
            .is_none_or(|at| {
                now.signed_duration_since(at)
                    .to_std()
                    .is_ok_and(|d| d >= domain::CERT_EVERY)
            });
        let Some(address) = self.public_ipv4(&r.host_id).await.filter(|_| due) else {
            return;
        };
        let mut next = r.clone();
        next.certificate_checked = Some(to_db(now));
        if self.t.https_answers(domain, address).await {
            next.certificate = Some("ok".to_owned());
            // Now the old address can be sent on: the same name once more.
            let id: String = self.ctx.ids.new_id().replace('-', "");
            if valid_job_id(&id) {
                next.state = RequestState::Connecting;
                next.job_id = Some(id);
                next.wanted_domain = next.domain.clone();
                next.domain_error = None;
                next.job_step = None;
                next.waiting = None;
                next.since = Some(to_db(now));
            }
        } else {
            next.certificate_tries += 1;
            if next.certificate_tries >= domain::CERT_TRIES {
                next.certificate = Some("failed".to_owned());
            }
        }
        let begun = next.state == RequestState::Connecting;
        self.save(row, next).await;
        if begun && let Err(e) = self.watch_from(&row.id).await {
            tracing::warn!(request = %row.id, error = %e.code(), "fleet jobs: watch not asked");
        }
    }

    async fn watch_from(&self, id: &str) -> Result<(), CommandError> {
        let mut tx = self.db.write(Follow::NAME).await?;
        watch(&mut tx, self.ctx, id, 1, NEXT_STEP).await?;
        tx.commit().await
    }

    /// The version of one of the host's verbs: 0 when it does not offer the
    /// verb, none when its capabilities cannot be read: the host then counts
    /// as unreached, so no watch goes on asking it.
    async fn verb_version(&self, host: &FleetHost, name: &str) -> Option<u64> {
        let body = match self.t.get(host, "/v1/capabilities").await {
            Ok(body) => body,
            Err(e) => {
                self.unreached.store(true, Ordering::Relaxed);
                tracing::warn!(host = %host.id, error = %e.kind(), "fleet jobs: capabilities not read");
                return None;
            }
        };
        let Ok(caps) = serde_json::from_slice::<Capabilities>(&body) else {
            self.unreached.store(true, Ordering::Relaxed);
            tracing::warn!(host = %host.id, "fleet jobs: capabilities unreadable");
            return None;
        };
        let verb = caps.verbs.iter().find(|v| v.name == name);
        Some(verb.map_or(0, |v| u64::from(v.version)))
    }

    /// What the host says about the job.
    async fn apply(&self, row: &RequestRow, mut job: JobState) {
        let mut next = row.data.clone();
        if let Some(token) = job.setup_token.take() {
            match self.send_link(&next, &token).await {
                Ok(()) => next.link_sent = true,
                Err(kind) => {
                    tracing::warn!(request = %row.id, error = %kind, "fleet jobs: setup link not sent");
                    next.state = RequestState::LinkFailed;
                    next.waiting = None;
                    self.save(row, next).await;
                    return;
                }
            }
        }
        if row.data.state == RequestState::Provisioning {
            next.job_step = job.steps.last().map(|s| s.chars().take(64).collect());
        }
        if row.data.state == RequestState::Connecting {
            if let Some(step) = job.failed_step {
                domain_failed(&mut next, &step);
            } else if job.steps.last().map(String::as_str) == Some(done_step(row.data.state)) {
                domain_done(&mut next);
            } else {
                let now = self.ctx.clock.now();
                next.since.get_or_insert_with(|| to_db(now));
                next.waiting = overdue(&next, now).map(str::to_owned);
            }
        } else if let Some(step) = job.failed_step {
            next.state = RequestState::Failed;
            // The agent is another machine: cleaned again here.
            next.failed_reason = job.failed_reason.as_deref().and_then(clean_reason);
            next.failed_step = Some(match row.data.state {
                // A suspend or resume that failed is named after itself: it
                // is not a build to try again.
                s @ (RequestState::Suspending | RequestState::Resuming) => done_step(s).to_owned(),
                _ => step.chars().take(64).collect(),
            });
            // Never taken back here: a later refusal does not empty the host.
            next.holds_name |= row.data.state == RequestState::Provisioning
                && LEFT_ON_HOST.contains(&step.as_str());
        } else if job.steps.last().map(String::as_str) == Some(done_step(row.data.state)) {
            next.state = match row.data.state {
                RequestState::Provisioning if next.link_sent => RequestState::Ready,
                // Built, but the owner has no way in: a person sends it.
                RequestState::Provisioning => RequestState::LinkFailed,
                RequestState::Suspending => RequestState::Suspended,
                RequestState::Resuming => RequestState::Ready,
                other => other,
            };
        } else if row.data.state == RequestState::Provisioning {
            let now = self.ctx.clock.now();
            next.since.get_or_insert_with(|| to_db(now));
            next.waiting = overdue(&next, now).map(str::to_owned);
        }
        if !matches!(
            next.state,
            RequestState::Provisioning | RequestState::Connecting
        ) {
            next.waiting = None;
        }
        if next != row.data {
            self.save(row, next).await;
        }
    }

    /// Texts the owner the link. The token lives only in this call.
    async fn send_link(&self, r: &SiteRequest, token: &str) -> Result<(), String> {
        let zone = self.zone.ok_or("no zone")?;
        if !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
        {
            return Err("token unusable".to_owned());
        }
        let text = format!(
            "{}: سایت «{}» ساخته شد. برای گذاشتن رمز ورود این پیوند را باز کنید (یک بار، تا ۷۲ ساعت):\nhttps://{}.{zone}/admin/setup?token={token}",
            (self.room.sender)(),
            r.business_name,
            r.site
        );
        // The door says the kind of failure and nothing that was sent.
        let sms = self.db.sms().map_err(|e| e.to_string())?;
        let sent = sms.send_now(&r.phone, &text, None).await;
        sent.map_err(|e| e.to_string())
    }

    /// A build whose host cannot be asked waits like a silent one.
    async fn note_unreached(&self, row: &RequestRow) {
        let waiting = matches!(
            row.data.state,
            RequestState::Accepted | RequestState::Provisioning | RequestState::Connecting
        );
        let Some(step) = overdue(&row.data, self.ctx.clock.now()).filter(|_| waiting) else {
            return;
        };
        let mut next = row.data.clone();
        next.waiting = Some(if step == NO_ANSWER { UNREACHABLE } else { step }.to_owned());
        if next != row.data {
            self.save(row, next).await;
        }
    }

    /// A failure of the control room's own making. Once a host had taken a
    /// job for this site the step says so (`…_later`), and the request is
    /// not offered for retry: something may exist there.
    async fn fail(&self, row: &RequestRow, step: &str) {
        let mut next = row.data.clone();
        // A change of name that failed leaves a built site as it was.
        if row.data.state == RequestState::Connecting {
            domain_failed(&mut next, step);
            return self.save(row, next).await;
        }
        next.state = RequestState::Failed;
        next.waiting = None;
        next.failed_reason = None;
        // The host is gone from the config with the job: something may be
        // there under the name.
        next.holds_name |= step == NO_HOST && row.data.state != RequestState::Accepted;
        next.failed_step = Some(match row.data.state {
            RequestState::Accepted => step.to_owned(),
            // A suspend or resume is named after itself, as in `apply`: it
            // is not a build to send again.
            s @ (RequestState::Suspending | RequestState::Resuming) => done_step(s).to_owned(),
            _ => format!("{step}_later"),
        });
        self.save(row, next).await;
    }

    /// The record's update, as the system actor with cause `fleet:job`.
    async fn save(&self, row: &RequestRow, next: SiteRequest) {
        if let Err(e) = self.store(row, next).await {
            tracing::warn!(request = %row.id, error = %e.code(), "fleet jobs: state not saved");
        }
    }

    async fn store(&self, row: &RequestRow, next: SiteRequest) -> Result<(), CommandError> {
        let Ok(data) = serde_json::to_value(&next) else {
            return Ok(());
        };
        let ctx = Ctx {
            cause: Some(JOB_CAUSE.to_owned()),
            ..self.ctx.clone()
        };
        let mut tx = self.db.write(Follow::NAME).await?;
        tx.update(&ctx, SiteRequest::TYPE, &row.id, data, row.version)
            .await?;
        tx.commit().await
    }
}

/// Why a request has waited long enough, if it has. None without `since` (a
/// request from before it was kept).
fn overdue(r: &SiteRequest, now: DateTime<Utc>) -> Option<&'static str> {
    let since = DateTime::parse_from_rfc3339(r.since.as_deref()?).ok()?;
    let waited = now.signed_duration_since(since);
    match r.job_step.as_deref() {
        None | Some("queued") => (waited > QUEUED_LIMIT).then_some(NO_ANSWER),
        Some(_) => (waited > BUILD_LIMIT).then_some(TOO_LONG),
    }
}

/// The second job of a connect: the name the site already has, asked again so
/// that the old address is sent to it.
fn redirect_pass(r: &SiteRequest) -> bool {
    r.domain.is_some() && r.wanted_domain == r.domain
}

fn domain_failed(next: &mut SiteRequest, step: &str) {
    if redirect_pass(next) {
        // The domain works and both addresses answer: only the redirect is
        // missing, and checking the certificate again asks for it again.
        next.domain_error = Some("redirect".to_owned());
        next.certificate = Some("failed".to_owned());
    } else {
        next.domain_error = Some(step.chars().take(64).collect());
    }
    next.state = RequestState::Ready;
    next.wanted_domain = None;
    next.waiting = None;
}

fn domain_done(next: &mut SiteRequest) {
    next.state = RequestState::Ready;
    next.waiting = None;
    if redirect_pass(next) {
        next.wanted_domain = None;
        return;
    }
    next.domain = next.wanted_domain.take();
    next.certificate = next.domain.is_some().then(|| "waiting".to_owned());
    next.certificate_tries = 0;
    next.certificate_checked = None;
}

/// The step the job runner writes last when a job of this kind succeeds.
fn done_step(state: RequestState) -> &'static str {
    match state {
        RequestState::Suspending => "suspended",
        RequestState::Resuming => "resumed",
        RequestState::Connecting => "connected",
        _ => "ready",
    }
}
