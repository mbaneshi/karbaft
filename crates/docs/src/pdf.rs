//! PDF text. `pdf-extract` decodes the fonts; the order of the letters is
//! rebuilt here from their positions (see `rtl`). Before it runs, the file is
//! checked for what would crash it: compression bombs, pages that are their
//! own parents and drawings that draw themselves.

use std::io::{self, Read};

use flate2::read::{DeflateDecoder, ZlibDecoder};
use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream};
use pdf_extract::{MediaBox, OutputDev, OutputError, Transform};

use crate::rtl::{self, Glyph};
use crate::{Limits, Note, Output, Pages, Refusal};

const MAX_DEPTH: usize = 12;
/// Layers of compression looked through.
const MAX_LAYERS: usize = 4;

pub(crate) fn read(bytes: &[u8], limits: &Limits, out: &mut Output) -> Result<(), Refusal> {
    // Looked for in the raw bytes: the loader would otherwise unlock a file
    // with an empty password and unpack what cannot be measured first.
    if names_encryption(bytes) {
        return Err(Refusal::Protected);
    }
    measure_streams(bytes, limits, out)?;
    let mut doc = Document::load_mem(bytes).map_err(|_| Refusal::Unreadable)?;
    if doc.is_encrypted() {
        return Err(Refusal::Protected);
    }
    tame_streams(&mut doc, limits, out)?;
    spell_out_widths(&mut doc);
    rescale_type3_widths(&mut doc);
    spell_out_quotes(&mut doc, out)?;

    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err(Refusal::Unreadable);
    }
    let mut budget = limits.max_unpacked_bytes;
    let mut lines = Lines::default();
    let mut any_text = false;
    let mut pictures = 0;
    let mut picture_beside_text = false;
    for (index, (&number, &page)) in pages.iter().enumerate() {
        if index == limits.max_pages {
            out.truncated = true;
            break;
        }
        out.check_time()?;
        out.pages = Some(Pages {
            read: index + 1,
            total: pages.len(),
        });
        let resources = inherited_resources(&doc, page)?;
        let content = doc
            .get_page_content(page)
            .map_err(|_| Refusal::Unreadable)?;
        // A page that shows no text (a scan) is not handed on at all.
        let shows = walk(&doc, &content, resources, 0, &mut budget, out)?;
        if !shows.text {
            pictures += usize::from(shows.picture || shows.drawing);
            continue;
        }
        picture_beside_text |= shows.picture;
        lines.deadline = Some(out.deadline);
        lines.glyphs_left = limits.max_output_chars.saturating_mul(2);
        lines.cut = false;
        match pdf_extract::output_doc_page(&doc, &mut lines, number) {
            Ok(()) => {}
            Err(_) if lines.cut => out.truncated = true,
            Err(_) => {
                out.check_time()?;
                return Err(Refusal::Unreadable);
            }
        }
        for line in lines.take() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            any_text = true;
            if !(out.push(line) && out.push("\n")) {
                note_pictures(out, pictures, picture_beside_text);
                return Ok(());
            }
        }
    }
    note_pictures(out, pictures, picture_beside_text);
    if !any_text {
        return Err(Refusal::NoTextLayer);
    }
    Ok(())
}

fn note_pictures(out: &mut Output, pictures: usize, beside_text: bool) {
    if beside_text {
        out.notes.push(Note::PictureText);
    }
    if pictures > 0 {
        out.notes.push(Note::PicturePages(pictures));
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Whether the bytes hold `/Encrypt` followed by what a trailer gives it: a
/// reference or a dictionary. The name is read as the loader reads names, and
/// the word in running text is left alone.
fn names_encryption(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .enumerate()
        .any(|(at, &b)| b == b'/' && after_name(&bytes[at + 1..], b"Encrypt").is_some_and(is_value))
}

/// What follows `name` at the start of `rest`, any byte of it possibly written
/// as `#xx`.
fn after_name<'a>(mut rest: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let hex = |b: u8| char::from(b).to_digit(16);
    for &wanted in name {
        rest = match rest {
            [b'#', high, low, tail @ ..] if hex(*high)? * 16 + hex(*low)? == u32::from(wanted) => {
                tail
            }
            [b, tail @ ..] if *b == wanted => tail,
            _ => return None,
        };
    }
    // Anything else here makes it a longer name.
    match rest.first() {
        Some(&b) if b == b'#' || !(is_blank(b) || b"()<>[]{}/%".contains(&b)) => None,
        _ => Some(rest),
    }
}

/// `<<`, or `number number R`.
fn is_value(rest: &[u8]) -> bool {
    let rest = past_blanks(rest);
    if rest.starts_with(b"<<") {
        return true;
    }
    let number = |rest| {
        let tail = past_digits(rest);
        (tail.len() < rest.len()).then(|| past_blanks(tail))
    };
    number(rest)
        .and_then(number)
        .is_some_and(|rest| rest.starts_with(b"R"))
}

fn past_digits(rest: &[u8]) -> &[u8] {
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    &rest[digits..]
}

fn is_blank(b: u8) -> bool {
    b" \t\n\r\0\x0C".contains(&b)
}

/// Past white space and comments.
fn past_blanks(mut rest: &[u8]) -> &[u8] {
    loop {
        match rest {
            [b, tail @ ..] if is_blank(*b) => rest = tail,
            [b'%', tail @ ..] => {
                let end = tail.iter().position(|b| matches!(b, b'\r' | b'\n'));
                rest = &tail[end.unwrap_or(tail.len())..];
            }
            _ => return rest,
        }
    }
}

/// Unpacks every `stream` in the raw file to nowhere and counts, before the
/// loader (which unpacks some of them itself, with no limit) sees the file.
fn measure_streams(bytes: &[u8], limits: &Limits, out: &Output) -> Result<(), Refusal> {
    let mut left = limits.max_unpacked_bytes;
    let mut from = 0;
    while let Some(at) = find(&bytes[from..], b"stream") {
        out.check_time()?;
        from += at + b"stream".len();
        // As the loader does: spaces and tabs, then one end of line.
        let mut rest = &bytes[from..];
        while let [b' ' | b'\t', tail @ ..] = rest {
            rest = tail;
        }
        let data = match rest {
            [b'\r', b'\n', data @ ..] | [b'\n' | b'\r', data @ ..] => data,
            _ => continue,
        };
        measure(data, 0, &mut left)?;
    }
    Ok(())
}

fn measure(data: &[u8], layer: usize, left: &mut u64) -> Result<(), Refusal> {
    // As the loader does: zlib first, then raw deflate past a bad header.
    let mut inner = Vec::new();
    let mut got = drain(ZlibDecoder::new(data), left, &mut inner)?;
    if got == 0 && data.len() > 2 {
        got = drain(DeflateDecoder::new(&data[2..]), left, &mut inner)?;
    }
    if got > 0 && layer < MAX_LAYERS && inner.first() == Some(&0x78) {
        measure(&inner, layer + 1, left)?;
    }
    Ok(())
}

/// Reads to the end or to the first error, charging `left`; keeps the output
/// only when it looks compressed again.
fn drain(mut from: impl Read, left: &mut u64, keep: &mut Vec<u8>) -> Result<u64, Refusal> {
    let mut buffer = [0; 16 * 1024];
    let mut total = 0;
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) | Err(_) => return Ok(total),
            Ok(read) => read,
        };
        *left = left
            .checked_sub(read as u64)
            .ok_or(Refusal::UnpacksTooLarge)?;
        if (total == 0 && buffer[0] == 0x78) || !keep.is_empty() {
            keep.extend_from_slice(&buffer[..read]);
        }
        total += read as u64;
    }
}

/// Empties the pictures (no text in them, and the parser would read them as
/// drawing commands) and checks the filter chains the raw scan cannot see.
fn tame_streams(doc: &mut Document, limits: &Limits, out: &Output) -> Result<(), Refusal> {
    let mut left = limits.max_unpacked_bytes;
    for object in doc.objects.values_mut() {
        let Object::Stream(stream) = object else {
            continue;
        };
        out.check_time()?;
        if stream
            .dict
            .get(b"Subtype")
            .and_then(Object::as_name)
            .is_ok_and(|name| name == b"Image")
        {
            stream.dict.remove(b"Filter");
            stream.dict.remove(b"DecodeParms");
            stream.set_content(Vec::new());
            continue;
        }
        check_filters(stream, &mut left)?;
    }
    Ok(())
}

/// `pdf-extract` 0.12 ignores the `first last width` form of a font's width
/// list, which browsers use; every such glyph then has no width, and words
/// break apart. Rewritten as `first [width ...]`, which it does read.
fn spell_out_widths(doc: &mut Document) {
    const MAX_GLYPHS: i64 = 65_536;
    let rewritten: Vec<(ObjectId, Vec<Object>)> = doc
        .objects
        .iter()
        .filter_map(|(&id, object)| {
            let list = object.as_dict().ok()?.get_deref(b"W", doc).ok()?;
            let mut rest = list.as_array().ok()?.as_slice();
            let mut spelled = Vec::new();
            let mut left = MAX_GLYPHS;
            loop {
                match rest {
                    [first, widths @ Object::Array(_), tail @ ..] => {
                        spelled.extend([first.clone(), widths.clone()]);
                        rest = tail;
                    }
                    [
                        Object::Integer(first),
                        Object::Integer(last),
                        width,
                        tail @ ..,
                    ] => {
                        let count = last.checked_sub(*first)?.checked_add(1)?;
                        left = left.checked_sub(count).filter(|_| count > 0)?;
                        let widths = vec![width.clone(); count as usize];
                        spelled.extend([Object::Integer(*first), Object::Array(widths)]);
                        rest = tail;
                    }
                    [] => return Some((id, spelled)),
                    // Malformed: the parser would index past the end.
                    _ => return None,
                }
            }
        })
        .collect();
    for (id, widths) in rewritten {
        if let Ok(font) = doc.get_dictionary_mut(id) {
            font.set("W", widths);
        }
    }
}

/// `pdf-extract` 0.12 skips `'` and `"`, which move to the next line and show
/// a string. Rewritten as the operators they stand for, which it does read.
fn spell_out_quotes(doc: &mut Document, out: &Output) -> Result<(), Refusal> {
    let forms: Vec<ObjectId> = doc
        .objects
        .iter()
        .filter(|(_, object)| {
            object.as_stream().is_ok_and(|s| {
                s.dict
                    .get(b"Subtype")
                    .and_then(Object::as_name)
                    .is_ok_and(|name| name == b"Form")
            })
        })
        .map(|(&id, _)| id)
        .collect();
    for id in forms {
        out.check_time()?;
        let Ok(Object::Stream(stream)) = doc.get_object_mut(id) else {
            continue;
        };
        let plain = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        if let Some(rewritten) = without_quotes(&plain)? {
            stream.set_plain_content(rewritten);
        }
    }
    let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for page in pages {
        out.check_time()?;
        let content = doc
            .get_page_content(page)
            .map_err(|_| Refusal::Unreadable)?;
        if let Some(rewritten) = without_quotes(&content)? {
            doc.change_page_content(page, rewritten)
                .map_err(|_| Refusal::Unreadable)?;
        }
    }
    Ok(())
}

/// The content with every `'` and `"` spelled out, or `None` without any.
fn without_quotes(content: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
    // Most content has neither byte, and is left as it is.
    if !content.iter().any(|b| matches!(b, b'\'' | b'"')) {
        return Ok(None);
    }
    let content = Content::decode(content).map_err(|_| Refusal::Unreadable)?;
    let mut operations = Vec::with_capacity(content.operations.len());
    let mut found = false;
    for operation in content.operations {
        let next_line = || Operation::new("T*", Vec::new());
        match (operation.operator.as_str(), operation.operands.as_slice()) {
            ("'", [text]) => {
                operations.push(next_line());
                operations.push(Operation::new("Tj", vec![text.clone()]));
                found = true;
            }
            ("\"", [word, letter, text]) => {
                operations.push(Operation::new("Tw", vec![word.clone()]));
                operations.push(Operation::new("Tc", vec![letter.clone()]));
                operations.push(next_line());
                operations.push(Operation::new("Tj", vec![text.clone()]));
                found = true;
            }
            _ => operations.push(operation),
        }
    }
    if !found {
        return Ok(None);
    }
    Content { operations }
        .encode()
        .map(Some)
        .map_err(|_| Refusal::Unreadable)
}

/// A Type3 font measures in its own units (`FontMatrix`), which `pdf-extract`
/// takes for thousandths. Browsers write variable fonts this way, with 2048
/// units, so every glyph came out twice as wide.
fn rescale_type3_widths(doc: &mut Document) {
    let rewritten: Vec<(ObjectId, Vec<Object>)> = doc
        .objects
        .iter()
        .filter_map(|(&id, object)| {
            let font = object.as_dict().ok()?;
            if font.get(b"Subtype").and_then(Object::as_name).ok()? != b"Type3" {
                return None;
            }
            let matrix = font.get_deref(b"FontMatrix", doc).ok()?.as_array().ok()?;
            let scale = matrix.first()?.as_float().ok()? * 1000.0;
            let widths = font.get_deref(b"Widths", doc).ok()?.as_array().ok()?;
            let widths = widths
                .iter()
                .map(|w| w.as_float().map(|w| Object::Real(w * scale)))
                .collect::<Result<_, _>>()
                .ok()?;
            Some((id, widths))
        })
        .collect();
    for (id, widths) in rewritten {
        if let Ok(font) = doc.get_dictionary_mut(id) {
            font.set("Widths", widths);
        }
    }
}

fn check_filters(stream: &Stream, left: &mut u64) -> Result<(), Refusal> {
    let Ok(filters) = stream.filters() else {
        return Ok(());
    };
    match filters.as_slice() {
        // Unpacked by the raw scan already.
        [] | [b"FlateDecode"] => Ok(()),
        [b"ASCII85Decode", b"FlateDecode"] => {
            let mut outer = stream.clone();
            outer
                .dict
                .set("Filter", Object::Name(b"ASCII85Decode".to_vec()));
            let packed = outer
                .decompressed_content()
                .map_err(|_| Refusal::Unreadable)?;
            measure(&packed, 0, left)
        }
        // LZW and stacked compression cannot be bounded here.
        chain
            if chain
                .iter()
                .enumerate()
                .any(|(i, f)| *f == b"LZWDecode" || (i > 0 && *f == b"FlateDecode")) =>
        {
            Err(Refusal::Unreadable)
        }
        _ => Ok(()),
    }
}

fn dictionary<'a>(doc: &'a Document, holder: &'a Dictionary, key: &[u8]) -> Option<&'a Dictionary> {
    holder.get_deref(key, doc).and_then(Object::as_dict).ok()
}

/// The page's resources, its own or a parent's. The climb is bounded: a page
/// tree that loops would recurse in the parser until the process died.
fn inherited_resources(doc: &Document, page: ObjectId) -> Result<Option<&Dictionary>, Refusal> {
    let mut node = doc.get_dictionary(page).map_err(|_| Refusal::Unreadable)?;
    let mut resources = None;
    for _ in 0..64 {
        resources = resources.or_else(|| dictionary(doc, node, b"Resources"));
        let Ok(parent) = node.get(b"Parent").and_then(Object::as_reference) else {
            return Ok(resources);
        };
        let Ok(parent) = doc.get_dictionary(parent) else {
            return Ok(resources);
        };
        node = parent;
    }
    Err(Refusal::Unreadable)
}

/// What a page puts on paper.
#[derive(Default, Clone, Copy)]
struct Shows {
    text: bool,
    picture: bool,
    /// Lines and fills.
    drawing: bool,
}

/// Follows every `Do` the way the parser will, with a depth and a size limit,
/// and says whether any text or drawing is shown.
fn walk<'a>(
    doc: &'a Document,
    content: &[u8],
    resources: Option<&'a Dictionary>,
    depth: usize,
    budget: &mut u64,
    out: &Output,
) -> Result<Shows, Refusal> {
    out.check_time()?;
    if depth > MAX_DEPTH {
        return Err(Refusal::Unreadable);
    }
    *budget = budget
        .checked_sub(content.len() as u64)
        .ok_or(Refusal::UnpacksTooLarge)?;
    let content = Content::decode(content).map_err(|_| Refusal::Unreadable)?;
    let mut shows = Shows::default();
    for operation in content.operations {
        match operation.operator.as_str() {
            "Tj" | "TJ" | "'" | "\"" => shows.text = true,
            "BI" => shows.picture = true,
            "f" | "F" | "f*" | "S" | "s" | "B" | "B*" | "b" | "b*" | "sh" => {
                shows.drawing = true;
            }
            "Do" => {
                let Some(form) = operation
                    .operands
                    .first()
                    .and_then(|name| name.as_name().ok())
                    .and_then(|name| {
                        dictionary(doc, resources?, b"XObject")?
                            .get_deref(name, doc)
                            .and_then(Object::as_stream)
                            .ok()
                    })
                else {
                    return Err(Refusal::Unreadable);
                };
                if form
                    .dict
                    .get(b"Subtype")
                    .and_then(Object::as_name)
                    .is_ok_and(|name| name == b"Image")
                {
                    shows.picture = true;
                    continue;
                }
                let own = dictionary(doc, &form.dict, b"Resources").or(resources);
                let inner = if form.filters().is_ok() {
                    form.decompressed_content()
                        .unwrap_or_else(|_| form.content.clone())
                } else {
                    form.content.clone()
                };
                let within = walk(doc, &inner, own, depth + 1, budget, out)?;
                shows.text |= within.text;
                shows.picture |= within.picture;
                shows.drawing |= within.drawing;
            }
            _ => {}
        }
    }
    Ok(shows)
}

/// Collects the glyphs of a page, one line per baseline.
#[derive(Default)]
struct Lines {
    done: Vec<String>,
    glyphs: Vec<Glyph>,
    baseline: f64,
    glyphs_left: usize,
    cut: bool,
    deadline: Option<std::time::Instant>,
}

impl Lines {
    fn end_of_baseline(&mut self) {
        if !self.glyphs.is_empty() {
            self.done.push(rtl::line(std::mem::take(&mut self.glyphs)));
        }
    }

    fn take(&mut self) -> Vec<String> {
        self.end_of_baseline();
        std::mem::take(&mut self.done)
    }

    fn stop() -> OutputError {
        OutputError::IoError(io::Error::other("stopped"))
    }
}

impl OutputDev for Lines {
    fn begin_page(
        &mut self,
        _: u32,
        _: &MediaBox,
        _: Option<(f64, f64, f64, f64)>,
    ) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn output_character(
        &mut self,
        trm: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        text: &str,
    ) -> Result<(), OutputError> {
        if self
            .deadline
            .is_some_and(|d| std::time::Instant::now() >= d)
        {
            return Err(Self::stop());
        }
        if self.glyphs_left == 0 {
            self.cut = true;
            return Err(Self::stop());
        }
        self.glyphs_left -= 1;
        let size = (trm.m21.hypot(trm.m22) * font_size).abs();
        let advance = (trm.m11.hypot(trm.m12) * width * font_size).abs();
        let (x, y) = (trm.m31, trm.m32);
        if (y - self.baseline).abs() > size * 0.4 {
            self.end_of_baseline();
        }
        // A vowel mark is raised or lowered without starting a new line.
        if self.glyphs.is_empty() {
            self.baseline = y;
        }
        self.glyphs.push(Glyph {
            x,
            advance,
            size,
            text: text.to_string(),
        });
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
}
