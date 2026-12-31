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

/// The config key `country`. Iran's rules are code, another's are its file's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "String", into = "&'static str")]
pub struct Country(Option<&'static karb_countries::Profile>);

#[allow(non_upper_case_globals)]
impl Country {
    pub const Ir: Country = Country(None);
    pub const Pt: Country = Country(Some(&karb_countries::PT));

    /// What a person reads when a number is not taken.
    pub fn refusal(self) -> String {
        match self.0 {
            None => "not an Iranian mobile number".to_owned(),
            Some(c) => format!(
                "not a mobile number: enter it with its country code, like {}",
                c.example
            ),
        }
    }
}

impl TryFrom<String> for Country {
    type Error = String;
    fn try_from(code: String) -> Result<Self, String> {
        karb_countries::find(&code).map(Country)
    }
}

impl From<Country> for &'static str {
    fn from(country: Country) -> &'static str {
        country.0.map_or("IR", |c| c.code)
    }
}

/// A typed number as the site stores it: Iran's mobile only; elsewhere the
/// country's bare shape or any number with its code, as `+<digits>`.
pub fn local_mobile(s: &str, country: Country) -> Option<String> {
    let Some(rule) = country.0 else {
        return normalize_ir_mobile(s);
    };
    normalize_international(s).or_else(|| {
        let n = normalize_international(&format!("+{}", s.trim()))?;
        let (bare, shape) = (&n[1..], rule.mobile.bytes());
        (bare.len() == shape.len() && bare.bytes().zip(shape).all(|(d, m)| m == b'#' || d == m))
            .then(|| format!("+{}{bare}", rule.phone_country_code))
    })
}

#[cfg(test)]
mod country_tests {
    use super::*;

    #[test]
    fn iran_is_the_iranian_rule_unchanged() {
        for s in ["09121234567", "+989121234567", "912345678", "+351912345678"] {
            assert_eq!(local_mobile(s, Country::Ir), normalize_ir_mobile(s), "{s}");
        }
    }

    #[test]
    fn portugal_takes_its_bare_mobile_and_any_number_with_a_code() {
        for (i, o) in [
            ("912345678", Some("+351912345678")),
            ("912 345 678", Some("+351912345678")),
            ("+351 912 345 678", Some("+351912345678")),
            ("00351912345678", Some("+351912345678")),
            ("+34612345678", Some("+34612345678")),
            ("+5511912345678", Some("+5511912345678")),
            ("+989121234567", Some("+989121234567")),
            ("212345678", None),
            ("91234567", None),
            ("9123456789", None),
            ("09121234567", None),
            ("++351912345678", None),
            ("abc", None),
        ] {
            assert_eq!(local_mobile(i, Country::Pt).as_deref(), o, "{i}");
        }
    }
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
