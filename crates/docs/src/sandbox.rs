//! Reads a document in a child process.
//!
//! The file goes to the child on its standard input and the text, or a
//! [`Refusal`], comes back on its standard output. The child:
//!
//! - gets an empty environment, so none of the parent's secrets;
//! - gives up, before it reads the file, the file system, the network,
//!   starting programs and reaching other processes. Where it cannot (a Linux
//!   without Landlock or seccomp, another system), it reads nothing:
//!   [`Refusal::NotHere`];
//! - has no logger and a discarded standard error, because parser messages can
//!   quote the document;
//! - is killed when it runs past [`Limits::max_time`];
//! - on Linux may add only as much address space as is free around the
//!   program ([`Room`]: its control group's limit, or the machine's), never
//!   more than [`MEMORY_BYTES`]; writes no core file; and gives way first when
//!   memory is short;
//! - at most [`AT_ONCE`] run at a time, one where the limit is under 1 GiB;
//!   further files get [`Refusal::Busy`].
//!
//! With too little free, nothing is started ([`Refusal::NoRoom`]), and the
//! largest file taken follows what is free ([`Sandbox::limits`]).
//!
//! macOS (development only) does not enforce an address-space limit, so there
//! the child has no memory cap; the other protections and the size limits in
//! [`Limits`] still apply.
//!
//! The child runs as the same user as its parent. What keeps it from that
//! user's files, network and processes is what it gives up itself, on Linux,
//! before it reads; it also may start threads and no other process.

use std::io::{self, BufRead, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::{Document, Limits, Note, Pages, Refusal, Room, closed, detect, extract};

/// The hidden argument with which the program starts itself as the reader.
pub const CHILD_COMMAND: &str = "read-document";
/// The most address space the reader may add to what it starts with (Linux).
pub const MEMORY_BYTES: u64 = 512 * 1024 * 1024;
/// Readers running at the same time.
pub const AT_ONCE: usize = 2;
/// Past [`Limits::max_time`], so the child can say "too slow" itself.
const GRACE: Duration = Duration::from_secs(1);
/// The line that asks a reader only whether it can shut itself in.
const PROBE: &str = "probe";
/// The longest that answer is waited for.
const PROBE_TIME: Duration = Duration::from_secs(10);

/// Starts readers. Keep one per process: it holds the count of those running.
pub struct Sandbox {
    program: PathBuf,
    args: Vec<String>,
    running: AtomicUsize,
    /// What a reader answered when asked whether it can shut itself in.
    closed: OnceLock<bool>,
    /// Stands in for what is measured, in tests.
    room: Option<Room>,
}

impl Sandbox {
    /// `program args...` must call [`child`] and nothing else.
    pub fn new(program: impl Into<PathBuf>, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|a| (*a).to_string()).collect(),
            running: AtomicUsize::new(0),
            closed: OnceLock::new(),
            room: None,
        }
    }

    /// With `room` in place of what is measured, so tests can stand in a
    /// small machine.
    #[doc(hidden)]
    pub fn with_room(mut self, room: Room) -> Self {
        self.room = Some(room);
        self
    }

    /// Takes the reader as closed without asking it, for tests whose
    /// stand-in reader cannot answer.
    #[doc(hidden)]
    pub fn unprobed(self) -> Self {
        let _ = self.closed.set(true);
        self
    }

    /// Whether files can be read here: whether a reader, started for this
    /// alone, shuts itself in. The answer is kept; a reader that gave none
    /// counts as a no, and is asked again.
    pub fn can_read(&self) -> bool {
        if let Some(&closed) = self.closed.get() {
            return closed;
        }
        match self.probe() {
            Some(closed) => *self.closed.get_or_init(|| closed),
            None => false,
        }
    }

    fn probe(&self) -> Option<bool> {
        let mut child = self.command().spawn().ok()?;
        let answered = child
            .stdin
            .take()
            .is_some_and(|mut stdin| writeln!(stdin, "{PROBE}").is_ok());
        let ended = wait_until(&mut child, Instant::now() + PROBE_TIME);
        if ended.is_none() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if !answered || !ended?.success() {
            return None;
        }
        let mut reply = String::new();
        child.stdout?.take(16).read_to_string(&mut reply).ok()?;
        match reply.as_str() {
            "closed\n" => Some(true),
            "open\n" => Some(false),
            _ => None,
        }
    }

    /// The reader as it is started, with nothing of the parent's.
    fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .env_clear()
            // One allocator arena: each more would reserve 64 MiB of the cap.
            .env("MALLOC_ARENA_MAX", "1")
            // The PDF library's pool would be a thread and its stack per CPU.
            .env("RAYON_NUM_THREADS", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        command
    }

    fn room(&self) -> Room {
        self.room.unwrap_or_else(Room::now)
    }

    /// The limits as they stand now: the largest file follows what is free,
    /// and is 0 when [`Sandbox::place`] would find no room.
    pub fn limits(&self) -> Limits {
        let limits = Limits::default();
        let room = self.room();
        let max_input_bytes = room
            .child_cap(MEMORY_BYTES)
            .map_or(0, |_| room.max_input(limits.max_input_bytes));
        Limits {
            max_input_bytes,
            ..limits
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

    /// A place to read a file in, or [`Refusal::Busy`] with all of them
    /// taken, [`Refusal::NoRoom`] with too little free and
    /// [`Refusal::NotHere`] where the reader cannot shut itself in. A caller
    /// that has a file to fetch takes its place first, so the files held in
    /// memory are no more than the places, and none is opened for nothing.
    pub fn place(&self) -> Result<Place<'_>, Refusal> {
        let room = self.room();
        let places = if room.one_at_a_time() { 1 } else { AT_ONCE };
        let slot = Slot::take(&self.running, places).ok_or(Refusal::Busy)?;
        room.child_cap(MEMORY_BYTES).ok_or(Refusal::NoRoom)?;
        if !self.can_read() {
            return Err(Refusal::NotHere);
        }
        Ok(Place {
            sandbox: self,
            _slot: slot,
            max_input_bytes: room.max_input(usize::MAX),
        })
    }

    /// The text of an uploaded file called `name`. Blocks until the reader is
    /// done: in async code, call it through `spawn_blocking`.
    pub fn read(&self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        self.place()?.read(bytes, name, limits)
    }

    fn run(&self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        // Measured again, with the file now held.
        let cap = self.room().child_cap(MEMORY_BYTES).ok_or(Refusal::NoRoom)?;
        let mut command = self.command();
        // One clock for the whole life of the child.
        let deadline = Instant::now() + limits.max_time.saturating_add(GRACE);
        let mut child = command.spawn().map_err(|_| Refusal::Unreadable)?;
        let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Refusal::Unreadable);
        };
        let header = header(name, limits, cap);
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
                // Ran into a cap smaller than the usual one.
                _ if cap < MEMORY_BYTES && out_of_memory(status) => {
                    // Nothing of the file: its name and words stay out of logs.
                    tracing::warn!(%status, cap, "{}", ended_why(status));
                    Err(Refusal::NoRoom)
                }
                _ => Err(Refusal::Unreadable),
            }
        })
    }
}

/// Ended by running into the memory it was allowed: an abort, a kill, or on
/// a static build a fault (bus or segmentation).
#[cfg(unix)]
fn out_of_memory(status: ExitStatus) -> bool {
    use std::os::unix::process::ExitStatusExt;
    // SIGBUS is numbered apart from system to system.
    const BUS: i32 = if cfg!(target_os = "linux") { 7 } else { 10 };
    matches!(status.signal(), Some(6 | 9 | 11 | BUS))
}

#[cfg(not(unix))]
fn out_of_memory(_: ExitStatus) -> bool {
    false
}

/// What [`out_of_memory`] can stand for, so that a bad parser is looked for.
#[cfg(unix)]
fn ended_why(status: ExitStatus) -> &'static str {
    use std::os::unix::process::ExitStatusExt;
    match status.signal() {
        Some(9) => "the file reader was killed for memory",
        _ => "the file reader ran out of memory, or its parser crashed (a stack overflow)",
    }
}

#[cfg(not(unix))]
fn ended_why(_: ExitStatus) -> &'static str {
    "the file reader ran out of memory, or its parser crashed"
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
    max_input_bytes: usize,
}

impl Place<'_> {
    /// The largest file this place takes.
    pub fn max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }

    /// As [`Sandbox::read`], in this place.
    pub fn read(self, bytes: &[u8], name: &str, limits: &Limits) -> Result<Document, Refusal> {
        if bytes.len() > limits.max_input_bytes.min(self.max_input_bytes) {
            return Err(Refusal::TooLarge);
        }
        self.sandbox.run(bytes, name, limits)
    }
}

/// One of the [`AT_ONCE`] places, given back when dropped.
struct Slot<'a>(&'a AtomicUsize);

impl<'a> Slot<'a> {
    fn take(running: &'a AtomicUsize, places: usize) -> Option<Self> {
        running
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                (n < places).then_some(n + 1)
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
    let got = input.read_line(&mut line);
    if got.is_ok() && line.trim_end() == PROBE {
        let answer = if closed::shut() { "closed" } else { "open" };
        if writeln!(io::stdout(), "{answer}").is_err() {
            std::process::exit(2);
        }
        return;
    }
    let Some((name, limits, cap)) = got.ok().and_then(|_| parse_header(&line)) else {
        std::process::exit(2);
    };
    // Before a byte of the file is looked at; no cap, no reading.
    if confine(&limits, cap).is_err() {
        std::process::exit(3);
    }
    // Also before a byte of it: from here on there is nothing to reach.
    if !closed::shut() {
        answer(&format!("no {}\n", code(Refusal::NotHere)));
        return;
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
    answer(&reply);
}

fn answer(reply: &str) {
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
fn confine(limits: &Limits, most: u64) -> io::Result<()> {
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
    cap(Resource::As, now.saturating_add(most.min(MEMORY_BYTES)))?;
    cap(Resource::Core, 0)?;
    // Ends a reader whose parent is no longer there to kill it.
    cap(Resource::Cpu, limits.max_time.as_secs().saturating_add(2))?;
    // Raising this needs no privilege; a system without it loses only the order.
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn confine(_limits: &Limits, _most: u64) -> io::Result<()> {
    Ok(())
}

/// One line: the limits and the memory cap, then the file's name, which only its extension needs.
fn header(name: &str, limits: &Limits, cap: u64) -> String {
    let extension: String = name
        .rsplit_once('.')
        .map_or("", |(_, e)| e)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(16)
        .collect();
    format!(
        "{} {} {} {} {} {} {cap} file.{extension}\n",
        limits.max_input_bytes,
        limits.max_unpacked_bytes,
        limits.max_pages,
        limits.max_rows,
        limits.max_output_chars,
        limits.max_time.as_millis(),
    )
}

fn parse_header(line: &str) -> Option<(String, Limits, u64)> {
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
    let cap = number()?;
    Some((parts.next()?.to_string(), limits, cap))
}

const REFUSALS: [(&str, Refusal); 10] = [
    ("large", Refusal::TooLarge),
    ("unpacks", Refusal::UnpacksTooLarge),
    ("slow", Refusal::TooSlow),
    ("protected", Refusal::Protected),
    ("scan", Refusal::NoTextLayer),
    ("unreadable", Refusal::Unreadable),
    ("unsupported", Refusal::Unsupported),
    ("busy", Refusal::Busy),
    ("room", Refusal::NoRoom),
    ("here", Refusal::NotHere),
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
            Note::PictureText => "i".into(),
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
            "i" => Some(Note::PictureText),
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
