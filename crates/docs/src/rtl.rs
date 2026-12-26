//! Right-to-left text out of a PDF.
//!
//! A PDF stores glyphs at positions, not sentences. Depending on the program
//! that wrote it, the letters sit in the stream in reading order or in screen
//! order, as base letters or as presentation forms (the joined shapes). So the
//! stream order is ignored: glyphs are sorted by where they sit, read as a
//! bidirectional line, and the shapes folded back to base letters.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// One glyph on a line: left edge, advance, font size and its text.
pub(crate) struct Glyph {
    pub x: f64,
    pub advance: f64,
    pub size: f64,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Rtl,
    /// Latin and other left-to-right letters.
    Ltr,
    /// Digits of any script read left to right, but do not set the direction.
    Number,
    Neutral,
}

fn direction(text: &str) -> Direction {
    for c in text.chars() {
        // A percent sign stays with its number.
        if c.is_numeric() || matches!(c, '%' | '٪') {
            return Direction::Number;
        }
        if matches!(c, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}')
            && c.is_alphabetic()
        {
            return Direction::Rtl;
        }
        if c.is_alphabetic() {
            return Direction::Ltr;
        }
    }
    Direction::Neutral
}

fn mirrored(text: String) -> String {
    text.chars()
        .map(|c| match c {
            '(' => ')',
            ')' => '(',
            '[' => ']',
            ']' => '[',
            '{' => '}',
            '}' => '{',
            '<' => '>',
            '>' => '<',
            '«' => '»',
            '»' => '«',
            other => other,
        })
        .collect()
}

/// Whether the neutrals between a left-to-right run and what follows it on
/// screen belong to the run (the Unicode bidirectional rules, run backwards).
fn joins(gap: &[(String, Direction)], next: Direction, has_letter: bool) -> bool {
    if gap.is_empty() || next == Direction::Ltr {
        return true;
    }
    if has_letter {
        // «KB 2» is one run; a bracket before a number ends it.
        !gap.iter().any(|(t, _)| t.contains(['(', ')', '[', ']']))
    } else {
        // Between two numbers only a separator, as in a date or a price.
        matches!(gap, [(t, _)] if matches!(t.as_str(), "/" | "." | "," | ":" | "-" | "+" | "٫" | "٬" | "،"))
    }
}

/// Presentation forms back to the letters they are shapes of.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\u{FB00}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}') {
            // Isolated vowel marks decompose to a space plus the mark.
            out.extend(std::iter::once(c).nfkc().filter(|c| *c != ' '));
        } else {
            out.push(c);
        }
    }
    out
}

/// A line's glyphs, in any order, as the text a reader would read.
pub(crate) fn line(mut glyphs: Vec<Glyph>) -> String {
    // Shapes become letters first, so a shaped vowel mark is seen as a mark.
    for glyph in &mut glyphs {
        glyph.text = fold(&glyph.text);
        // Some fonts name a mark U+0000.
        glyph.text.retain(|c| !c.is_control());
    }
    glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));

    glyphs.retain(|g| !g.text.is_empty());

    // Vowel marks travel with the letter they sit on: the closest one that is
    // not a space. A mark often starts a little left of its letter.
    let (marks, mut bases): (Vec<Glyph>, Vec<Glyph>) = glyphs
        .into_iter()
        .partition(|g| g.text.chars().all(is_combining_mark));
    for mark in marks {
        let at = bases.partition_point(|b| b.x <= mark.x + 0.01);
        let from = at.saturating_sub(2);
        let to = (at + 2).min(bases.len());
        let distance = |b: &Glyph| (b.x - mark.x).max(mark.x - b.x - b.advance).max(0.0);
        let closest = (from..to)
            .filter(|&i| !bases[i].text.trim().is_empty())
            // On a tie the letter to the right wins: the mark leads it.
            .rev()
            .min_by(|&i, &j| distance(&bases[i]).total_cmp(&distance(&bases[j])));
        match closest {
            Some(i) => bases[i].text.push_str(&mark.text),
            None => bases.push(mark),
        }
    }

    // In screen order, with a space wherever there is a visible gap.
    let mut atoms: Vec<(String, Direction)> = Vec::with_capacity(bases.len());
    let mut end: Option<f64> = None;
    for glyph in bases {
        if let Some(end) = end
            && glyph.x - end > glyph.size * 0.18
            && !glyph.text.starts_with(' ')
            && atoms.last().is_some_and(|(t, _)| !t.ends_with(' '))
        {
            atoms.push((" ".into(), Direction::Neutral));
        }
        end = Some(glyph.x + glyph.advance);
        let way = direction(&glyph.text);
        atoms.push((glyph.text, way));
    }

    let count = |way| atoms.iter().filter(|a| a.1 == way).count();
    let (rtl, ltr) = (count(Direction::Rtl), count(Direction::Ltr));
    if rtl == 0 {
        return atoms.into_iter().map(|a| a.0).collect();
    }
    let base_is_rtl = rtl >= ltr;
    if base_is_rtl {
        atoms.reverse();
    }

    // Turn back each run that reads the other way to the line.
    let against = |way| {
        if base_is_rtl {
            matches!(way, Direction::Ltr | Direction::Number)
        } else {
            way == Direction::Rtl
        }
    };
    let mut start = 0;
    while start < atoms.len() {
        if !against(atoms[start].1) {
            start += 1;
            continue;
        }
        let mut last = start;
        let mut has_letter = atoms[start].1 != Direction::Number;
        for (i, atom) in atoms.iter().enumerate().skip(start + 1) {
            if against(atom.1) {
                if base_is_rtl && !joins(&atoms[last + 1..i], atom.1, has_letter) {
                    break;
                }
                last = i;
                has_letter |= atom.1 != Direction::Number;
            } else if atom.1 != Direction::Neutral {
                break;
            }
        }
        atoms[start..=last].reverse();
        if !base_is_rtl {
            for atom in &mut atoms[start..=last] {
                atom.0 = mirrored(std::mem::take(&mut atom.0));
            }
        }
        start = last + 1;
    }
    if base_is_rtl {
        // A bracket drawn in right-to-left text is the mirror of the one typed.
        for atom in atoms.iter_mut().filter(|a| a.1 == Direction::Neutral) {
            atom.0 = mirrored(std::mem::take(&mut atom.0));
        }
    }
    atoms.into_iter().map(|a| a.0).collect()
}
