use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusReport {
    pub protocol: String,
    pub agent_version: String,
    pub host_id: String,
    pub generated_at: String,
    /// Free bytes on the data filesystem; `None` when it could not be read
    /// (a real 0 means a full disk).
    #[serde(default)]
    pub disk_free_bytes: Option<u64>,
    pub sites: Vec<SiteStatus>,
    pub offsite: Option<OffsiteStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteStatus {
    pub site: String,
    pub domain: String,
    pub unit: String,
    pub version: Option<String>,
    pub ready: bool,
    pub newest_backup_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OffsiteStatus {
    pub sent_at: String,
    pub sites: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    pub protocol: String,
    pub agent_version: String,
    pub host_id: String,
    pub verbs: Vec<VerbInfo>,
    pub transports: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerbInfo {
    pub name: String,
    pub version: u32,
    pub class: SideEffect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SideEffect {
    Read,
    Lifecycle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pong {
    pub host_id: String,
    pub agent_version: String,
}

/// Longest business name or city accepted, in characters (not bytes).
pub const MAX_FREE_TEXT: usize = 100;

/// `POST /v1/provision`: create a site. The caller supplies the job id, so a
/// retry of the same request is the same job. Host, port and paths are never
/// part of a request: the host chooses them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvisionRequest {
    pub job_id: String,
    pub site: String,
    pub pack: String,
    /// A release name installed on the host (e.g. `stable`); `None` means the
    /// host's "for new sites" pointer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<String>,
    /// Free text, single line, at most [`MAX_FREE_TEXT`] characters.
    pub business_name: String,
    /// Free text, single line, at most [`MAX_FREE_TEXT`] characters.
    pub city: String,
}

/// `POST /v1/suspend`, `POST /v1/resume` and `POST /v1/relink`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteJobRequest {
    pub job_id: String,
    pub site: String,
}

/// `202` answer to a lifecycle verb.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobAccepted {
    pub job_id: String,
}

/// `GET /v1/job?id=`: what the host's job runner has done so far.
/// `steps` in order: `queued`, `allocated`, `provisioned`, `pack_applied`,
/// `owner_created`, `ready` (suspend/resume report their own steps).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobState {
    pub job_id: String,
    pub verb: String,
    pub steps: Vec<String>,
    /// The step that failed; the job stopped there and is not retried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_step: Option<String>,
    /// The owner's one-time setup token. A credential: present in at most one
    /// answer, never logged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_token: Option<String>,
}

fn lower_or_digit(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit()
}

/// `^[0-9a-f]{32}$`.
pub fn valid_job_id(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `^[a-z][a-z0-9-]{2,30}$`. The host also refuses its reserved names.
pub fn valid_site(s: &str) -> bool {
    let b = s.as_bytes();
    (3..=31).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|&c| lower_or_digit(c) || c == b'-')
}

/// `^[a-z][a-z0-9-]{1,30}$`.
pub fn valid_pack(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=31).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|&c| lower_or_digit(c) || c == b'-')
}

/// `^[a-z0-9][a-z0-9.-]{0,31}$`.
pub fn valid_release(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=32).contains(&b.len())
        && lower_or_digit(b[0])
        && b[1..]
            .iter()
            .all(|&c| lower_or_digit(c) || c == b'-' || c == b'.')
}
