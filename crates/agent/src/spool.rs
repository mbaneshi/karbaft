//! The spool: how a lifecycle verb reaches root without a sudo right.
//!
//! The agent (unprivileged) writes a job file into `spool_dir`; a root
//! systemd path unit starts the job runner (`deploy/karb-job-runner`), which
//! re-validates the file, does the work and writes a state file the `job`
//! verb reads. RFC `2026-12-11-host-agent-wireguard-rfc.md` §10, FD-48.
//!
//! # File formats (shared with the job runner; change both together)
//!
//! Every file is UTF-8, one `key=value` per line, each line ending in `\n`,
//! no blank lines, no comments, no spaces around `=`. A value is everything
//! after the first `=`.
//!
//! **Job file** `<spool_dir>/<id>.job`, written by the agent, mode 0600,
//! owned by the agent's user, at most 1024 bytes. Lines in this fixed order:
//!
//! ```text
//! id=<job id>              ^[0-9a-f]{32}$, equal to the file name stem
//! verb=<verb>              provision | suspend | resume | relink | set-host
//! site=<site>              ^[a-z][a-z0-9-]{2,30}$
//! pack=<pack>              provision only: ^[a-z][a-z0-9-]{1,30}$
//! release=<release>        provision only, optional: ^[a-z0-9][a-z0-9.-]{0,31}$
//! look=<look>              provision only, optional: ^[a-z][a-z0-9-]{1,30}$
//! ```
//!
//! `suspend`, `resume` and `relink` job files hold exactly `id`, `verb`, `site`;
//! `set-host` holds those and `host=<name>` (`karb_fleet_proto::valid_host`).
//! `provision` holds `id`, `verb`, `site`, `pack`, then `release` only when
//! the request named one (absent = the host's "for new sites" pointer), then
//! `look` only when the request named one (absent = the pack as written).
//!
//! **Vars file** `<spool_dir>/<id>.vars`, provision only, written by the
//! agent before the job file (so a job file never appears without its vars),
//! mode 0600, owned by the agent's user, at most 2048 bytes. Two lines, in
//! this order, then one line for each detail the request gave, in the order
//! of `karb_fleet_proto::DETAIL_KEYS` (RFC §10.9):
//!
//! ```text
//! business_name=<free text>
//! city=<free text>
//! phone=<digits, +, - and spaces>      optional, the public landline
//! mobile=<digits, +, - and spaces>     optional, the public mobile
//! address=<free text>                  optional
//! map_link=<https:// link>             optional
//! instagram=<page name or its link>    optional
//! hours=<free text>                    optional
//! tagline=<free text>                  optional
//! ```
//!
//! `business_name` and `city` are at most 100 characters and may be empty;
//! a detail is never empty and is at most as long as its key allows. No
//! value holds a control character (no newline, CR, tab or NUL). A request
//! whose file would be over 2048 bytes is refused. Root never reads this file: the
//! runner passes its path to `karb pack apply --vars`, run as the site's user.
//!
//! Both files are written as `.<id>.vars.tmp` / `.<id>.job.tmp` (created with
//! `O_CREAT|O_EXCL`, fsynced) and renamed into place, so the runner, which
//! looks only at `*.job`, never sees a partial file.
//!
//! **State file** `<state_dir>/<id>`, written by the runner (root, 0644):
//!
//! ```text
//! verb=<verb>
//! steps=<comma list>       e.g. queued,allocated,provisioned
//! failed=<step>            optional: the step that failed
//! reason=<text>            optional, with `failed`: why, for the operator
//! ```
//!
//! `verb` and `steps` are required; `steps` may be empty. Unknown keys are
//! ignored by the agent. The state file never holds personal data or a token.
//!
//! **Token file** `<result_dir>/<id>.token`, written by the runner, owned by
//! the agent's user, mode 0600: the owner's one-time setup token and nothing
//! else (a trailing newline is allowed). The `job` verb returns it once and
//! deletes the file.
//!
//! **Idempotency:** a submit whose id already has a job file or a state file
//! writes nothing and answers with the same id.

use karb_fleet_proto::{
    JobState, MAX_FREE_TEXT, ProvisionRequest, SetHostRequest, SiteJobRequest, clean_reason,
    valid_colour, valid_host, valid_job_id, valid_look, valid_pack, valid_release, valid_site,
    vars_file,
};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Agent-side mirror of the runner's `SPOOL_MAX_FILES`.
pub const MAX_SPOOL_FILES: usize = 64;
/// Largest state file the agent reads.
const MAX_STATE_BYTES: u64 = 4096;
/// Largest token file the agent reads.
const MAX_TOKEN_BYTES: u64 = 512;

#[derive(Debug)]
pub enum SpoolError {
    /// The request does not pass validation (422).
    Invalid,
    /// The spool holds too many files (503).
    Full,
    /// The spool, state or result directory could not be used (502).
    Io(std::io::ErrorKind),
}

/// The messages carry no path or value.
impl std::fmt::Display for SpoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpoolError::Invalid => f.write_str("invalid job request"),
            SpoolError::Full => f.write_str("spool is full"),
            SpoolError::Io(kind) => write!(f, "spool i/o failed: {kind:?}"),
        }
    }
}

impl std::error::Error for SpoolError {}

impl From<std::io::Error> for SpoolError {
    fn from(e: std::io::Error) -> Self {
        SpoolError::Io(e.kind())
    }
}

/// What a lifecycle verb asks for.
#[derive(Debug, Clone, Copy)]
pub enum JobRequest<'a> {
    Provision(&'a ProvisionRequest),
    /// `suspend` or `resume`.
    Site(&'a SiteJobRequest),
    /// `set-host`.
    Host(&'a SetHostRequest),
}

pub struct Spool {
    dir: PathBuf,
    state_dir: PathBuf,
    result_dir: PathBuf,
    /// Submits and token reads are serialised inside this process.
    lock: Mutex<()>,
}

/// A free-text value: at most [`MAX_FREE_TEXT`] characters, single line, no
/// control characters.
fn valid_free_text(s: &str) -> bool {
    s.chars().count() <= MAX_FREE_TEXT && !s.chars().any(char::is_control)
}

impl Spool {
    pub fn new(dir: &Path, state_dir: &Path, result_dir: &Path) -> Spool {
        Spool {
            dir: dir.to_path_buf(),
            state_dir: state_dir.to_path_buf(),
            result_dir: result_dir.to_path_buf(),
            lock: Mutex::new(()),
        }
    }

    /// Validate `req`, then write its job (and vars) file. Returns the job id;
    /// an id already known is answered without writing anything.
    pub fn submit(&self, verb: &str, req: JobRequest<'_>) -> Result<String, SpoolError> {
        let (job, vars) = Self::render(verb, req)?;
        let id = match req {
            JobRequest::Provision(p) => &p.job_id,
            JobRequest::Site(s) => &s.job_id,
            JobRequest::Host(h) => &h.job_id,
        };
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if self.known(id)? {
            return Ok(id.clone());
        }
        let count = std::fs::read_dir(&self.dir)?.count();
        if count >= MAX_SPOOL_FILES {
            return Err(SpoolError::Full);
        }
        if let Some(vars) = vars {
            self.write_atomic(&format!("{id}.vars"), vars.as_bytes())?;
        }
        self.write_atomic(&format!("{id}.job"), job.as_bytes())?;
        File::open(&self.dir)?.sync_all()?;
        Ok(id.clone())
    }

    /// The job's state, with the setup token attached (and its file removed)
    /// when the runner has left one. `None` for an unknown id.
    pub fn read(&self, job_id: &str) -> Result<Option<JobState>, SpoolError> {
        if !valid_job_id(job_id) {
            return Err(SpoolError::Invalid);
        }
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut state = match read_capped(&self.state_dir.join(job_id), MAX_STATE_BYTES)? {
            Some(text) => parse_state(job_id, &text)?,
            None => match read_capped(&self.dir.join(format!("{job_id}.job")), 1024)? {
                // Written by us, not yet taken by the runner.
                Some(text) => JobState {
                    job_id: job_id.to_string(),
                    verb: field(&text, "verb")
                        .ok_or(SpoolError::Io(std::io::ErrorKind::InvalidData))?
                        .to_string(),
                    steps: vec!["queued".to_string()],
                    failed_step: None,
                    failed_reason: None,
                    setup_token: None,
                },
                None => return Ok(None),
            },
        };
        let token_path = self.result_dir.join(format!("{job_id}.token"));
        if let Some(raw) = read_capped(&token_path, MAX_TOKEN_BYTES)? {
            let token = raw.strip_suffix('\n').unwrap_or(&raw);
            if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
                return Err(SpoolError::Io(std::io::ErrorKind::InvalidData));
            }
            // Removed before it is returned: if removal fails the token is
            // not handed out, so it can never be returned twice.
            std::fs::remove_file(&token_path)?;
            state.setup_token = Some(token.to_string());
        }
        Ok(Some(state))
    }

    /// The job and vars file contents, or `Invalid`.
    fn render(verb: &str, req: JobRequest<'_>) -> Result<(String, Option<String>), SpoolError> {
        match (verb, req) {
            ("provision", JobRequest::Provision(p)) => {
                let ok = valid_job_id(&p.job_id)
                    && valid_site(&p.site)
                    && valid_pack(&p.pack)
                    && p.release.as_deref().is_none_or(valid_release)
                    && valid_free_text(&p.business_name)
                    && valid_free_text(&p.city)
                    && p.details.first_invalid().is_none()
                    && p.look.as_deref().is_none_or(valid_look)
                    && p.primary_color.as_deref().is_none_or(valid_colour)
                    && p.accent_color.as_deref().is_none_or(valid_colour);
                if !ok {
                    return Err(SpoolError::Invalid);
                }
                let mut job = format!(
                    "id={}\nverb=provision\nsite={}\npack={}\n",
                    p.job_id, p.site, p.pack
                );
                if let Some(r) = &p.release {
                    job.push_str(&format!("release={r}\n"));
                }
                if let Some(look) = &p.look {
                    job.push_str(&format!("look={look}\n"));
                }
                if p.sample_data {
                    job.push_str("sample=1\n");
                }
                for (key, value) in [("primary", &p.primary_color), ("accent", &p.accent_color)] {
                    if let Some(v) = value {
                        // The job file takes a narrow set of bytes: the six
                        // digits, lower case; the runner adds the `#`.
                        job.push_str(&format!("{key}={}\n", v[1..].to_ascii_lowercase()));
                    }
                }
                let vars =
                    vars_file(&p.business_name, &p.city, &p.details).ok_or(SpoolError::Invalid)?;
                Ok((job, Some(vars)))
            }
            ("suspend" | "resume" | "relink", JobRequest::Site(s)) => {
                if !(valid_job_id(&s.job_id) && valid_site(&s.site)) {
                    return Err(SpoolError::Invalid);
                }
                Ok((
                    format!("id={}\nverb={verb}\nsite={}\n", s.job_id, s.site),
                    None,
                ))
            }
            ("set-host", JobRequest::Host(h)) => {
                if !(valid_job_id(&h.job_id) && valid_site(&h.site) && valid_host(&h.host)) {
                    return Err(SpoolError::Invalid);
                }
                let redirect = if h.redirect { "redirect=old\n" } else { "" };
                Ok((
                    format!(
                        "id={}\nverb=set-host\nsite={}\nhost={}\n{redirect}",
                        h.job_id, h.site, h.host
                    ),
                    None,
                ))
            }
            _ => Err(SpoolError::Invalid),
        }
    }

    /// A job file in the spool or a state file from the runner.
    fn known(&self, id: &str) -> Result<bool, SpoolError> {
        Ok(self.dir.join(format!("{id}.job")).try_exists()?
            || self.state_dir.join(id).try_exists()?)
    }

    /// `.<name>.tmp` with O_EXCL, 0600, fsync, rename to `<name>`. A leftover
    /// temporary file is from a crashed write (submits are serialised), so
    /// it is removed first.
    fn write_atomic(&self, name: &str, bytes: &[u8]) -> Result<(), SpoolError> {
        let tmp = self.dir.join(format!(".{name}.tmp"));
        match std::fs::remove_file(&tmp) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, self.dir.join(name))?;
        Ok(())
    }
}

/// The file's text, `None` when it does not exist. Refuses a file over `cap`
/// bytes or not UTF-8, and does not follow a symlink.
fn read_capped(path: &Path, cap: u64) -> Result<Option<String>, SpoolError> {
    let f = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if !f.metadata()?.is_file() {
        return Err(SpoolError::Io(std::io::ErrorKind::InvalidData));
    }
    let mut buf = Vec::new();
    f.take(cap + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > cap {
        return Err(SpoolError::Io(std::io::ErrorKind::InvalidData));
    }
    String::from_utf8(buf)
        .map(Some)
        .map_err(|_| SpoolError::Io(std::io::ErrorKind::InvalidData))
}

/// The first value of `key` in `key=value` lines.
fn field<'t>(text: &'t str, key: &str) -> Option<&'t str> {
    text.lines()
        .find_map(|l| l.split_once('=').filter(|(k, _)| *k == key))
        .map(|(_, v)| v)
}

fn parse_state(job_id: &str, text: &str) -> Result<JobState, SpoolError> {
    let bad = || SpoolError::Io(std::io::ErrorKind::InvalidData);
    let verb = field(text, "verb")
        .filter(|v| !v.is_empty())
        .ok_or_else(bad)?;
    let steps = field(text, "steps").ok_or_else(bad)?;
    Ok(JobState {
        job_id: job_id.to_string(),
        verb: verb.to_string(),
        steps: steps
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        failed_step: field(text, "failed")
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        failed_reason: field(text, "failed")
            .filter(|s| !s.is_empty())
            .and(field(text, "reason"))
            .and_then(clean_reason),
        setup_token: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_parses_and_ignores_unknown_keys() {
        let s = parse_state("x", "verb=provision\nsteps=\nlater=1\n").unwrap();
        assert!(s.steps.is_empty());
        assert_eq!(s.failed_step, None);
        assert!(parse_state("x", "steps=queued\n").is_err());
        assert!(parse_state("x", "verb=provision\n").is_err());
    }

    #[test]
    fn free_text_rules() {
        assert!(valid_free_text(""));
        assert!(valid_free_text(&"ب".repeat(100)));
        assert!(!valid_free_text(&"ب".repeat(101)));
        assert!(!valid_free_text("a\nb"));
        assert!(!valid_free_text("a\u{85}b"));
    }
}
