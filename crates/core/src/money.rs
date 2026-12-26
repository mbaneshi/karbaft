//! Money with a currency: whole minor units in an `i64`, never a float.
//!
//! The Iran lane deals in rial only, and every existing amount in the kernel
//! is a rial count. `Money` is the type a provider on the foreign lane needs
//! (a gateway that takes dirhams or dollars). Rial stays a currency here, so
//! one type serves both lanes and the Iran code paths keep their numbers.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A currency the platform can price in. Version 1 of the foreign lane: AED,
/// USD, EUR (founder, 2026-12-22), plus IRR for the Iran lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    IRR,
    AED,
    USD,
    EUR,
}

impl Currency {
    pub const ALL: [Currency; 4] = [Currency::IRR, Currency::AED, Currency::USD, Currency::EUR];

    /// The ISO 4217 code.
    pub const fn code(self) -> &'static str {
        match self {
            Currency::IRR => "IRR",
            Currency::AED => "AED",
            Currency::USD => "USD",
            Currency::EUR => "EUR",
        }
    }

    /// The sign a person reads: `€`, `$`; the code where there is no short sign.
    pub const fn symbol(self) -> &'static str {
        match self {
            Currency::EUR => "€",
            Currency::USD => "$",
            Currency::AED => "AED",
            Currency::IRR => "IRR",
        }
    }

    /// How many decimal digits one major unit has: a rial amount is counted in
    /// whole rials (the platform's rule), dirham, dollar and euro in hundredths.
    pub const fn exponent(self) -> u32 {
        match self {
            Currency::IRR => 0,
            Currency::AED | Currency::USD | Currency::EUR => 2,
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// `FromStr` found a code the platform does not price in.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown currency {0:?}")]
pub struct UnknownCurrency(pub String);

impl FromStr for Currency {
    type Err = UnknownCurrency;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let up = s.trim().to_ascii_uppercase();
        Currency::ALL
            .into_iter()
            .find(|c| c.code() == up)
            .ok_or_else(|| UnknownCurrency(s.to_owned()))
    }
}

/// An amount in minor units of one currency (rial, fils/cents).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Money {
    pub minor_units: i64,
    pub currency: Currency,
}

impl Money {
    pub const fn new(minor_units: i64, currency: Currency) -> Money {
        Money {
            minor_units,
            currency,
        }
    }

    /// A rial amount: the form every existing kernel amount already has.
    pub const fn rial(rials: i64) -> Money {
        Money::new(rials, Currency::IRR)
    }

    pub const fn is_positive(&self) -> bool {
        self.minor_units > 0
    }

    /// The sum, or `None` for two currencies or on overflow.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        if self.currency != other.currency {
            return None;
        }
        Some(Money::new(
            self.minor_units.checked_add(other.minor_units)?,
            self.currency,
        ))
    }

    /// The difference, or `None` for two currencies or on overflow.
    pub fn checked_sub(self, other: Money) -> Option<Money> {
        if self.currency != other.currency {
            return None;
        }
        Some(Money::new(
            self.minor_units.checked_sub(other.minor_units)?,
            self.currency,
        ))
    }
}

/// `"AED 10.50"`, `"USD 0.05"`, `"IRR 50000"`, `"-AED 0.50"`.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = self.currency.exponent();
        let sign = if self.minor_units < 0 { "-" } else { "" };
        let abs = self.minor_units.unsigned_abs();
        if e == 0 {
            return write!(f, "{sign}{} {abs}", self.currency);
        }
        let scale = 10u64.pow(e);
        write!(
            f,
            "{sign}{} {}.{:0width$}",
            self.currency,
            abs / scale,
            abs % scale,
            width = e as usize
        )
    }
}

/// A number's digits in groups of three.
fn grouped(digits: &str, sep: char) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// The number of whole toman in `rial`, Persian digits, «٬» every three:
/// `1500000` is `۱۵۰٬۰۰۰`. Toman is a display unit for rial only (ADR 0003).
pub fn toman_number(rial: i64) -> String {
    let toman = rial / 10;
    let sign = if toman < 0 { "-" } else { "" };
    crate::jalali::persian_digits(&format!(
        "{sign}{}",
        grouped(&toman.unsigned_abs().to_string(), '٬')
    ))
}

/// `1500000` rial as `۱۵۰٬۰۰۰ تومان`.
pub fn toman(rial: i64) -> String {
    format!("{} تومان", toman_number(rial))
}

/// An amount as a person reads it, in `lang`. Rial is shown as toman (Persian
/// digits and «تومان» in Persian, Latin digits with commas and `Toman`, or
/// «تومان» in Arabic, elsewhere). Any other currency is shown in major
/// units with the language's own separators and the currency's symbol:
/// `19,99 €` in Portuguese, `19.99 €` in English, `۱۹٫۹۹ €` in Persian.
pub fn display(m: Money, lang: crate::text::Lang) -> String {
    use crate::text::Lang;
    if m.currency == Currency::IRR {
        let latin = grouped(&(m.minor_units / 10).to_string(), ',');
        return match lang {
            Lang::Fa => toman(m.minor_units),
            Lang::Ar => format!("{latin} تومان"),
            Lang::En | Lang::Pt => format!("{latin} Toman"),
        };
    }
    let e = m.currency.exponent();
    let scale = 10u64.pow(e);
    let abs = m.minor_units.unsigned_abs();
    let (thousands, decimal) = match lang {
        Lang::Pt => ('.', ','),
        Lang::Fa => ('٬', '٫'),
        Lang::En | Lang::Ar => (',', '.'),
    };
    let mut number = grouped(&(abs / scale).to_string(), thousands);
    if e > 0 {
        number.push(decimal);
        number.push_str(&format!("{:0width$}", abs % scale, width = e as usize));
    }
    if m.minor_units < 0 {
        number.insert(0, '-');
    }
    if lang == Lang::Fa {
        number = crate::jalali::persian_digits(&number);
    }
    format!("{number} {}", m.currency.symbol())
}

impl Money {
    /// The amount in major units as plain digits with a point: `19.99`,
    /// `1999` for a currency without decimals. For machines (schema.org), not
    /// for people.
    pub fn major_decimal(&self) -> String {
        let e = self.currency.exponent();
        let sign = if self.minor_units < 0 { "-" } else { "" };
        let abs = self.minor_units.unsigned_abs();
        if e == 0 {
            return format!("{sign}{abs}");
        }
        let scale = 10u64.pow(e);
        format!(
            "{sign}{}.{:0width$}",
            abs / scale,
            abs % scale,
            width = e as usize
        )
    }
}

/// A price a person typed in major units, as minor units of `currency`:
/// `19,99`, `19.99` and `۱۹٫۹۹` are 1999 cents. The last separator with one
/// to `exponent` digits after it is the decimal point; spaces and other
/// separators group thousands. `None` for anything else, for a currency
/// without decimals typed with a fraction, and for a number too long to be a
/// price.
pub fn parse_major(text: &str, currency: Currency) -> Option<i64> {
    let ascii: String = text
        .chars()
        .map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_digit(c as u32 - 0x06F0, 10).unwrap_or(c),
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10).unwrap_or(c),
            other => other,
        })
        .filter(|c| !matches!(c, ' ' | '\u{00A0}' | '\u{066C}'))
        .collect();
    let e = currency.exponent() as usize;
    let is_mark = |c: char| matches!(c, '.' | ',' | '\u{066B}');
    let split = ascii.char_indices().rev().find(|(_, c)| is_mark(*c));
    let (whole, fraction) = match split {
        Some((i, c)) if e > 0 && (1..=e).contains(&ascii[i + c.len_utf8()..].chars().count()) => {
            (&ascii[..i], &ascii[i + c.len_utf8()..])
        }
        _ => (&ascii[..], ""),
    };
    let whole: String = whole.chars().filter(|c| !is_mark(*c)).collect();
    if whole.is_empty() || whole.len() > 15 || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut minor: i64 = whole.parse().ok()?;
    minor = minor.checked_mul(10i64.pow(e as u32))?;
    let padded = format!("{fraction:0<width$}", width = e);
    let frac: i64 = if e == 0 { 0 } else { padded.parse().ok()? };
    minor.checked_add(frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_in_major_units() {
        assert_eq!(Money::new(1050, Currency::AED).to_string(), "AED 10.50");
        assert_eq!(Money::new(5, Currency::USD).to_string(), "USD 0.05");
        assert_eq!(
            Money::new(100_000, Currency::EUR).to_string(),
            "EUR 1000.00"
        );
        assert_eq!(Money::rial(50_000).to_string(), "IRR 50000");
        assert_eq!(Money::new(-50, Currency::AED).to_string(), "-AED 0.50");
        assert_eq!(
            Money::new(i64::MIN, Currency::IRR).to_string(),
            format!("-IRR {}", i64::MIN.unsigned_abs())
        );
    }

    #[test]
    fn parses_codes_case_insensitively_and_refuses_others() {
        assert_eq!("aed".parse::<Currency>(), Ok(Currency::AED));
        assert_eq!(" USD ".parse::<Currency>(), Ok(Currency::USD));
        assert_eq!("IRR".parse::<Currency>(), Ok(Currency::IRR));
        assert!("GBP".parse::<Currency>().is_err());
        assert!("".parse::<Currency>().is_err());
        for c in Currency::ALL {
            assert_eq!(c.code().parse::<Currency>(), Ok(c));
        }
    }

    #[test]
    fn rial_is_whole_units_and_the_others_have_two_decimals() {
        assert_eq!(Currency::IRR.exponent(), 0);
        for c in [Currency::AED, Currency::USD, Currency::EUR] {
            assert_eq!(c.exponent(), 2);
        }
    }

    #[test]
    fn arithmetic_refuses_mixed_currencies_and_overflow() {
        let a = Money::new(1000, Currency::AED);
        let b = Money::new(250, Currency::AED);
        assert_eq!(a.checked_add(b), Some(Money::new(1250, Currency::AED)));
        assert_eq!(a.checked_sub(b), Some(Money::new(750, Currency::AED)));
        assert_eq!(a.checked_add(Money::new(1, Currency::USD)), None);
        assert_eq!(a.checked_sub(Money::rial(1)), None);
        assert_eq!(
            Money::new(i64::MAX, Currency::USD).checked_add(Money::new(1, Currency::USD)),
            None
        );
        assert!(a.is_positive());
        assert!(!Money::new(0, Currency::AED).is_positive());
    }

    #[test]
    fn serialises_as_code_and_minor_units() {
        let m = Money::new(1050, Currency::AED);
        let j = serde_json::to_string(&m).unwrap();
        assert_eq!(j, r#"{"minor_units":1050,"currency":"AED"}"#);
        assert_eq!(serde_json::from_str::<Money>(&j).unwrap(), m);
        assert!(serde_json::from_str::<Money>(r#"{"minor_units":1,"currency":"GBP"}"#).is_err());
    }
}
