//! The job follower: run by `fleet-poller` after each status round. For
//! every site request with a host job in flight it asks the host:
//!
//! - `accepted`: posts `/v1/provision` (the job id makes a repeat the same
//!   job), then the request is `provisioning`;
//! - `provisioning`, `suspending`, `resuming`, `relinking`: `GET /v1/job?id=`;
//!   a job the host does not know (404) is posted again, same id.
//!
//! A job has succeeded when its last step is the runner's final step for its
//! verb: `ready` for provision, `suspended` and `resumed` for the others
//! (`deploy/karb-job-runner`);
//! it has failed when the host names a failed step. The owner's one-time
//! setup token comes back once, with whichever answer first carries it: the
//! link `https://<site>.<zone>/admin/setup?token=…` goes out by SMS there and
//! then, straight through the sms capability and never through the outbox,
//! so the token is never written anywhere. A send that fails marks the
//! request `link_failed` for a person, with the reason as a code in
//! `link_error`. Nothing is retried on its own.
//!
//! `relinking` (#355) is the person's retry: `/v1/relink` has the site issue
//! a new link, which goes out the same way. It never ends in `failed`: the
//! site is built whatever happens to the link, so every failure goes back to
//! `link_failed` with its reason, and an owner who already signed in
//! (`owner_active`) makes the request `ready`.
//!
//! State changes go through `fleet_site_request.update` as the system actor
//! with exactly that permission and cause `fleet:job`, so each is in the
//! audit log. Errors are logged by kind; no body, phone or token is logged.

use super::settings::ControlRoomSettings;
use super::transport::{Transport, TransportError};
use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::capability::SmsSender;
use karb_core::config::FleetHost;
use karb_core::ctx::Ctx;
use karb_fleet_proto::{JobState, ProvisionRequest, SiteJobRequest};
use karb_module_fleet::{RequestRow, RequestState, active_requests};
use serde_json::json;

/// `event_log.cause` of every write the follower makes.
pub const JOB_CAUSE: &str = "fleet:job";
/// The step stored when the host refuses the request itself (422).
pub const REFUSED: &str = "refused";
/// The failed step the job runner writes for a relink when the owner has
/// already set a password (`deploy/karb-job-runner`).
pub const OWNER_ACTIVE: &str = "owner_active";
/// The step stored when the request names a host the config does not list.
pub const NO_HOST: &str = "host";

/// `provision_zone` is not set: a new site would have no address.
pub const BLOCKER_ZONE: &str = "zone";
/// No SMS provider is configured: the owner's setup link has no way out.
pub const BLOCKER_SMS: &str = "sms";

/// What keeps an accepted request from being sent to its host, in a fixed
/// order; empty when nothing does. The follower and `/v1/fleet/status` both
/// read it, so the dashboard says what the log says (#354).
pub fn provision_blockers(zone: Option<&str>, sms_ready: bool) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if zone.is_none() {
        missing.push(BLOCKER_ZONE);
    }
    if !sms_ready {
        missing.push(BLOCKER_SMS);
    }
    missing
}

/// One round over every request in flight. Errors are logged per request
/// and never stop the others.
pub async fn follow_jobs(
    state: &AppState,
    t: &dyn Transport,
    hosts: &[FleetHost],
    sms: &SmsSender,
) {
    let rows = match active_requests(&state.pool).await {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "fleet jobs: requests not read");
            return;
        }
    };
    if rows.is_empty() {
        return;
    }
    let zone = state
        .settings
        .get_typed::<ControlRoomSettings>()
        .await
        .ok()
        .and_then(|s| s.provision_zone);
    let f = Follower {
        state,
        t,
        sms,
        zone: zone.as_deref(),
    };
    for row in rows {
        let Some(host) = hosts.iter().find(|h| h.id == row.data.host_id) else {
            if row.data.state == RequestState::Relinking {
                f.link_failed(&row, "host").await;
            } else {
                f.fail(&row, NO_HOST).await;
            }
            continue;
        };
        f.one(&row, host).await;
    }
}

struct Follower<'a> {
    state: &'a AppState,
    t: &'a dyn Transport,
    sms: &'a SmsSender,
    zone: Option<&'a str>,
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
                tracing::warn!(request = %row.id, error = %e.kind(), "fleet jobs: job not read")
            }
        }
    }

    /// Posts the verb the request's state asks for.
    async fn post(&self, row: &RequestRow, host: &FleetHost, job_id: &str) {
        let r = &row.data;
        let (path, body) = match r.state {
            RequestState::Accepted | RequestState::Provisioning => {
                // No token is minted while the link would have nowhere to
                // point, or no way to reach the owner.
                let missing = provision_blockers(self.zone, self.sms.configured());
                if !missing.is_empty() {
                    tracing::warn!(
                        request = %row.id,
                        missing = %missing.join(","),
                        "fleet jobs: provision waits (zone: control_room.provision_zone; sms: an sms provider)"
                    );
                    return;
                }
                let req = ProvisionRequest {
                    job_id: job_id.to_owned(),
                    site: r.site.clone(),
                    pack: r.pack.clone(),
                    release: r.release.clone(),
                    business_name: r.business_name.clone(),
                    city: r.city.clone(),
                };
                ("/v1/provision", serde_json::to_vec(&req))
            }
            RequestState::Suspending | RequestState::Resuming | RequestState::Relinking => {
                if r.state == RequestState::Relinking {
                    // As for a provision: no token is minted that could not
                    // be sent. Here a person is waiting, so say why.
                    if self.zone.is_none() {
                        return self.link_failed(row, "no_zone").await;
                    }
                    if !self.sms.configured() {
                        return self.link_failed(row, "no_sms").await;
                    }
                }
                let req = SiteJobRequest {
                    job_id: job_id.to_owned(),
                    site: r.site.clone(),
                };
                let path = match r.state {
                    RequestState::Suspending => "/v1/suspend",
                    RequestState::Resuming => "/v1/resume",
                    _ => "/v1/relink",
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
                self.save(row, next).await;
            }
            Ok(_) => {}
            // The site stands; only the link did not go.
            Err(TransportError::Status(422)) if r.state == RequestState::Relinking => {
                self.link_failed(row, "refused").await
            }
            // A host whose agent has no relink verb, or does not allow it.
            Err(TransportError::Status(404)) if r.state == RequestState::Relinking => {
                self.link_failed(row, "unsupported").await
            }
            Err(TransportError::Status(422)) => self.fail(row, REFUSED).await,
            Err(e) => {
                tracing::warn!(request = %row.id, error = %e.kind(), "fleet jobs: post failed")
            }
        }
    }

    /// What the host says about the job.
    async fn apply(&self, row: &RequestRow, mut job: JobState) {
        let mut next = row.data.clone();
        if let Some(token) = job.setup_token.take() {
            match self.send_link(&next, &token).await {
                Ok(()) => {
                    next.link_sent = true;
                    next.link_error = None;
                }
                Err(kind) => {
                    tracing::warn!(request = %row.id, error = kind, "fleet jobs: setup link not sent");
                    next.state = RequestState::LinkFailed;
                    next.link_error = Some(kind.to_owned());
                    self.save(row, next).await;
                    return;
                }
            }
        }
        let relinking = row.data.state == RequestState::Relinking;
        if let Some(step) = job.failed_step {
            if !relinking {
                next.state = RequestState::Failed;
                next.failed_step = Some(step.chars().take(64).collect());
            } else if step == OWNER_ACTIVE {
                // The owner set a password with an earlier link: nothing to
                // send, and nothing wrong.
                next.state = RequestState::Ready;
                next.link_error = None;
            } else {
                next.state = RequestState::LinkFailed;
                next.link_error = Some(
                    if step == "preflight" {
                        "refused"
                    } else {
                        "host"
                    }
                    .to_owned(),
                );
            }
        } else if job.steps.last().map(String::as_str) == Some(done_step(row.data.state)) {
            let no_token = |next: &mut karb_module_fleet::SiteRequest| {
                next.link_error = Some("no_token".to_owned());
                RequestState::LinkFailed
            };
            next.state = match row.data.state {
                RequestState::Provisioning | RequestState::Relinking if next.link_sent => {
                    RequestState::Ready
                }
                // Built, but the owner has no way in: a person sends it.
                RequestState::Provisioning | RequestState::Relinking => no_token(&mut next),
                RequestState::Suspending => RequestState::Suspended,
                RequestState::Resuming => RequestState::Ready,
                other => other,
            };
        }
        if next != row.data {
            self.save(row, next).await;
        }
    }

    /// Texts the owner the link. The token lives only in this call.
    async fn send_link(
        &self,
        r: &karb_module_fleet::SiteRequest,
        token: &str,
    ) -> Result<(), &'static str> {
        let zone = self.zone.ok_or("no_zone")?;
        if !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
        {
            return Err("no_token");
        }
        let text = format!(
            "کاربافت: سایت «{}» ساخته شد. برای گذاشتن رمز ورود این پیوند را باز کنید (یک بار، تا ۷۲ ساعت):\nhttps://{}.{zone}/admin/setup?token={token}",
            r.business_name, r.site
        );
        // The error's kind only: a provider message could echo the text.
        self.sms
            .send(&r.phone, &text)
            .await
            .map(|_| ())
            .map_err(|e| match e {
                karb_core::capability::CapabilityError::InvalidRecipient => "invalid_recipient",
                karb_core::capability::CapabilityError::Quota => "quota",
                karb_core::capability::CapabilityError::Auth => "auth",
                _ => "unavailable",
            })
    }

    /// The site is built but its owner has no link; `code` says why.
    async fn link_failed(&self, row: &RequestRow, code: &str) {
        let mut next = row.data.clone();
        next.state = RequestState::LinkFailed;
        next.link_error = Some(code.to_owned());
        self.save(row, next).await;
    }

    async fn fail(&self, row: &RequestRow, step: &str) {
        let mut next = row.data.clone();
        next.state = RequestState::Failed;
        next.failed_step = Some(step.to_owned());
        self.save(row, next).await;
    }

    /// `fleet_site_request.update` as the system actor, cause `fleet:job`.
    async fn save(&self, row: &RequestRow, next: karb_module_fleet::SiteRequest) {
        let mut actor = Actor::system();
        actor.perms = vec!["fleet_site_request:write".to_owned()];
        let ctx = Ctx {
            lang: None,
            actor,
            clock: self.state.clock.clone(),
            ids: self.state.ids.clone(),
            cause: Some(JOB_CAUSE.to_owned()),
        };
        let data = match serde_json::to_value(&next) {
            Ok(v) => v,
            Err(_) => return,
        };
        let input = json!({"id": row.id, "data": data, "version": row.version});
        if let Err(e) = self
            .state
            .commands
            .run(&ctx, "fleet_site_request.update", input)
            .await
        {
            tracing::warn!(request = %row.id, error = %e.code(), "fleet jobs: state not saved");
        }
    }
}

/// The step the job runner writes last when a job of this kind succeeds.
fn done_step(state: RequestState) -> &'static str {
    match state {
        RequestState::Suspending => "suspended",
        RequestState::Resuming => "resumed",
        RequestState::Relinking => "link_issued",
        _ => "ready",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blockers_name_only_what_is_missing() {
        assert_eq!(provision_blockers(None, false), [BLOCKER_ZONE, BLOCKER_SMS]);
        assert_eq!(provision_blockers(None, true), [BLOCKER_ZONE]);
        assert_eq!(provision_blockers(Some("karbaft.ir"), false), [BLOCKER_SMS]);
        assert!(provision_blockers(Some("karbaft.ir"), true).is_empty());
    }
}
