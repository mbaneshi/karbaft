//! Phone numbers: the Iranian mobile, and (on a site with a second language)
//! an international number.

/// `+98912…`, `0098912…`, `912…`, `0912…` (Persian/Arabic digits ok) to `0912xxxxxxx`.
pub fn normalize_ir_mobile(s: &str) -> Option<String> {
    let mut d = String::new();
    let mut plus = false;
    for (i, c) in s.trim().chars().enumerate() {
        match c {
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '0'..='9' => d.push(c),
            '+' if i == 0 => plus = true,
            ' ' | '-' | '\u{a0}' => {}
            _ => return None,
        }
    }
    // Another country's code: not Iranian, however many digits follow.
    if plus && !d.starts_with("98") && !d.starts_with('0') {
        return None;
    }
    let rest = if let Some(r) = d.strip_prefix("0098") {
        r
    } else if let Some(r) = d.strip_prefix("98") {
        r
    } else if let Some(r) = d.strip_prefix('0') {
        r
    } else {
        &d
    };
    (rest.len() == 10 && rest.starts_with('9')).then(|| format!("0{rest}"))
}

/// An international number (`+` or `00`, then country code and number),
/// as `+<digits>`: 8 to 15 digits in all, the country code not starting with
/// 0. Spaces, `-` and non-breaking spaces are ignored; Persian and Arabic
/// digits are read. Parentheses and anything else are refused.
pub fn normalize_international(s: &str) -> Option<String> {
    let mut d = String::new();
    let mut plus = false;
    for (i, c) in s.trim().chars().enumerate() {
        match c {
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '0'..='9' => d.push(c),
            '+' if i == 0 => plus = true,
            ' ' | '-' | '\u{a0}' => {}
            _ => return None,
        }
    }
    let digits = if plus {
        d.as_str()
    } else {
        d.strip_prefix("00")?
    };
    ((8..=15).contains(&digits.len()) && !digits.starts_with('0')).then(|| format!("+{digits}"))
}

/// The number as stored: an Iranian mobile as `0912xxxxxxx`, else (only when
/// `allow_foreign`) an international number as `+<digits>`.
pub fn normalize_phone(s: &str, allow_foreign: bool) -> Option<String> {
    normalize_ir_mobile(s).or_else(|| allow_foreign.then(|| normalize_international(s)).flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_ir_mobile_cases() {
        for (i, o) in [
            ("+989121234567", Some("09121234567")),
            ("00989121234567", Some("09121234567")),
            ("9121234567", Some("09121234567")),
            ("09121234567", Some("09121234567")),
            ("۰۹۱۲۱۲۳۴۵۶۷", Some("09121234567")),
            ("٠٩١٢١٢٣٤٥٦٧", Some("09121234567")),
            ("0912 123-4567", Some("09121234567")),
            ("+961 3 123 456", None),
            ("+960 912 3456", None),
            ("+9123456789", None),
            ("+09121234567", Some("09121234567")),
            ("0212345678", None),
            ("0912", None),
            ("abc", None),
        ] {
            assert_eq!(normalize_ir_mobile(i).as_deref(), o, "{i}");
        }
    }
}
