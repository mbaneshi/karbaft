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
    /// The size of that filesystem; `None` from an agent that does not report
    /// it, or when it could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_total_bytes: Option<u64>,
    /// The address a site's DNS records must point to, as the host's own
    /// settings say it; `None` when they do not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_ipv4: Option<String>,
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
    /// The numbers a person watches. Absent from a host without the site-care
    /// jobs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub care: Option<SiteCare>,
    /// What the site uses (metering); `None` from a host or agent that does
    /// not report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<SiteUsage>,
}

/// Counts, sizes and times about one site, as the host measured them; never
/// anything from the site's content. `None` means not known.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteCare {
    /// The newest backup copy of the database, and the oldest one kept.
    pub backup_bytes: Option<u64>,
    pub oldest_backup_bytes: Option<u64>,
    /// Whether the nightly backup timer is enabled and waiting.
    pub backup_timer: Option<bool>,
    /// When the oldest copy kept was made.
    pub oldest_backup_at: Option<String>,
    /// Whether the newest backup has the files beside the database.
    pub backup_has_files: Option<bool>,
    /// The last integrity check of a backup copy, and what it said.
    pub checked_at: Option<String>,
    pub check_ok: Option<bool>,
    /// The last time a backup was put back on this site.
    pub restored_at: Option<String>,
    pub cert_not_after: Option<String>,
    /// Lines at level ERROR in the last 24 hours.
    pub errors_24h: Option<u64>,
}

/// One site's use as its host reads it. A number that could not be read is
/// `None`, never 0. Memory, processor time and the counters are those of the
/// site's own unit (`karb@<site>`): the backup unit, backup copies, the proxy
/// and the hub are not counted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteUsage {
    /// The unit's cgroup memory now, file cache included (not RSS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// The most it has used since the unit last started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_peak_bytes: Option<u64>,
    /// `MemoryHigh`: above this the kernel slows the site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_high_bytes: Option<u64>,
    /// `MemoryMax`: above this the site is killed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max_bytes: Option<u64>,
    /// How often `MemoryHigh` slowed the site since the unit last started
    /// (`high` in the cgroup's `memory.events`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_slowed: Option<u64>,
    /// Processor time since the unit last started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_nsec: Option<u64>,
    /// `CPUQuota`, in percent of one processor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_quota_percent: Option<u64>,
    /// Automatic restarts since the unit was last started by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restarts: Option<u64>,
    /// The unit's current run (systemd's invocation id): when it changes, the
    /// counters above have started again from zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// Disk taken by the site's data directory, everything in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_bytes: Option<u64>,
    /// Of that, its files (storage, engine, themes, apps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_bytes: Option<u64>,
    /// Of that, its database and the database's write-ahead log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_bytes: Option<u64>,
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
    /// What else the business shows on its site (RFC §10.9). Every field
    /// is optional, so a caller or a host from before them still reads the
    /// request; a host from before them builds the site without them.
    #[serde(default, skip_serializing_if = "ClientDetails::is_empty")]
    pub details: ClientDetails,
    /// One of the pack's looks, by id; `None` means the pack as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// Also add the pack's made-up sample people (`pack apply --demo`), so a
    /// demo does not open empty. Never for a client's own site.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sample_data: bool,
    /// The business's own colours, `#RRGGBB`, laid on the pack's theme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<String>,
}

/// The public contact details of the business, as the pack prints them.
/// Each is one line with no control character, within [`DETAIL_KEYS`]'s
/// length, in the form [`valid_detail`] checks. None of them is the owner's
/// own mobile, which never goes to a host.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientDetails {
    /// The landline visitors call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// The mobile visitors call or message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// A link to a map service, `https://` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_link: Option<String>,
    /// The page's name, `@name` or its `https://instagram.com/` address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram: Option<String>,
    /// Working hours in one line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
}

/// The keys of [`ClientDetails`], in the order they are written to a vars
/// file, with the longest value each may hold in characters: the limits of
/// `karb pack apply --vars`.
pub const DETAIL_KEYS: &[(&str, usize)] = &[
    ("phone", 20),
    ("mobile", 20),
    ("address", 200),
    ("map_link", 300),
    ("instagram", 100),
    ("hours", 80),
    ("tagline", 100),
];

/// The largest vars file a host reads, in bytes.
pub const MAX_VARS_BYTES: usize = 2048;

impl ClientDetails {
    pub fn is_empty(&self) -> bool {
        self.pairs().next().is_none()
    }

    /// `(key, value)` of every field that is set, in [`DETAIL_KEYS`] order.
    pub fn pairs(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            ("phone", &self.phone),
            ("mobile", &self.mobile),
            ("address", &self.address),
            ("map_link", &self.map_link),
            ("instagram", &self.instagram),
            ("hours", &self.hours),
            ("tagline", &self.tagline),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.as_deref().map(|v| (k, v)))
    }

    /// The first key whose value [`valid_detail`] refuses.
    pub fn first_invalid(&self) -> Option<&'static str> {
        self.pairs()
            .find(|(k, v)| !valid_detail(k, v))
            .map(|(k, _)| k)
    }
}

/// The vars file of a provision: `business_name`, `city`, then every detail
/// that is set, one `key=value` line each. `None` when it would be over
/// [`MAX_VARS_BYTES`].
pub fn vars_file(business_name: &str, city: &str, details: &ClientDetails) -> Option<String> {
    let mut out = format!("business_name={business_name}\ncity={city}\n");
    for (k, v) in details.pairs() {
        out.push_str(&format!("{k}={v}\n"));
    }
    (out.len() <= MAX_VARS_BYTES).then_some(out)
}

/// Whether `value` is a usable value for the detail `key`: not blank, one
/// line, no control character, within the key's length, and for a phone, a
/// map link or an Instagram page the form the pack accepts. An unknown key
/// is never valid.
pub fn valid_detail(key: &str, value: &str) -> bool {
    let Some(&(_, max)) = DETAIL_KEYS.iter().find(|(k, _)| *k == key) else {
        return false;
    };
    if value.trim().is_empty() || value.chars().count() > max || value.chars().any(char::is_control)
    {
        return false;
    }
    match key {
        // Digits (Latin, Persian or Arabic), `+`, `-` and spaces.
        "phone" | "mobile" => {
            let digit = |c: char| {
                c.is_ascii_digit() || ('۰'..='۹').contains(&c) || ('٠'..='٩').contains(&c)
            };
            let v = value.trim();
            (4..=20).contains(&v.chars().count())
                && v.chars().any(digit)
                && v.chars().all(|c| digit(c) || matches!(c, '+' | '-' | ' '))
        }
        "map_link" => {
            let v = value.trim();
            v.len() > "https://".len()
                && v.starts_with("https://")
                && !v
                    .chars()
                    .any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>'))
        }
        "instagram" => {
            let v = value.trim();
            let name = ["https://www.instagram.com/", "https://instagram.com/"]
                .iter()
                .find_map(|p| v.strip_prefix(p))
                .map(|rest| rest.trim_end_matches('/'))
                .unwrap_or_else(|| v.strip_prefix('@').unwrap_or(v));
            (1..=30).contains(&name.len())
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_'))
        }
        _ => true,
    }
}

/// A colour as `#RRGGBB`.
pub fn valid_colour(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// A look's id: `^[a-z][a-z0-9-]{1,30}$`, and not `default` (the pack as
/// written is asked for by naming no look).
pub fn valid_look(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=31).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|&c| lower_or_digit(c) || c == b'-')
        && s != "default"
}

/// `POST /v1/suspend`, `POST /v1/resume` and `POST /v1/relink`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteJobRequest {
    pub job_id: String,
    pub site: String,
}

/// `POST /v1/set-host`: give a site the name it answers on. The name is the
/// owner's own domain, or `<site>.<zone>` to go back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetHostRequest {
    pub job_id: String,
    pub site: String,
    pub host: String,
    /// The site already has this name: send its old address on to it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub redirect: bool,
}

/// A plain lowercase DNS name of at least two labels with a letter top level
/// (so no address), not `www.`, at most 253 characters. The host checks it
/// again by the same rule (`valid_host` in `karb-ctl`).
pub fn valid_host(s: &str) -> bool {
    let labels: Vec<&str> = s.split('.').collect();
    let label = |l: &str| {
        let b = l.as_bytes();
        (1..=63).contains(&b.len())
            && b.iter().all(|&c| lower_or_digit(c) || c == b'-')
            && b[0] != b'-'
            && b[b.len() - 1] != b'-'
    };
    s.len() <= 253
        && !s.starts_with("www.")
        && labels.len() >= 2
        && labels.iter().all(|l| label(l))
        && labels
            .last()
            .is_some_and(|tld| tld.as_bytes()[0].is_ascii_lowercase())
}

/// `202` answer to a lifecycle verb.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobAccepted {
    pub job_id: String,
}

/// The longest reason a job answer carries, in characters.
pub const MAX_REASON: usize = 300;

/// A host's reason line as it may be kept and shown: printable ASCII only,
/// trimmed, at most [`MAX_REASON`] characters; `None` when nothing is left.
pub fn clean_reason(raw: &str) -> Option<String> {
    let kept: String = raw.chars().filter(|c| (' '..='~').contains(c)).collect();
    let kept: String = kept.trim().chars().take(MAX_REASON).collect();
    (!kept.is_empty()).then_some(kept)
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
    /// What the host said when it failed, for the operator: see
    /// [`clean_reason`]. Absent from an agent or runner before it, and
    /// ignored by a control room before it: either side may be newer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_reason: Option<String>,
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

#[cfg(test)]
mod host_name_tests {
    use super::valid_host;

    #[test]
    fn a_host_name_is_a_plain_dns_name() {
        for good in [
            "example.ir",
            "shop.example.ir",
            "a-b.example.co",
            "xn--mgb.ir",
        ] {
            assert!(valid_host(good), "{good}");
        }
        for bad in [
            "example",
            "www.example.ir",
            "Example.ir",
            "https://example.ir",
            "example.ir/",
            "example.ir:443",
            "192.0.2.1",
            "-a.ir",
            "a-.ir",
            "a..ir",
            "a.ir\nhost=b.ir",
        ] {
            assert!(!valid_host(bad), "{bad:?}");
        }
    }
}
