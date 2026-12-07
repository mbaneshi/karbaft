//! The Iranian mobile number: the only phone format the platform stores.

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
    let _ = plus;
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
            ("0212345678", None),
            ("0912", None),
            ("abc", None),
        ] {
            assert_eq!(normalize_ir_mobile(i).as_deref(), o, "{i}");
        }
    }
}
