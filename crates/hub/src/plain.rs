//! The assistant writes Markdown; Bale shows a message as it is sent. A reply
//! goes out as plain text: the marks that would show as stray `*`, `#` or
//! backticks are taken out, and the words, numbers, links and line breaks
//! stay (#172).

/// `reply` without Markdown marks. Bold, italic, inline code and headings
/// lose their marks; a list item starts with «•»; a link becomes its text
/// followed by its address; a code fence line is dropped and its content
/// kept as written. A `*` that marks nothing (`2 * 3`) stays.
pub fn plain(reply: &str) -> String {
    let mut out = String::with_capacity(reply.len());
    let mut fenced = false;
    for line in reply.split('\n') {
        let body = line.trim_start();
        if body.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        if fenced {
            out.push_str(line);
            continue;
        }
        let indent = &line[..line.len() - body.len()];
        let (lead, rest) = marker(body);
        out.push_str(indent);
        out.push_str(lead);
        let mut text = links(rest);
        for mark in ["**", "__", "`", "*"] {
            text = unwrap(&text, mark);
        }
        out.push_str(&text);
    }
    out
}

/// What a line starts with, as plain text, and the rest of it: a heading or
/// a quote loses its mark, a bullet becomes «• ».
fn marker(body: &str) -> (&'static str, &str) {
    let hashes = body.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&hashes) && body[hashes..].starts_with(' ') {
        return ("", body[hashes..].trim_start());
    }
    if let Some(rest) = body.strip_prefix("> ") {
        return ("", rest);
    }
    for bullet in ["* ", "- ", "+ "] {
        if let Some(rest) = body.strip_prefix(bullet) {
            // A rule (`* * *`, `- - -`) is not a list item.
            if rest.chars().all(|c| c == ' ' || bullet.starts_with(c)) {
                return ("", "");
            }
            return ("• ", rest);
        }
    }
    ("", body)
}

/// `text` without each pair of `mark` that wraps something: the opening mark
/// is followed by a non-space, the closing one follows a non-space.
fn unwrap(text: &str, mark: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(mark) {
        let after = &rest[open + mark.len()..];
        let opens = after.chars().next().is_some_and(|c| !c.is_whitespace());
        let close = opens
            .then(|| {
                after.match_indices(mark).map(|(i, _)| i).find(|&i| {
                    i > 0
                        && after[..i]
                            .chars()
                            .next_back()
                            .is_some_and(|c| !c.is_whitespace())
                })
            })
            .flatten();
        match close {
            Some(close) => {
                out.push_str(&rest[..open]);
                out.push_str(&after[..close]);
                rest = &after[close + mark.len()..];
            }
            None => {
                out.push_str(&rest[..open + mark.len()]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `[text](address)` as `text (address)`, or the address alone when the text
/// repeats it. Anything that is not a whole link stays as written.
fn links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let found = rest[open + 1..].find("](").and_then(|mid| {
            let label = &rest[open + 1..open + 1 + mid];
            let after = &rest[open + 1 + mid + 2..];
            let end = after.find(')')?;
            let address = &after[..end];
            let whole = !label.is_empty()
                && !label.contains('[')
                && !address.is_empty()
                && !address.contains(char::is_whitespace);
            whole.then(|| (label, address, &after[end + 1..]))
        });
        match found {
            Some((label, address, tail)) => {
                out.push_str(&rest[..open]);
                if label == address {
                    out.push_str(address);
                } else {
                    out.push_str(label);
                    out.push_str(" (");
                    out.push_str(address);
                    out.push(')');
                }
                rest = tail;
            }
            None => {
                out.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn bold_italic_and_code_lose_their_marks() {
        assert_eq!(plain("این **مهم** است"), "این مهم است");
        assert_eq!(plain("این __مهم__ و *کج* است"), "این مهم و کج است");
        assert_eq!(
            plain("فرمان `karb serve` را بزنید"),
            "فرمان karb serve را بزنید"
        );
        assert_eq!(plain("***هر دو***"), "هر دو");
        assert_eq!(plain("**ساعت کاری:** ۹ تا ۱۷"), "ساعت کاری: ۹ تا ۱۷");
    }

    #[test]
    fn lists_headings_and_quotes() {
        let reply = "## خدمات\n\n* **معاینه**: رایگان\n- جرم‌گیری\n  + زیرمورد\n1. یک\n2. دو\n> نقل قول\n---\n* * *";
        assert_eq!(
            plain(reply),
            "خدمات\n\n• معاینه: رایگان\n• جرم‌گیری\n  • زیرمورد\n1. یک\n2. دو\nنقل قول\n---\n"
        );
    }

    #[test]
    fn what_marks_nothing_stays() {
        for s in [
            "۲ * ۳ = ۶",
            "a * b * c",
            "نام_فایل_من.txt",
            "قیمت: ۵٪ * تعداد",
            "یک ستاره* تنها",
            "#برچسب",
            "متن [بدون پیوند] ساده",
            "",
        ] {
            assert_eq!(plain(s), s);
        }
    }

    #[test]
    fn links_keep_their_address() {
        assert_eq!(
            plain("صفحهٔ [تماس](https://example.ir/contact) را ببینید"),
            "صفحهٔ تماس (https://example.ir/contact) را ببینید"
        );
        assert_eq!(
            plain("[https://example.ir](https://example.ir)"),
            "https://example.ir"
        );
        // An address with an underscore pair is not read as emphasis.
        assert_eq!(
            plain("https://example.ir/a_b_c?x=1*2"),
            "https://example.ir/a_b_c?x=1*2"
        );
    }

    #[test]
    fn a_code_block_keeps_its_content() {
        assert_eq!(
            plain("نمونه:\n```toml\nname = \"*x*\"\n```\nپایان"),
            "نمونه:\nname = \"*x*\"\nپایان"
        );
    }

    #[test]
    fn no_star_is_left_around_words() {
        let reply = "**سلام!** من دستیار *این سایت* هستم.\n\n* می‌توانم **صفحه** پیشنهاد بدهم\n* و `متن` را بخوانم";
        assert!(!plain(reply).contains('*'), "{}", plain(reply));
        assert!(!plain(reply).contains('`'));
    }
}
