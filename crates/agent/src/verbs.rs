//! The v1 verb registry and its handlers. `ping`, `status`, `capabilities`
//! and `job` are reads; `provision`, `suspend` and `resume` are lifecycle
//! verbs that only write a job file into the spool (see `spool`).

use crate::spool::{JobRequest, SpoolError};
use crate::{AGENT_VERSION, AgentState};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{RawQuery, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDateTime, SecondsFormat};
use karb_fleet_proto::{
    Capabilities, JobAccepted, OffsiteStatus, PROTOCOL, Pong, ProvisionRequest, SetHostRequest,
    SideEffect, SiteCare, SiteJobRequest, SiteStatus, StatusReport, VerbInfo,
};
use serde::Deserialize;
use std::path::Path;

pub struct Verb {
    pub name: &'static str,
    pub version: u32,
    pub class: SideEffect,
    pub method: Method,
    pub path: &'static str,
}

pub const VERBS: &[Verb] = &[
    Verb {
        name: "ping",
        version: 1,
        class: SideEffect::Read,
        method: Method::GET,
        path: "/v1/ping",
    },
    Verb {
        name: "status",
        version: 1,
        class: SideEffect::Read,
        method: Method::GET,
        path: "/v1/status",
    },
    Verb {
        name: "capabilities",
        version: 1,
        class: SideEffect::Read,
        method: Method::GET,
        path: "/v1/capabilities",
    },
    Verb {
        name: "provision",
        // 2: the request may carry the client's details and a look (RFC §10.9).
        // 3: and sample data and the business's two colours.
        version: 3,
        class: SideEffect::Lifecycle,
        method: Method::POST,
        path: "/v1/provision",
    },
    Verb {
        name: "suspend",
        version: 1,
        class: SideEffect::Lifecycle,
        method: Method::POST,
        path: "/v1/suspend",
    },
    Verb {
        name: "resume",
        version: 1,
        class: SideEffect::Lifecycle,
        method: Method::POST,
        path: "/v1/resume",
    },
    Verb {
        name: "relink",
        version: 1,
        class: SideEffect::Lifecycle,
        method: Method::POST,
        path: "/v1/relink",
    },
    Verb {
        name: "set-host",
        version: 1,
        class: SideEffect::Lifecycle,
        method: Method::POST,
        path: "/v1/set-host",
    },
    Verb {
        name: "job",
        version: 1,
        class: SideEffect::Read,
        method: Method::GET,
        path: "/v1/job",
    },
];

/// Transports this build serves. The agent speaks plain HTTP; the tunnel
/// (WireGuard) lives outside the agent (spec §8).
pub const TRANSPORTS: &[&str] = &["http"];

pub fn find(name: &str) -> Option<&'static Verb> {
    VERBS.iter().find(|v| v.name == name)
}

/// Unknown and disallowed verbs get the same bare 404.
pub async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

pub async fn ping(State(st): State<AgentState>) -> Json<Pong> {
    Json(Pong {
        host_id: st.cfg.host_id.clone(),
        agent_version: AGENT_VERSION.to_string(),
    })
}

pub async fn capabilities(State(st): State<AgentState>) -> Json<Capabilities> {
    let verbs = VERBS
        .iter()
        .filter(|v| st.cfg.allowed_verbs.iter().any(|a| a == v.name))
        .map(|v| VerbInfo {
            name: v.name.to_string(),
            version: v.version,
            class: v.class,
        })
        .collect();
    Json(Capabilities {
        protocol: PROTOCOL.to_string(),
        agent_version: AGENT_VERSION.to_string(),
        host_id: st.cfg.host_id.clone(),
        verbs,
        transports: TRANSPORTS.iter().map(|t| t.to_string()).collect(),
    })
}

/// One site as `karb-ctl status --json` prints it. Unknown fields are ignored.
#[derive(Deserialize)]
pub(crate) struct CtlSite {
    site: String,
    domain: String,
    unit: String,
    version: Option<String>,
    ready: bool,
    newest_backup: Option<String>,
    #[serde(default)]
    care: Option<CtlCare>,
    /// Read leniently: a shape this agent does not know costs the site its
    /// usage, not the host its status.
    #[serde(default)]
    usage: Option<serde_json::Value>,
}

/// The `care` object, as the host writes it: a backup is named by its file.
#[derive(Deserialize)]
struct CtlCare {
    #[serde(default)]
    oldest_backup: Option<String>,
    #[serde(flatten)]
    numbers: SiteCare,
}

#[derive(Deserialize)]
struct OffsiteFile {
    sent_at: String,
    sites: Vec<OffsiteSite>,
}

#[derive(Deserialize)]
struct OffsiteSite {
    site: String,
}

/// 502 for any failure of the ops path. Never carries the cause: the
/// wrapper's output stays on the host.
fn ops_failed() -> Response {
    let body = serde_json::json!({
        "type": "urn:karb:agent:ops_failed",
        "title": "host operations failed",
        "status": 502,
    });
    (
        StatusCode::BAD_GATEWAY,
        [(header::CONTENT_TYPE, "application/problem+json")],
        body.to_string(),
    )
        .into_response()
}

/// A problem+json answer with no detail beyond its type.
fn problem(status: StatusCode, kind: &str, title: &str) -> Response {
    let body = serde_json::json!({
        "type": format!("urn:karb:agent:{kind}"),
        "title": title,
        "status": status.as_u16(),
    });
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        body.to_string(),
    )
        .into_response()
}

/// `Invalid` 422, `Full` 503, `Io` 502. The cause (a path, an errno) is
/// logged by kind only and never sent.
fn spool_failed(verb: &str, e: SpoolError) -> Response {
    match e {
        SpoolError::Invalid => problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid",
            "invalid request",
        ),
        SpoolError::Full => {
            tracing::warn!(verb, outcome = "spool_full", "job refused: spool full");
            problem(StatusCode::SERVICE_UNAVAILABLE, "spool_full", "host busy")
        }
        SpoolError::Io(kind) => {
            tracing::warn!(verb, kind = ?kind, outcome = "spool_failed", "spool i/o failed");
            problem(
                StatusCode::BAD_GATEWAY,
                "spool_failed",
                "host operations failed",
            )
        }
    }
}

/// A lifecycle verb's body, read by the framework into its type. A body
/// that is not that type is the same 422 as a field the spool refuses.
type Body<T> = Result<Json<T>, JsonRejection>;

/// A parsed lifecycle request, owned so it can cross to the blocking pool.
enum Job {
    // Boxed: a provision request carries the client's details and a look
    // (#831) and is far larger than the other one.
    Provision(Box<ProvisionRequest>),
    Site(SiteJobRequest),
    Host(SetHostRequest),
}

/// Run a spool submit off the async runtime and answer `202 {job_id}`.
async fn submit(st: AgentState, verb: &'static str, job: Result<Job, JsonRejection>) -> Response {
    let Ok(job) = job else {
        return spool_failed(verb, SpoolError::Invalid);
    };
    let spool = st.spool.clone();
    let res = tokio::task::spawn_blocking(move || match &job {
        Job::Provision(req) => spool.submit(verb, JobRequest::Provision(req)),
        Job::Site(req) => spool.submit(verb, JobRequest::Site(req)),
        Job::Host(req) => spool.submit(verb, JobRequest::Host(req)),
    })
    .await
    .unwrap_or(Err(SpoolError::Io(std::io::ErrorKind::Other)));
    match res {
        Ok(job_id) => {
            // Never the business name or city: the job id is enough to trace.
            tracing::info!(verb, job_id = %job_id, outcome = "queued", "job accepted");
            (StatusCode::ACCEPTED, Json(JobAccepted { job_id })).into_response()
        }
        Err(e) => spool_failed(verb, e),
    }
}

pub async fn provision(State(st): State<AgentState>, body: Body<ProvisionRequest>) -> Response {
    submit(
        st,
        "provision",
        body.map(|Json(r)| Job::Provision(Box::new(r))),
    )
    .await
}

pub async fn suspend(State(st): State<AgentState>, body: Body<SiteJobRequest>) -> Response {
    submit(st, "suspend", body.map(|Json(r)| Job::Site(r))).await
}

pub async fn resume(State(st): State<AgentState>, body: Body<SiteJobRequest>) -> Response {
    submit(st, "resume", body.map(|Json(r)| Job::Site(r))).await
}

/// A new setup link for the owner of a site (#355). The job's token comes
/// back once through `job`, as after a provision.
pub async fn relink(State(st): State<AgentState>, body: Body<SiteJobRequest>) -> Response {
    submit(st, "relink", body.map(|Json(r)| Job::Site(r))).await
}

/// Give a site the name it answers on (the owner's domain, or back).
pub async fn set_host(State(st): State<AgentState>, body: Body<SetHostRequest>) -> Response {
    submit(st, "set-host", body.map(|Json(r)| Job::Host(r))).await
}

/// `GET /v1/job?id=<job id>`. Unknown id: bare 404. The setup token, when
/// present, is in this answer once and never logged.
pub async fn job(State(st): State<AgentState>, RawQuery(query): RawQuery) -> Response {
    let id = query
        .as_deref()
        .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("id=")))
        .unwrap_or("")
        .to_string();
    let spool = st.spool.clone();
    let res = tokio::task::spawn_blocking(move || spool.read(&id))
        .await
        .unwrap_or(Err(SpoolError::Io(std::io::ErrorKind::Other)));
    match res {
        Ok(Some(state)) => Json(state).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => spool_failed("job", e),
    }
}

pub async fn status(State(st): State<AgentState>) -> Response {
    match build_status(&st).await {
        Some(report) => Json(report).into_response(),
        None => ops_failed(),
    }
}

/// The status report, or `None` when the ops path failed (already logged by kind).
pub(crate) async fn build_status(st: &AgentState) -> Option<StatusReport> {
    let raw = match st.ops.status_json().await {
        Ok(raw) => raw,
        Err(e) => {
            tracing::warn!(error = %e, outcome = "ops_failed", "status: ops call failed");
            return None;
        }
    };
    let ctl: Vec<CtlSite> = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(_) => {
            tracing::warn!(
                outcome = "ops_failed",
                "status: ops output is not the expected JSON"
            );
            return None;
        }
    };
    let sites = ctl
        .into_iter()
        .map(|s| SiteStatus {
            newest_backup_at: s.newest_backup.as_deref().and_then(backup_time),
            site: s.site,
            domain: s.domain,
            unit: s.unit,
            version: s.version,
            ready: s.ready,
            care: s.care.map(|c| SiteCare {
                oldest_backup_at: c.oldest_backup.as_deref().and_then(backup_time),
                ..c.numbers
            }),
            usage: s.usage.and_then(|v| serde_json::from_value(v).ok()),
        })
        .collect();
    let offsite = match &st.cfg.offsite_status {
        Some(p) => read_offsite(p).await,
        None => None,
    };
    let disk_free_bytes = match disk_free_bytes(&st.cfg.disk_path) {
        Ok(n) => Some(n),
        Err(e) => {
            tracing::warn!(error = %e, "status: cannot read free disk space");
            None
        }
    };
    let now = (st.clock)();
    let generated_at = DateTime::from_timestamp(now, 0)
        .map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true))
        .unwrap_or_default();
    Some(StatusReport {
        protocol: PROTOCOL.to_string(),
        agent_version: AGENT_VERSION.to_string(),
        host_id: st.cfg.host_id.clone(),
        generated_at,
        disk_free_bytes,
        disk_total_bytes: disk_total_bytes(&st.cfg.disk_path).ok(),
        public_ipv4: st.cfg.public_ipv4.map(|a| a.to_string()),
        sites,
        offsite,
    })
}

/// `karb-20261211T033000Z.db` → `2026-12-11T03:30:00Z`; anything else → None.
pub fn backup_time(file: &str) -> Option<String> {
    let stamp = file.strip_prefix("karb-")?.strip_suffix(".db")?;
    let t = NaiveDateTime::parse_from_str(stamp, "%Y%m%dT%H%M%SZ").ok()?;
    Some(t.and_utc().to_rfc3339_opts(SecondsFormat::Secs, true))
}

/// What reading the offsite status file came to.
#[derive(Debug, PartialEq)]
pub(crate) enum OffsiteRead {
    /// No file yet (no offsite run has finished): not worth a log line.
    Absent,
    /// The file exists but cannot be read (e.g. permission denied).
    Unreadable(std::io::ErrorKind),
    /// The file was read but is not the expected JSON.
    Malformed,
    Ok(OffsiteStatus),
}

/// Classify the result of reading the offsite status file. Pure, so the
/// absent / unreadable / malformed split is unit-testable.
pub(crate) fn classify_offsite(read: std::io::Result<Vec<u8>>) -> OffsiteRead {
    let bytes = match read {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return OffsiteRead::Absent,
        Err(e) => return OffsiteRead::Unreadable(e.kind()),
    };
    match serde_json::from_slice::<OffsiteFile>(&bytes) {
        Ok(f) => OffsiteRead::Ok(OffsiteStatus {
            sent_at: f.sent_at,
            sites: f.sites.into_iter().map(|s| s.site).collect(),
        }),
        Err(_) => OffsiteRead::Malformed,
    }
}

/// The offsite status file, if present and well formed. An unreadable or
/// malformed file is logged by kind only (never its contents); the report
/// carries `None` either way.
async fn read_offsite(path: &Path) -> Option<OffsiteStatus> {
    match classify_offsite(tokio::fs::read(path).await) {
        OffsiteRead::Ok(s) => Some(s),
        OffsiteRead::Absent => None,
        OffsiteRead::Unreadable(kind) => {
            tracing::warn!(
                kind = ?kind,
                outcome = "offsite_unreadable",
                "status: cannot read the offsite status file"
            );
            None
        }
        OffsiteRead::Malformed => {
            tracing::warn!(
                outcome = "offsite_malformed",
                "status: the offsite status file is not the expected JSON"
            );
            None
        }
    }
}

/// Bytes available to unprivileged users on the filesystem holding `path`.
pub fn disk_free_bytes(path: &Path) -> std::io::Result<u64> {
    let s = filesystem(path)?;
    // The field widths differ by platform (u32 on macOS, u64 on Linux).
    #[allow(clippy::unnecessary_cast)]
    let bytes = (s.f_bavail as u64).saturating_mul(s.f_frsize as u64);
    Ok(bytes)
}

/// The size of the filesystem holding `path`.
pub fn disk_total_bytes(path: &Path) -> std::io::Result<u64> {
    let s = filesystem(path)?;
    #[allow(clippy::unnecessary_cast)]
    let bytes = (s.f_blocks as u64).saturating_mul(s.f_frsize as u64);
    Ok(bytes)
}

fn filesystem(path: &Path) -> std::io::Result<libc::statvfs> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    let mut buf = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `c` is a NUL-terminated string that outlives the call, and
    // `buf` is writable memory of exactly the type statvfs fills.
    let rc = unsafe { libc::statvfs(c.as_ptr(), buf.as_mut_ptr()) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: statvfs returned 0, so it has filled the (already zeroed) struct.
    Ok(unsafe { buf.assume_init() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_time_maps_the_karb_ctl_name() {
        assert_eq!(
            backup_time("karb-20261211T033000Z.db").as_deref(),
            Some("2026-12-11T03:30:00Z")
        );
        assert_eq!(backup_time("karb-2026.db"), None);
        assert_eq!(backup_time("other-20261211T033000Z.db"), None);
        assert_eq!(backup_time("karb-20261311T033000Z.db"), None);
    }

    #[test]
    fn offsite_read_is_classified() {
        use std::io::{Error, ErrorKind};
        assert_eq!(
            classify_offsite(Err(Error::from(ErrorKind::NotFound))),
            OffsiteRead::Absent
        );
        assert_eq!(
            classify_offsite(Err(Error::from(ErrorKind::PermissionDenied))),
            OffsiteRead::Unreadable(ErrorKind::PermissionDenied)
        );
        assert_eq!(
            classify_offsite(Ok(b"{not json".to_vec())),
            OffsiteRead::Malformed
        );
        assert_eq!(
            classify_offsite(Ok(br#"{"sent_at":"t"}"#.to_vec())),
            OffsiteRead::Malformed
        );
        assert_eq!(
            classify_offsite(Ok(
                br#"{"sent_at":"t","sites":[{"site":"a","file":"x","sha256":"y"}]}"#.to_vec()
            )),
            OffsiteRead::Ok(OffsiteStatus {
                sent_at: "t".into(),
                sites: vec!["a".into()],
            })
        );
    }

    #[test]
    fn transports_are_http() {
        assert_eq!(TRANSPORTS, &["http"]);
    }

    #[test]
    fn disk_free_reads_root() {
        assert!(disk_free_bytes(Path::new("/")).unwrap() > 0);
        assert!(disk_free_bytes(Path::new("/nonexistent/karb")).is_err());
    }

    #[test]
    fn registry_paths_are_v1_and_unique() {
        let mut names: Vec<_> = VERBS.iter().map(|v| v.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), VERBS.len());
        assert!(VERBS.iter().all(|v| v.path.starts_with("/v1/")));
    }

    #[test]
    fn registry_has_lifecycle_verbs() {
        let class = |n: &str| find(n).map(|v| (v.class, v.method.clone(), v.path));
        for read in ["ping", "status", "capabilities"] {
            assert_eq!(class(read).unwrap().0, SideEffect::Read, "{read}");
        }
        assert_eq!(
            class("job"),
            Some((SideEffect::Read, Method::GET, "/v1/job"))
        );
        for (name, path) in [
            ("provision", "/v1/provision"),
            ("suspend", "/v1/suspend"),
            ("resume", "/v1/resume"),
            ("relink", "/v1/relink"),
        ] {
            assert_eq!(
                class(name),
                Some((SideEffect::Lifecycle, Method::POST, path)),
                "{name}"
            );
        }
        // Every write goes through POST; every read through GET.
        for v in VERBS {
            let want = match v.class {
                SideEffect::Read => Method::GET,
                SideEffect::Lifecycle => Method::POST,
            };
            assert_eq!(v.method, want, "{}", v.name);
        }
    }
}
