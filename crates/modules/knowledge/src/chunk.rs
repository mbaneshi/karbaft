//! Paragraph chunking. Paragraphs (split on blank lines) are packed into
//! chunks of at most [`MAX_CHARS`] characters; a paragraph longer than that
//! is cut at whitespace into windows that overlap by [`OVERLAP_CHARS`].
//! Every chunk is a verbatim slice of the original (`start..end`, bytes).

pub const MAX_CHARS: usize = 800;
pub const OVERLAP_CHARS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    /// Byte range in the original text.
    pub start: usize,
    pub end: usize,
}

impl Chunk {
    pub fn text<'a>(&self, original: &'a str) -> &'a str {
        &original[self.start..self.end]
    }
}

/// Byte ranges of the non-empty paragraphs, trimmed.
fn paragraphs(s: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut last_end = 0;
    let mut offset = 0;
    for line in s.split_inclusive('\n') {
        let blank = line.trim().is_empty();
        if blank {
            if let Some(st) = start.take() {
                out.push((st, last_end));
            }
        } else {
            let lead = line.len() - line.trim_start().len();
            if start.is_none() {
                start = Some(offset + lead);
            }
            last_end = offset + line.trim_end().len();
        }
        offset += line.len();
    }
    if let Some(st) = start {
        out.push((st, last_end));
    }
    out
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// Cuts one long paragraph `s[start..end]` into overlapping windows.
fn windows(s: &str, start: usize, end: usize, out: &mut Vec<Chunk>) {
    let mut from = start;
    loop {
        let rest = &s[from..end];
        if chars(rest) <= MAX_CHARS {
            out.push(Chunk { start: from, end });
            return;
        }
        // byte index just past MAX_CHARS characters
        let limit = from
            + rest
                .char_indices()
                .nth(MAX_CHARS)
                .map_or(rest.len(), |(i, _)| i);
        let window = &s[from..limit];
        // cut at the last whitespace in the second half, else hard cut
        let cut = window
            .char_indices()
            .rev()
            .find(|&(i, c)| c.is_whitespace() && chars(&window[..i]) > MAX_CHARS / 2)
            .map_or(limit, |(i, _)| from + i);
        out.push(Chunk {
            start: from,
            end: s[from..cut].trim_end().len() + from,
        });
        // step back OVERLAP_CHARS characters, then forward to a word start
        let piece = &s[from..cut];
        let n = chars(piece);
        let back = piece
            .char_indices()
            .nth(n.saturating_sub(OVERLAP_CHARS))
            .map_or(cut, |(i, _)| from + i);
        let next = s[back..cut]
            .char_indices()
            .find(|&(_, c)| c.is_whitespace())
            .map_or(cut, |(i, _)| back + i);
        let next = next + (s[next..end].len() - s[next..end].trim_start().len());
        // always move forward
        from = if next > from { next } else { cut };
    }
}

/// The chunks of `s`, in order.
pub fn chunk(s: &str) -> Vec<Chunk> {
    let mut out = Vec::new();
    let mut cur: Option<(usize, usize)> = None;
    for (ps, pe) in paragraphs(s) {
        if chars(&s[ps..pe]) > MAX_CHARS {
            if let Some((cs, ce)) = cur.take() {
                out.push(Chunk { start: cs, end: ce });
            }
            windows(s, ps, pe, &mut out);
            continue;
        }
        cur = match cur {
            Some((cs, _)) if chars(&s[cs..pe]) <= MAX_CHARS => Some((cs, pe)),
            Some((cs, ce)) => {
                out.push(Chunk { start: cs, end: ce });
                Some((ps, pe))
            }
            None => Some((ps, pe)),
        };
    }
    if let Some((cs, ce)) = cur {
        out.push(Chunk { start: cs, end: ce });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_paragraphs_are_packed() {
        let s = "بند یک.\n\nبند دو.\n\n\nبند سه.";
        let c = chunk(s);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].text(s), s);
    }

    #[test]
    fn paragraphs_split_when_full() {
        let p = "واژه ".repeat(100); // 500 chars
        let s = format!("{p}\n\n{p}\n\n{p}");
        let c = chunk(&s);
        assert_eq!(c.len(), 3);
        for ch in &c {
            assert!(chars(ch.text(&s)) <= MAX_CHARS);
            assert!(!ch.text(&s).starts_with(char::is_whitespace));
        }
    }

    #[test]
    fn long_paragraph_windows_overlap_and_cover() {
        let s: String = (0..600).map(|i| format!("w{i} ")).collect();
        let s = s.trim_end().to_owned();
        let c = chunk(&s);
        assert!(c.len() > 1);
        assert_eq!(c[0].start, 0);
        assert_eq!(c.last().unwrap().end, s.len());
        for pair in c.windows(2) {
            assert!(pair[1].start < pair[0].end, "windows overlap");
            assert!(pair[1].start > pair[0].start, "always forward");
        }
        for ch in &c {
            assert!(chars(ch.text(&s)) <= MAX_CHARS);
        }
    }

    #[test]
    fn no_whitespace_is_hard_cut() {
        let s = "ا".repeat(2000);
        let c = chunk(&s);
        assert!(c.len() >= 3);
        assert_eq!(c.last().unwrap().end, s.len());
    }

    #[test]
    fn empty_text_has_no_chunks() {
        assert!(chunk("  \n\n ").is_empty());
    }
}
