//! Reads Rust source as code: comments gone, the inside of a string blanked
//! (or kept, for a reader of SQL), every `#[cfg(test)]` item removed, newlines
//! kept. Shared by the tests that count what is in the source.

#![allow(dead_code)]

/// `src` as code only: comments are gone, the inside of a string, a raw string
/// and a character is blanked (newlines kept, so line numbers stay), and every
/// item under `#[cfg(test)]` is removed, wherever it stands. A real lexer, not
/// regexes: a string that continues over a line end, a `//` inside a string, the
/// character `'"'` and `r#"..."#` each misled the first version.
pub fn code_only(src: &str, keep_strings: bool) -> String {
    let b: Vec<char> = src.chars().collect();
    fn at(b: &[char], i: usize, k: usize) -> Option<char> {
        b.get(i + k).copied()
    }
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let (mut out, mut i) = (String::with_capacity(src.len()), 0);
    while i < b.len() {
        let c = b[i];
        if c == '/' && at(&b, i, 1) == Some('/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(&b, i, 1) == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    if b[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
        } else if c == 'r'
            && (i == 0 || !ident(b[i - 1]) || b[i - 1] == 'b')
            && matches!(at(&b, i, 1), Some('"' | '#'))
        {
            let mut h = 0;
            while at(&b, i, 1 + h) == Some('#') {
                h += 1;
            }
            if at(&b, i, 1 + h) != Some('"') {
                out.push(c);
                i += 1;
                continue;
            }
            let begin = i;
            i += 2 + h;
            while i < b.len() && !(b[i] == '"' && (1..=h).all(|k| b.get(i + k) == Some(&'#'))) {
                if b[i] == '\n' && !keep_strings {
                    out.push('\n');
                }
                i += 1;
            }
            i += 1 + h;
            if keep_strings {
                out.extend(&b[begin..i.min(b.len())]);
            } else {
                out.push_str("\"\"");
            }
        } else if c == '"' {
            let begin = i;
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if b.get(i) == Some(&'\n') && !keep_strings {
                    out.push('\n');
                }
                i += 1;
            }
            i += 1;
            if keep_strings {
                out.extend(&b[begin..i.min(b.len())]);
            } else {
                out.push_str("\"\"");
            }
        } else if c == '\'' {
            // A character (`'x'`, `'\n'`, `'"'`) or a lifetime (`'a`).
            let end = if at(&b, i, 1) == Some('\\') {
                (i + 3..b.len().min(i + 12)).find(|&k| b[k] == '\'')
            } else if at(&b, i, 2) == Some('\'') {
                Some(i + 2)
            } else {
                None
            };
            match end {
                Some(e) => {
                    out.push_str("''");
                    i = e + 1;
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    drop_test_items(&out)
}

/// Removes each `#[cfg(test)]` item (and the attributes after it) from `code`,
/// keeping newlines.
fn drop_test_items(code: &str) -> String {
    let b: Vec<char> = code.chars().collect();
    let mark: Vec<char> = "#[cfg(test)]".chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < b.len() {
        if b[i..].starts_with(&mark) {
            let start = i;
            i += mark.len();
            loop {
                while i < b.len() && b[i].is_whitespace() {
                    i += 1;
                }
                if b[i..].starts_with(&['#', '[']) {
                    let mut d = 0;
                    while i < b.len() {
                        d += i32::from(b[i] == '[') - i32::from(b[i] == ']');
                        i += 1;
                        if d == 0 {
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
            let mut depth = 0;
            while i < b.len() {
                match b[i] {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth -= 1,
                    ';' if depth == 0 => {
                        i += 1;
                        break;
                    }
                    '{' if depth == 0 => {
                        let mut d = 0;
                        while i < b.len() {
                            d += i32::from(b[i] == '{') - i32::from(b[i] == '}');
                            i += 1;
                            if d == 0 {
                                break;
                            }
                        }
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            out.extend(b[start..i].iter().filter(|c| **c == '\n'));
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}
