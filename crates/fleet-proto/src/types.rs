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
