use karb_core::text::{Lang, normalize_on_save, normalize_on_save_in, search_key};

#[test]
fn save_fixes_only_yeh_kaf() {
    assert_eq!(
        normalize_on_save("علي و كتاب ۱۴۰۵ می‌روم"),
        "علی و کتاب ۱۴۰۵ می‌روم"
    );
    assert_eq!(normalize_on_save("ى"), "ی");
    let zwnj_digits = "می\u{200C}روم ۱۲۳ ٤٥٦";
    assert_eq!(normalize_on_save(zwnj_digits), zwnj_digits);
}

#[test]
fn search_key_unifies() {
    assert_eq!(search_key("كتاب‌هاي ۱۴۰۵"), search_key("کتابهای 1405"));
    assert_eq!(search_key("  آب   أب  إب\tةـ "), "اب اب اب ه");
    assert_eq!(search_key("٠١٢٣٤٥٦٧٨٩ ۰۱۲۳۴۵۶۷۸۹"), "0123456789 0123456789");
    assert_eq!(search_key("ABC"), "abc");
}

#[test]
fn ascii_untouched() {
    let s = "Hello, World 123 -_.";
    assert_eq!(normalize_on_save(s), s);
}

#[test]
fn arabic_and_english_are_stored_as_typed() {
    let s = "علي و كتاب على";
    assert_eq!(normalize_on_save_in(Lang::Ar, s), s);
    assert_eq!(normalize_on_save_in(Lang::En, s), s);
    assert_eq!(normalize_on_save_in(Lang::Fa, s), "علی و کتاب علی");
}
