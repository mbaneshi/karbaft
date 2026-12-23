//! DOCX and XLSX: both are zip files of XML.

use std::io::{BufRead, BufReader, Cursor, Read};

use calamine::{DataRef, Reader as _, SheetVisible, Xlsx};
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::{Kind, Limits, Note, Output, Refusal};

const MAX_ENTRIES: usize = 10_000;
/// Empty columns kept between two cells of a row.
const MAX_GAP: u32 = 32;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

/// `None` when the zip cannot be opened at all.
pub(crate) fn kind(bytes: &[u8]) -> Option<Option<Kind>> {
    let zip = ZipArchive::new(Cursor::new(bytes)).ok()?;
    Some(if zip.index_for_name("word/document.xml").is_some() {
        Some(Kind::Docx)
    } else if zip.index_for_name("xl/workbook.xml").is_some() {
        Some(Kind::Xlsx)
    } else {
        None
    })
}

/// Unpacks every entry to nowhere and counts. The sizes a zip declares about
/// itself are not believed, and this runs before any parser allocates.
fn open<'a>(bytes: &'a [u8], limits: &Limits, out: &Output) -> Result<Archive<'a>, Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| Refusal::Unreadable)?;
    if zip.len() > MAX_ENTRIES {
        return Err(Refusal::UnpacksTooLarge);
    }
    let mut left = limits.max_unpacked_bytes;
    let mut buffer = vec![0; 64 * 1024];
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| match error {
            zip::result::ZipError::UnsupportedArchive(why)
                if why == zip::result::ZipError::PASSWORD_REQUIRED =>
            {
                Refusal::Protected
            }
            _ => Refusal::Unreadable,
        })?;
        loop {
            out.check_time()?;
            let read = entry.read(&mut buffer).map_err(|_| Refusal::Unreadable)?;
            if read == 0 {
                break;
            }
            left = left
                .checked_sub(read as u64)
                .ok_or(Refusal::UnpacksTooLarge)?;
        }
    }
    Ok(zip)
}

fn entry_names(zip: &Archive) -> Vec<String> {
    zip.file_names()
        .filter_map(Result::ok)
        .map(|name| name.into_owned())
        .collect()
}

/// The notes for the parts of a Word file that hold words and are not read.
fn unread_parts(zip: &mut Archive, out: &mut Output) -> Result<(), Refusal> {
    let names = entry_names(zip);
    let kinds: [(Note, &[&str]); 3] = [
        (Note::HeadersFooters, &["word/header", "word/footer"]),
        (Note::Footnotes, &["word/footnotes", "word/endnotes"]),
        (Note::Comments, &["word/comments"]),
    ];
    for (note, starts) in kinds {
        for name in names
            .iter()
            .filter(|n| n.ends_with(".xml") && starts.iter().any(|s| n.starts_with(s)))
        {
            let part = zip.by_name(name).map_err(|_| Refusal::Unreadable)?;
            if has_words(BufReader::new(part), out)? {
                out.notes.push(note);
                break;
            }
        }
    }
    Ok(())
}

/// Whether any `t` element holds more than space. A part that cannot be
/// parsed counts as holding some.
fn has_words(part: impl BufRead, out: &Output) -> Result<bool, Refusal> {
    let mut reader = quick_xml::Reader::from_reader(part);
    let mut buffer = Vec::new();
    let mut in_text = false;
    loop {
        out.check_time()?;
        buffer.clear();
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(e)) => in_text = e.local_name().as_ref() == "t",
            Ok(Event::End(_)) => in_text = false,
            Ok(Event::Text(e)) if in_text && !e.to_string().trim().is_empty() => return Ok(true),
            Ok(Event::CData(_) | Event::GeneralRef(_)) if in_text => return Ok(true),
            Ok(Event::Eof) => return Ok(false),
            Ok(_) => {}
            Err(_) => return Ok(true),
        }
    }
}

/// Whether a sheet has a hidden row or column.
fn has_hidden(part: impl BufRead, out: &Output) -> Result<bool, Refusal> {
    let mut reader = quick_xml::Reader::from_reader(part);
    let mut buffer = Vec::new();
    loop {
        out.check_time()?;
        buffer.clear();
        let element = match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(e) | Event::Empty(e)) => e,
            Ok(Event::Eof) | Err(_) => return Ok(false),
            Ok(_) => continue,
        };
        if matches!(element.local_name().as_ref(), "row" | "col")
            && element.attributes().flatten().any(|a| {
                a.key.local_name().as_ref() == "hidden" && matches!(&*a.value, "1" | "true")
            })
        {
            return Ok(true);
        }
    }
}

fn hidden_rows(bytes: &[u8], out: &mut Output) -> Result<(), Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| Refusal::Unreadable)?;
    let sheets = entry_names(&zip)
        .into_iter()
        .filter(|n| n.starts_with("xl/worksheets/") && n.ends_with(".xml"));
    for name in sheets {
        let part = zip.by_name(&name).map_err(|_| Refusal::Unreadable)?;
        if has_hidden(BufReader::new(part), out)? {
            out.notes.push(Note::HiddenRows);
            break;
        }
    }
    Ok(())
}

/// Paragraphs, tabs and table rows of the body. Headers, footers, footnotes
/// and comments are not read, and are said in the notes.
pub(crate) fn docx(bytes: &[u8], limits: &Limits, out: &mut Output) -> Result<(), Refusal> {
    let mut zip = open(bytes, limits, out)?;
    unread_parts(&mut zip, out)?;
    let mut xml = String::new();
    zip.by_name("word/document.xml")
        .map_err(|_| Refusal::Unreadable)?
        .read_to_string(&mut xml)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::OutOfMemory => Refusal::NoRoom,
            _ => Refusal::Unreadable,
        })?;

    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut in_text = false;
    let mut in_cell = 0usize;
    // A text box is written twice, the second time inside `mc:Fallback`.
    let mut fallback = 0usize;
    let mut open_elements = 0usize;
    loop {
        out.check_time()?;
        let event = reader.read_event().map_err(|_| Refusal::Unreadable)?;
        let piece: Option<String> = match event {
            Event::Start(e) => {
                open_elements += 1;
                match e.local_name().as_ref() {
                    "t" => in_text = true,
                    "tc" => in_cell += 1,
                    "Fallback" => fallback += 1,
                    _ => {}
                }
                None
            }
            Event::Empty(e) => match e.local_name().as_ref() {
                "tab" => Some("\t".into()),
                "br" | "cr" => Some("\n".into()),
                _ => None,
            },
            Event::End(e) => {
                open_elements = open_elements.saturating_sub(1);
                match e.local_name().as_ref() {
                    "t" => {
                        in_text = false;
                        None
                    }
                    "p" => Some(if in_cell > 0 { " " } else { "\n" }.into()),
                    "tc" => {
                        in_cell = in_cell.saturating_sub(1);
                        // The last paragraph of the cell left a space behind.
                        if out.text.ends_with(' ') {
                            out.text.pop();
                            out.room += 1;
                        }
                        Some("\t".into())
                    }
                    "tr" => {
                        if out.text.ends_with('\t') {
                            out.text.pop();
                            out.room += 1;
                        }
                        Some("\n".into())
                    }
                    "Fallback" => {
                        fallback = fallback.saturating_sub(1);
                        None
                    }
                    _ => None,
                }
            }
            Event::Text(e) if in_text => Some(e.to_string()),
            Event::CData(e) if in_text => Some(e.to_string()),
            // Only the five XML entities and character references. Anything a
            // DTD declares stays unresolved.
            Event::GeneralRef(e) if in_text => match e.resolve_char_ref() {
                Ok(Some(c)) => Some(c.to_string()),
                _ => quick_xml::escape::resolve_predefined_entity(&e).map(str::to_string),
            },
            Event::Eof => break,
            _ => None,
        };
        if let Some(piece) = piece
            && fallback == 0
            && !out.push(&piece)
        {
            return Ok(());
        }
    }
    if open_elements != 0 {
        return Err(Refusal::Unreadable);
    }
    Ok(())
}

/// Cell by cell, never as a dense grid: two cells at opposite corners of a
/// sheet would otherwise ask for billions of empty ones. Formulas give their
/// saved value; nothing is calculated.
pub(crate) fn xlsx(bytes: &[u8], limits: &Limits, out: &mut Output) -> Result<(), Refusal> {
    open(bytes, limits, out)?;
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| Refusal::Unreadable)?;
    hidden_rows(bytes, out)?;
    let hidden: Vec<String> = book
        .sheets_metadata()
        .iter()
        .filter(|s| !matches!(s.visible, SheetVisible::Visible))
        .map(|s| s.name.clone())
        .collect();
    let sheets = book.sheet_names();
    let mut rows = 0;
    for name in &sheets {
        out.check_time()?;
        // Chart sheets have no cells.
        let Ok(mut cells) = book.worksheet_cells_reader(name) else {
            continue;
        };
        if sheets.len() > 1 && !(out.push("# ") && out.push(name) && out.push("\n")) {
            return Ok(());
        }
        let mut at: Option<(u32, u32)> = None;
        while let Some(cell) = cells.next_cell().map_err(|_| Refusal::Unreadable)? {
            out.check_time()?;
            let value = match cell.get_value() {
                DataRef::Empty | DataRef::Error(_) => continue,
                DataRef::String(s) => s.clone(),
                DataRef::SharedString(s) => (*s).to_string(),
                DataRef::DateTime(date) if date.is_datetime() => {
                    let (y, m, d, h, min, s, _) = date.to_ymd_hms_milli();
                    if (h, min, s) == (0, 0, 0) {
                        format!("{y:04}-{m:02}-{d:02}")
                    } else {
                        format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}")
                    }
                }
                DataRef::DateTime(duration) => duration.as_f64().to_string(),
                DataRef::Int(n) => n.to_string(),
                DataRef::Float(n) => n.to_string(),
                DataRef::Bool(b) => b.to_string(),
                DataRef::DateTimeIso(s) | DataRef::DurationIso(s) => s.clone(),
            };
            let (row, column) = cell.get_position();
            let gap = match at {
                Some((last_row, last_column)) if last_row == row => {
                    "\t".repeat(column.saturating_sub(last_column).clamp(1, MAX_GAP) as usize)
                }
                previous => {
                    if rows == limits.max_rows {
                        out.truncated = true;
                        return Ok(());
                    }
                    rows += 1;
                    let newline = if previous.is_some() { "\n" } else { "" };
                    format!("{newline}{}", "\t".repeat(column.min(MAX_GAP) as usize))
                }
            };
            at = Some((row, column));
            if hidden.contains(name) && !out.notes.contains(&Note::HiddenSheets) {
                out.notes.push(Note::HiddenSheets);
            }
            if !(out.push(&gap) && out.push(&value)) {
                return Ok(());
            }
        }
        if at.is_some() && !out.push("\n") {
            return Ok(());
        }
    }
    Ok(())
}
