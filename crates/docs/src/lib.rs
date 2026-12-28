//! Plain text out of an uploaded document.
//!
//! The bytes are untrusted. Nothing in a document is executed or followed: no
//! macro is read, no link or relationship target is opened, no external XML
//! entity is resolved, and nothing is written to disk. Every [`Refusal`] is a
//! fixed sentence that never quotes the document.
//!
//! # Files from strangers
//!
//! Read them with [`sandbox::Sandbox`], which runs [`detect`] and [`extract`]
//! in a child process: a parser that overflows the stack, runs out of memory
//! or never returns ends the child, not the caller. [`extract`] alone runs in
//! the caller's process, where `catch_unwind` cannot stop a stack overflow and
//! a thread past [`Limits::max_time`] can only be left to reach its next
//! checkpoint.
//!
//! # Persian
//!
//! In text read from a PDF the half-space (ZWNJ) comes out as a plain space.
//!
//! # Known limits
//!
//! Text from a PDF is rebuilt line by line from where the letters sit, so:
//!
//! - columns side by side come out merged, one line across all of them;
//! - a mostly-English line that holds Persian may come out in another order
//!   than it was typed in.

mod closed;
mod pdf;
mod room;
mod rtl;
pub mod sandbox;
mod text;
mod zipped;

pub use room::Room;

use std::fmt;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Once, mpsc};
use std::thread;
use std::time::{Duration, Instant};

/// The PDF parsers write fragments of a broken file to the `log` facade. A
/// program that installs a logger must switch these targets off.
pub const LOG_TARGETS_TO_SILENCE: [&str; 2] = ["pdf_extract", "lopdf"];

const THREAD_NAME: &str = "karb-docs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pdf,
    Xlsx,
    Docx,
    /// Plain text, CSV, TSV or Markdown.
    Text,
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_input_bytes: usize,
    /// Everything compressed inside the file, once unpacked.
    pub max_unpacked_bytes: u64,
    /// PDF pages read; the rest is cut off.
    pub max_pages: usize,
    /// Spreadsheet rows read, over all sheets; the rest is cut off.
    pub max_rows: usize,
    /// Characters returned; the rest is cut off.
    pub max_output_chars: usize,
    pub max_time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 20 * 1024 * 1024,
            max_unpacked_bytes: 100 * 1024 * 1024,
            max_pages: 200,
            max_rows: 50_000,
            max_output_chars: 500_000,
            max_time: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub text: String,
    /// A limit cut the text short.
    pub truncated: bool,
    /// For a PDF; other kinds have no pages of their own.
    pub pages: Option<Pages>,
    /// What a reader of the text should know about what it holds.
    pub notes: Vec<Note>,
}

/// Something of the file that was left out, or that a person looking at the
/// file does not see and the text holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// PDF pages with no text, only a picture or a drawing: not read.
    PicturePages(usize),
    /// A PDF page that was read also holds a picture, whose words were not.
    PictureText,
    /// Word: not read.
    HeadersFooters,
    /// Word footnotes and endnotes: not read.
    Footnotes,
    /// Word: not read.
    Comments,
    /// Excel: read.
    HiddenSheets,
    /// Excel rows or columns: read.
    HiddenRows,
}

impl Note {
    pub fn persian(self) -> String {
        match self {
            Self::PicturePages(n) => {
                format!("{} صفحه عکس بود و خوانده نشد.", persian_number(n))
            }
            Self::PictureText => "نوشته‌های داخل عکس خوانده نمی‌شود.".to_owned(),
            Self::HeadersFooters => "سرصفحه و پاصفحه خوانده نشد.".to_owned(),
            Self::Footnotes => "پانویس‌ها خوانده نشد.".to_owned(),
            Self::Comments => "یادداشت‌های کنار متن خوانده نشد.".to_owned(),
            Self::HiddenSheets => "برگه‌های پنهان هم خوانده شد.".to_owned(),
            Self::HiddenRows => "ردیف‌ها یا ستون‌های پنهان هم خوانده شد.".to_owned(),
        }
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PicturePages(n) => {
                write!(f, "{n} page(s) were pictures only and were not read")
            }
            Self::PictureText => f.write_str("words inside pictures are not read"),
            Self::HeadersFooters => f.write_str("headers and footers were not read"),
            Self::Footnotes => f.write_str("footnotes were not read"),
            Self::Comments => f.write_str("comments were not read"),
            Self::HiddenSheets => f.write_str("hidden sheets were read too"),
            Self::HiddenRows => f.write_str("hidden rows or columns were read too"),
        }
    }
}

fn persian_number(n: usize) -> String {
    n.to_string()
        .bytes()
        .filter_map(|b| char::from_u32(u32::from('۰') + u32::from(b - b'0')))
        .collect()
}

/// How much of a paged file the text comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pages {
    /// Pages read, from the first; the last may be cut short.
    pub read: usize,
    pub total: usize,
}

/// Why a file gave no text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    UnpacksTooLarge,
    TooSlow,
    Protected,
    NoTextLayer,
    Unreadable,
    /// Not a kind of file that can be read.
    Unsupported,
    /// As many files as allowed are being read already.
    Busy,
    /// Not enough memory is free to read a file now.
    NoRoom,
    /// No file is read on this host.
    NotHere,
}

impl Refusal {
    pub fn persian(self) -> &'static str {
        match self {
            Self::TooLarge => "حجم این فایل از حد مجاز بیشتر است.",
            Self::UnpacksTooLarge => "محتوای فشردهٔ این فایل بیش از حد بزرگ است.",
            Self::TooSlow => "خواندن این فایل بیش از حد طول کشید.",
            Self::Protected => "این فایل رمز دارد. نسخهٔ بدون رمز آن را بفرستید.",
            Self::NoTextLayer => "این PDF تصویر است (اسکن) و متنی برای خواندن ندارد.",
            Self::Unreadable => "این فایل خراب است یا قابل خواندن نیست.",
            Self::Unsupported => "این نوع فایل خوانده نمی‌شود.",
            Self::NotHere => "خواندن سند روی این سرور ممکن نیست.",
            Self::NoRoom => "الان جای کافی برای خواندن فایل نیست. کمی بعد دوباره بفرستید.",
            Self::Busy => "الان فایل‌های دیگری در حال خواندن است. کمی بعد دوباره بفرستید.",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "This file is larger than the allowed size.",
            Self::UnpacksTooLarge => "The compressed content of this file is too large.",
            Self::TooSlow => "Reading this file took too long.",
            Self::Protected => {
                "This file is protected with a password. Send a copy without protection."
            }
            Self::NoTextLayer => "This PDF is a scan (pictures only) and has no text to read.",
            Self::Unreadable => "This file is damaged or cannot be read.",
            Self::Unsupported => "This kind of file cannot be read.",
            Self::NotHere => "Documents cannot be read on this server.",
            Self::NoRoom => "There is not enough free memory to read a file now. Try again later.",
            Self::Busy => "Other files are being read right now. Try again in a moment.",
        })
    }
}

impl std::error::Error for Refusal {}

/// The kind of a file, from its bytes; `name` only tells text files apart
/// from other bytes, and a protected Office file from an old one. A zip over
/// the default [`Limits::max_input_bytes`] is not opened: its name decides.
pub fn detect(bytes: &[u8], name: &str) -> Option<Kind> {
    let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    let extension = extension.as_deref();
    if bytes.starts_with(b"%PDF-") {
        return Some(Kind::Pdf);
    }
    if bytes.starts_with(b"PK\x03\x04") {
        let named = match extension {
            Some("docx") => Some(Kind::Docx),
            Some("xlsx") => Some(Kind::Xlsx),
            _ => None,
        };
        if bytes.len() > Limits::default().max_input_bytes {
            return named;
        }
        // A file cut short has lost its list of contents: its name still
        // says what it was, and reading it says it is damaged.
        return quietly(|| Ok(zipped::kind(bytes).unwrap_or(named)))
            .ok()
            .flatten();
    }
    // A password-protected DOCX or XLSX is an OLE container, not a zip.
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return match extension {
            Some("docx") => Some(Kind::Docx),
            Some("xlsx") => Some(Kind::Xlsx),
            _ => None,
        };
    }
    match extension {
        Some("txt" | "csv" | "tsv" | "md") if text::decode(bytes).is_some() => Some(Kind::Text),
        _ => None,
    }
}

pub fn extract(bytes: &[u8], kind: Kind, limits: &Limits) -> Result<Document, Refusal> {
    if bytes.len() > limits.max_input_bytes {
        return Err(Refusal::TooLarge);
    }
    let bytes = bytes.to_vec();
    let limits = *limits;
    on_a_clock(limits.max_time, move |deadline| {
        let mut out = Output::new(limits.max_output_chars, deadline);
        match kind {
            Kind::Pdf => pdf::read(&bytes, &limits, &mut out),
            Kind::Docx | Kind::Xlsx if !bytes.starts_with(b"PK") => {
                Err(if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
                    Refusal::Protected
                } else {
                    Refusal::Unreadable
                })
            }
            Kind::Docx => zipped::docx(&bytes, &limits, &mut out),
            Kind::Xlsx => zipped::xlsx(&bytes, &limits, &mut out),
            Kind::Text => text::read(&bytes, &mut out),
        }?;
        Ok(out.finish())
    })
}

/// Runs a parser on its own thread so the caller never waits past `max_time`.
fn on_a_clock<T: Send + 'static>(
    max_time: Duration,
    work: impl FnOnce(Instant) -> Result<T, Refusal> + Send + 'static,
) -> Result<T, Refusal> {
    silence_parser_panics();
    let deadline = Instant::now() + max_time;
    let (send, receive) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name(THREAD_NAME.into())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            let result = panic::catch_unwind(AssertUnwindSafe(|| work(deadline)));
            // The caller may have given up already.
            let _ = send.send(result.unwrap_or(Err(Refusal::Unreadable)));
        })
        .map_err(|_| Refusal::Unreadable)?;
    match receive.recv_timeout(max_time) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(Refusal::TooSlow),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(Refusal::Unreadable),
    }
}

fn quietly<T: Send>(work: impl FnOnce() -> Result<T, Refusal> + Send) -> Result<T, Refusal> {
    silence_parser_panics();
    thread::scope(|scope| {
        thread::Builder::new()
            .name(THREAD_NAME.into())
            .spawn_scoped(scope, work)
            .map_err(|_| Refusal::Unreadable)?
            .join()
            .unwrap_or(Err(Refusal::Unreadable))
    })
}

/// A panic message can quote the bytes that caused it, and the default hook
/// prints it before `catch_unwind` runs. Ours says nothing for reader threads.
fn silence_parser_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if thread::current().name() != Some(THREAD_NAME) {
                previous(info);
            }
        }));
    });
}

/// The text so far, held to the character limit and the deadline.
struct Output {
    text: String,
    room: usize,
    truncated: bool,
    pages: Option<Pages>,
    notes: Vec<Note>,
    deadline: Instant,
}

impl Output {
    fn new(max_chars: usize, deadline: Instant) -> Self {
        Self {
            text: String::new(),
            room: max_chars,
            truncated: false,
            pages: None,
            notes: Vec::new(),
            deadline,
        }
    }

    fn check_time(&self) -> Result<(), Refusal> {
        if Instant::now() >= self.deadline {
            return Err(Refusal::TooSlow);
        }
        Ok(())
    }

    /// `false` once nothing more fits: the reader should stop.
    fn push(&mut self, piece: &str) -> bool {
        // No control characters but the two that lay text out.
        for c in piece
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        {
            if self.room == 0 {
                self.truncated = true;
                return false;
            }
            self.text.push(c);
            self.room -= 1;
        }
        true
    }

    fn finish(self) -> Document {
        Document {
            text: self.text.trim_end().to_string(),
            truncated: self.truncated,
            pages: self.pages,
            notes: self.notes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_characters_are_dropped() {
        let got = extract(b"a\x07\r\nb\tc", Kind::Text, &Limits::default()).unwrap();
        assert_eq!(got.text, "a\nb\tc");
    }

    #[test]
    fn a_panicking_parser_is_a_refusal() {
        let got: Result<(), _> = on_a_clock(Duration::from_secs(5), |_| panic!("secret content"));
        assert_eq!(got, Err(Refusal::Unreadable));
    }

    #[test]
    fn a_stuck_parser_is_left_behind_at_the_deadline() {
        let started = Instant::now();
        let got = on_a_clock(Duration::from_millis(50), |_| {
            thread::sleep(Duration::from_secs(3));
            Ok(())
        });
        assert_eq!(got, Err(Refusal::TooSlow));
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
