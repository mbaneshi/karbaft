//! What a delivery address looks like in each country: data the order form
//! and the order's own check both read.

use karb_core::sdk::{Country, anyhow};

/// Iran's provinces, as the order form offers them and an order takes them.
pub const PROVINCES: [&str; 31] = [
    "آذربایجان شرقی",
    "آذربایجان غربی",
    "اردبیل",
    "اصفهان",
    "البرز",
    "ایلام",
    "بوشهر",
    "تهران",
    "چهارمحال و بختیاری",
    "خراسان جنوبی",
    "خراسان رضوی",
    "خراسان شمالی",
    "خوزستان",
    "زنجان",
    "سمنان",
    "سیستان و بلوچستان",
    "فارس",
    "قزوین",
    "قم",
    "کردستان",
    "کرمان",
    "کرمانشاه",
    "کهگیلویه و بویراحمد",
    "گلستان",
    "گیلان",
    "لرستان",
    "مازندران",
    "مرکزی",
    "هرمزگان",
    "همدان",
    "یزد",
];

pub(crate) struct Address {
    /// The regions a buyer picks from; none means the form does not ask.
    pub regions: &'static [&'static str],
    /// The postcode's shape: `#` is a digit, anything else is punctuation
    /// the buyer may leave out.
    pub postal: &'static str,
    /// The wording key that says what the postcode looks like.
    pub postal_bad: &'static str,
}

const IRAN: Address = Address {
    regions: &PROVINCES,
    postal: "##########",
    postal_bad: "shop.order.postal_bad",
};

const PORTUGAL: Address = Address {
    regions: &[],
    postal: "####-###",
    postal_bad: "shop.order.postal_bad_pt",
};

/// A country with no rule here is refused, never given another's; a test holds
/// that each file in `countries/` has one.
pub(crate) fn of(country: Country) -> anyhow::Result<&'static Address> {
    match country {
        Country::Ir => Ok(&IRAN),
        Country::Pt => Ok(&PORTUGAL),
        _ => {
            let code: &str = country.into();
            anyhow::bail!("shop: no delivery address rule for country {code}")
        }
    }
}

impl Address {
    /// A typed postcode (spaces and hyphens ignored) in the country's shape;
    /// `None` when its digits do not fill it.
    pub fn postcode(&self, typed: &str) -> Option<String> {
        let digits: Vec<char> = typed.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
        let wanted = self.postal.chars().filter(|c| *c == '#').count();
        if digits.len() != wanted || !digits.iter().all(char::is_ascii_digit) {
            return None;
        }
        let mut digits = digits.into_iter();
        Some(
            self.postal
                .chars()
                .filter_map(|c| if c == '#' { digits.next() } else { Some(c) })
                .collect(),
        )
    }
}

/// The postcode rules as they were on 28 December 2026, against the ones the
/// order form runs, so they can move into the country files unchanged.
#[cfg(test)]
mod as_it_was {
    use super::*;

    fn old(typed: &str, shape: &str) -> Option<String> {
        let digits: Vec<char> = typed.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
        let wanted = shape.chars().filter(|c| *c == '#').count();
        if digits.len() != wanted || !digits.iter().all(char::is_ascii_digit) {
            return None;
        }
        let mut digits = digits.into_iter();
        Some(
            shape
                .chars()
                .filter_map(|c| if c == '#' { digits.next() } else { Some(c) })
                .collect(),
        )
    }

    #[test]
    fn the_rules_answer_as_they_did() {
        let alphabet: Vec<char> = "0011122334455667788999 --.a۱۲".chars().collect();
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize
        };
        let (mut iran, mut portugal) = (0, 0);
        for _ in 0..200_000 {
            let len = next() % 13;
            let s: String = (0..len)
                .map(|_| alphabet[next() % alphabet.len()])
                .collect();
            let ir = old(&s, "##########");
            let pt = old(&s, "####-###");
            iran += usize::from(ir.is_some());
            portugal += usize::from(pt.is_some());
            assert_eq!(of(Country::Ir).unwrap().postcode(&s), ir, "IR {s:?}");
            assert_eq!(of(Country::Pt).unwrap().postcode(&s), pt, "PT {s:?}");
        }
        assert!(iran > 500 && portugal > 500, "{iran} {portugal}");
        assert_eq!(of(Country::Ir).unwrap().regions, PROVINCES);
        assert!(of(Country::Pt).unwrap().regions.is_empty());
    }

    #[test]
    fn every_country_file_has_a_rule() {
        let files = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../countries");
        let mut seen = 0;
        for entry in std::fs::read_dir(files).unwrap() {
            let entry = entry.unwrap();
            if entry.path().join("profile.toml").is_file() {
                let code = entry.file_name().into_string().unwrap();
                let country = serde_json::from_value::<Country>(code.clone().into()).unwrap();
                assert!(of(country).is_ok(), "{code} has no delivery address rule");
                seen += 1;
            }
        }
        assert!(seen > 0, "no country file read");
    }
}
