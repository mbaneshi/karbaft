//! DOCX and XLSX: both are zip files of XML.

use std::io::{Cursor, Read};

use calamine::{DataRef, Reader as _, Xlsx};
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::{Kind, Limits, Output, Refusal};

const MAX_ENTRIES: usize = 10_000;
/// Empty columns kept between two cells of a row.
const MAX_GAP: u32 = 32;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

pub(crate) fn kind(bytes: &[u8]) -> Option<Kind> {
    let zip = ZipArchive::new(Cursor::new(bytes)).ok()?;
    if zip.index_for_name("word/document.xml").is_some() {
        Some(Kind::Docx)
    } else if zip.index_for_name("xl/workbook.xml").is_some() {
        Some(Kind::Xlsx)
    } else {
        None
    }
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

/// Paragraphs, tabs and table rows of the body. Headers, footers, footnotes
/// and comments are not read.
pub(crate) fn docx(bytes: &[u8], limits: &Limits, out: &mut Output) -> Result<(), Refusal> {
    let mut zip = open(bytes, limits, out)?;
    let mut xml = String::new();
    zip.by_name("word/document.xml")
        .map_err(|_| Refusal::Unreadable)?
        .read_to_string(&mut xml)
        .map_err(|_| Refusal::Unreadable)?;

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
