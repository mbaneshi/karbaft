//! Reads a document in a child process.
//!
//! The file goes to the child on its standard input and the text, or a
//! [`Refusal`], comes back on its standard output. The child:
//!
//! - gets an empty environment, so none of the parent's secrets;
//! - has no logger and a discarded standard error, because parser messages can
//!   quote the document;
//! - is killed when it runs past [`Limits::max_time`];
//! - on Linux may add at most [`MEMORY_BYTES`] of address space to what it
//!   starts with, writes no core file, and is the first process the kernel
//!   ends when the machine runs short of memory;
//! - at most [`AT_ONCE`] run at a time; further files get [`Refusal::Busy`].
//!
//! So a small machine (a mini PC) needs `AT_ONCE * MEMORY_BYTES` (1 GiB) spare
//! in the worst case, beside the uploads the parent holds.
//!
//! macOS (development only) does not enforce an address-space limit, so there
//! the child has no memory cap; the other protections and the size limits in
//! [`Limits`] still apply.
//!
//! What this gives is containment of a crash, a hang and runaway memory, and
//! nothing more: the child runs as the same user as its parent, with the same
//! files and the same network.

use std::io::{self, BufRead, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::{Document, Limits, Note, Pages, Refusal, detect, extract};

/// The hidden argument with which the program starts itself as the reader.
pub const CHILD_COMMAND: &str = "read-document";
/// Address space the reader may add to what it starts with (Linux).
pub const MEMORY_BYTES: u64 = 512 * 1024 * 1024;
/// Readers running at the same time.
pub const AT_ONCE: usize = 2;
/// Past [`Limits::max_time`], so the child can say "too slow" itself.
const GRACE: Duration = Duration::from_secs(1);

/// Starts readers. Keep one per process: it holds the count of those running.
pub struct Sandbox {
    program: PathBuf,
    args: Vec<String>,
    running: AtomicUsize,
}

impl Sandbox {
    /// `program args...` must call [`child`] and nothing else.
    pub fn new(program: impl Into<PathBuf>, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|a| (*a).to_string()).collect(),
            running: AtomicUsize::new(0),
        }
    }

    /// This same program, started with [`CHILD_COMMAND`].
    pub fn this_program() -> &'static Sandbox {
        static THIS: OnceLock<Sandbox> = OnceLock::new();
        THIS.get_or_init(|| {
            // On Linux this stays the running binary after an upgrade has
            // replaced the file on disk.
            let program = if cfg!(target_os = "linux") {
                PathBuf::from("/proc/self/exe")
            } else {
                std::env::current_exe().unwrap_or_default()
            };
            Sandbox::new(program, &[CHILD_COMMAND])
        })
    }

    /// One of the [`AT_ONCE`] places, or [`Refusal::Busy`]. A caller that
    /// has a file to fetch takes its place first, so the files held in memory
    /// are no more than the places.
    pub fn place(&self) -> Result<Place<'_>, Refusal> {
        let slot = Slot::take(&self.running).ok_or(Refusal::Busy)?;
        Ok(Place {
            sandbox: self,
            _slot: slot,
        })
    }

    /// The text of an uploaded file called `name`. Blocks until the reader is
    /// done: in async code, call it through `spawn_blocking`.
    pub fn read(&self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        self.place()?.read(bytes, name, limits)
    }

    fn run(&self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        if bytes.len() > limits.max_input_bytes {
            return Err(Refusal::TooLarge);
        }
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .env_clear()
            // One allocator arena: each more would reserve 64 MiB of the cap.
            .env("MALLOC_ARENA_MAX", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // One clock for the whole life of the child.
        let deadline = Instant::now() + limits.max_time.saturating_add(GRACE);
        let mut child = command.spawn().map_err(|_| Refusal::Unreadable)?;
        let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Refusal::Unreadable);
        };
        let header = header(name, limits);
        // Four bytes a character at most, and the status line.
        let most = (limits.max_output_chars as u64)
            .saturating_mul(4)
            .saturating_add(128);
        thread::scope(|scope| {
            // A child that stops reading closes the pipe, which ends this.
            scope.spawn(move || {
                let _ = stdin
                    .write_all(header.as_bytes())
                    .and_then(|()| stdin.write_all(bytes));
            });
            let (send, receive) = mpsc::sync_channel(1);
            scope.spawn(move || {
                let mut reply = Vec::new();
                let got = stdout.take(most).read_to_end(&mut reply);
                let _ = send.send(got.map(|_| reply));
            });
            let reply = receive.recv_timeout(deadline.saturating_duration_since(Instant::now()));
            let status = match reply {
                Ok(_) => wait_until(&mut child, deadline),
                Err(_) => None,
            };
            let Some(status) = status else {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Refusal::TooSlow);
            };
            match reply {
                // Only a child that ended well has said all it had to say.
                Ok(Ok(reply)) if status.success() => parse(&reply),
                _ => Err(Refusal::Unreadable),
            }
        })
    }
}

/// How the child ended, or `None` when it had not by `deadline`. A child
/// may close its output and go on running.
fn wait_until(child: &mut Child, deadline: Instant) -> Option<ExitStatus> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            _ => return None,
        }
    }
}

/// A place to read one file in, held until it is read or dropped.
pub struct Place<'a> {
    sandbox: &'a Sandbox,
    _slot: Slot<'a>,
}

impl Place<'_> {
    /// As [`Sandbox::read`], in this place.
    pub fn read(self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        self.sandbox.run(bytes, name, limits)
    }
}

/// One of the [`AT_ONCE`] places, given back when dropped.
struct Slot<'a>(&'a AtomicUsize);

impl<'a> Slot<'a> {
    fn take(running: &'a AtomicUsize) -> Option<Self> {
        running
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < AT_ONCE).then_some(n + 1)
            })
            .ok()
            .map(|_| Self(running))
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The reader: the whole of the child process.
pub fn child() {
    child_with(|bytes, name, limits| {
        let kind = detect(bytes, name).ok_or(Refusal::Unsupported)?;
        extract(bytes, kind, limits)
    });
}

/// [`child`] with another reader, so tests can stand in a parser that fails.
#[doc(hidden)]
pub fn child_with(read: impl FnOnce(&[u8], &str, &Limits) -> Result<Document, Refusal>) {
    let mut input = io::stdin().lock();
    let mut line = String::new();
    let Some((name, limits)) = input
        .read_line(&mut line)
        .ok()
        .and_then(|_| parse_header(&line))
    else {
        std::process::exit(2);
    };
    // Before a byte of the file is looked at; no cap, no reading.
    if confine(&limits).is_err() {
        std::process::exit(3);
    }
    let mut bytes = Vec::new();
    let most = (limits.max_input_bytes as u64).saturating_add(1);
    if input.take(most).read_to_end(&mut bytes).is_err() {
        std::process::exit(2);
    }
    let reply = match read(&bytes, &name, &limits) {
        Ok(document) => {
            // No pages is written as 0 of 0: a PDF always has at least one.
            let pages = document.pages.unwrap_or(Pages { read: 0, total: 0 });
            format!(
                "ok {} {} {} {}\n{}",
                u8::from(document.truncated),
                pages.read,
                pages.total,
                note_codes(&document.notes),
                document.text
            )
        }
        Err(refusal) => format!("no {}\n", code(refusal)),
    };
    let mut output = io::stdout().lock();
    if output
        .write_all(reply.as_bytes())
        .and_then(|()| output.flush())
        .is_err()
    {
        std::process::exit(2);
    }
}

#[cfg(target_os = "linux")]
fn confine(limits: &Limits) -> io::Result<()> {
    use rustix::process::{Resource, Rlimit, setrlimit};

    let cap = |resource, value: u64| {
        setrlimit(
            resource,
            Rlimit {
                current: Some(value),
                maximum: Some(value),
            },
        )
    };
    let pages: u64 = std::fs::read_to_string("/proc/self/statm")?
        .split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .ok_or(io::ErrorKind::InvalidData)?;
    let now = pages.saturating_mul(rustix::param::page_size() as u64);
    cap(Resource::As, now.saturating_add(MEMORY_BYTES))?;
    cap(Resource::Core, 0)?;
    // Ends a reader whose parent is no longer there to kill it.
    cap(Resource::Cpu, limits.max_time.as_secs().saturating_add(2))?;
    // Raising this needs no privilege; a system without it loses only the order.
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn confine(_limits: &Limits) -> io::Result<()> {
    Ok(())
}

/// One line: the limits, then the file's name, which only its extension needs.
fn header(name: &str, limits: &Limits) -> String {
    let extension: String = name
        .rsplit_once('.')
        .map_or("", |(_, e)| e)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(16)
        .collect();
    format!(
        "{} {} {} {} {} {} file.{extension}\n",
        limits.max_input_bytes,
        limits.max_unpacked_bytes,
        limits.max_pages,
        limits.max_rows,
        limits.max_output_chars,
        limits.max_time.as_millis(),
    )
}

fn parse_header(line: &str) -> Option<(String, Limits)> {
    let mut parts = line.split_whitespace();
    let mut number = || parts.next()?.parse::<u64>().ok();
    let limits = Limits {
        max_input_bytes: number()?.try_into().ok()?,
        max_unpacked_bytes: number()?,
        max_pages: number()?.try_into().ok()?,
        max_rows: number()?.try_into().ok()?,
        max_output_chars: number()?.try_into().ok()?,
        max_time: Duration::from_millis(number()?),
    };
    Some((parts.next()?.to_string(), limits))
}

const REFUSALS: [(&str, Refusal); 8] = [
    ("large", Refusal::TooLarge),
    ("unpacks", Refusal::UnpacksTooLarge),
    ("slow", Refusal::TooSlow),
    ("protected", Refusal::Protected),
    ("scan", Refusal::NoTextLayer),
    ("unreadable", Refusal::Unreadable),
    ("unsupported", Refusal::Unsupported),
    ("busy", Refusal::Busy),
];

fn code(refusal: Refusal) -> &'static str {
    REFUSALS
        .iter()
        .find(|(_, r)| *r == refusal)
        .map_or("unreadable", |(code, _)| code)
}

/// `-` for none, else one code per note: `p3,h`.
fn note_codes(notes: &[Note]) -> String {
    let codes: Vec<String> = notes
        .iter()
        .map(|note| match note {
            Note::PicturePages(n) => format!("p{n}"),
            Note::HeadersFooters => "h".into(),
            Note::Footnotes => "f".into(),
            Note::Comments => "c".into(),
            Note::HiddenSheets => "s".into(),
            Note::HiddenRows => "r".into(),
        })
        .collect();
    if codes.is_empty() {
        "-".into()
    } else {
        codes.join(",")
    }
}

fn parse_notes(codes: &str) -> Vec<Note> {
    codes
        .split(',')
        .filter_map(|code| match code {
            "h" => Some(Note::HeadersFooters),
            "f" => Some(Note::Footnotes),
            "c" => Some(Note::Comments),
            "s" => Some(Note::HiddenSheets),
            "r" => Some(Note::HiddenRows),
            _ => code.strip_prefix('p')?.parse().ok().map(Note::PicturePages),
        })
        .collect()
}

fn parse(reply: &[u8]) -> Result<Document, Refusal> {
    let reply = std::str::from_utf8(reply).map_err(|_| Refusal::Unreadable)?;
    let (status, text) = reply.split_once('\n').ok_or(Refusal::Unreadable)?;
    match status.split_once(' ') {
        Some(("ok", told)) => {
            let mut told = told.split(' ');
            let truncated = told.next() == Some("1");
            let mut number = || told.next().and_then(|n| n.parse::<usize>().ok());
            let (Some(read), Some(total)) = (number(), number()) else {
                return Err(Refusal::Unreadable);
            };
            let notes = told.next().ok_or(Refusal::Unreadable)?;
            Ok(Document {
                text: text.to_string(),
                truncated,
                pages: (total > 0).then_some(Pages { read, total }),
                notes: parse_notes(notes),
            })
        }
        Some(("no", refused)) => Err(REFUSALS
            .iter()
            .find(|(code, _)| *code == refused)
            .map_or(Refusal::Unreadable, |(_, r)| *r)),
        _ => Err(Refusal::Unreadable),
    }
}
