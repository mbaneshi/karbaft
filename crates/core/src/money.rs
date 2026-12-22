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
