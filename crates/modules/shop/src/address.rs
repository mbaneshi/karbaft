//! What a delivery address looks like in each country: data the order form
//! and the order's own check both read.

use karb_core::sdk::Country;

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

/// Exhaustive on purpose: a new country does not build until it has a rule.
pub(crate) fn of(country: Country) -> &'static Address {
    match country {
        Country::Ir => &IRAN,
        Country::Pt => &PORTUGAL,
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
