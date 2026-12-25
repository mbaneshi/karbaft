//! How an amount is written and read (ADR 00NN, M3a): one formatter, one parser.

use karb_core::money::{Currency, Money, display, parse_major, toman, toman_number};
use karb_core::text::Lang;

#[test]
fn rial_is_toman_in_persian_exactly_as_the_pages_always_wrote_it() {
    assert_eq!(toman(1_500_000), "۱۵۰٬۰۰۰ تومان");
    assert_eq!(toman_number(1_500_000), "۱۵۰٬۰۰۰");
    assert_eq!(toman(0), "۰ تومان");
    assert_eq!(toman(9), "۰ تومان", "whole toman, the rest is dropped");
    assert_eq!(toman_number(-25_000), "-۲٬۵۰۰");
}

#[test]
fn rial_elsewhere_is_latin_toman() {
    let m = Money::rial(1_500_000);
    assert_eq!(display(m, Lang::Fa), "۱۵۰٬۰۰۰ تومان");
    assert_eq!(display(m, Lang::En), "150,000 Toman");
    assert_eq!(display(m, Lang::Pt), "150,000 Toman");
    assert_eq!(display(m, Lang::Ar), "150,000 تومان");
}

#[test]
fn euro_is_written_in_the_languages_own_way() {
    let m = Money::new(123_456, Currency::EUR);
    assert_eq!(display(m, Lang::Pt), "1.234,56 €");
    assert_eq!(display(m, Lang::En), "1,234.56 €");
    assert_eq!(display(m, Lang::Fa), "۱٬۲۳۴٫۵۶ €");
    assert_eq!(display(Money::new(5, Currency::EUR), Lang::Pt), "0,05 €");
    assert_eq!(display(Money::new(-50, Currency::USD), Lang::En), "-0.50 $");
}

#[test]
fn the_machine_form_is_major_units_with_a_point() {
    assert_eq!(Money::new(1999, Currency::EUR).major_decimal(), "19.99");
    assert_eq!(Money::new(5, Currency::EUR).major_decimal(), "0.05");
    assert_eq!(Money::new(-50, Currency::EUR).major_decimal(), "-0.50");
    assert_eq!(Money::rial(1_500_000).major_decimal(), "1500000");
}

#[test]
fn a_typed_price_is_read_in_major_units() {
    use Currency::EUR;
    for (typed, cents) in [
        ("19,99", Some(1999)),
        ("19.99", Some(1999)),
        ("۱۹٫۹۹", Some(1999)),
        ("19,5", Some(1950)),
        ("19", Some(1900)),
        ("1.234,56", Some(123_456)),
        ("1,234.56", Some(123_456)),
        ("1 234", Some(123_400)),
        ("1,234", Some(123_400)),
        ("0,05", Some(5)),
        ("19,999", Some(1_999_900)),
        ("", None),
        ("abc", None),
        ("19,", Some(1900)),
        ("-5", None),
        ("1234567890123456", None),
    ] {
        assert_eq!(parse_major(typed, EUR), cents, "{typed:?}");
    }
    assert_eq!(parse_major("1500", Currency::IRR), Some(1500));
    assert_eq!(
        parse_major("15,5", Currency::IRR),
        Some(155),
        "no decimals: a mark only groups"
    );
}
