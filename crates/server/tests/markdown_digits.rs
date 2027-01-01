//! `karb-markdown` keeps its own copy of `latin_digits`, so that it does not
//! depend on the kernel. The two give the same answer for every character.

#[test]
fn both_copies_of_latin_digits_give_the_same_answer() {
    let all: String = ('\0'..=char::MAX).collect();
    // `assert!`: a difference must not print a million characters.
    assert!(karb_markdown::latin_digits(&all) == karb_core::jalali::latin_digits(&all));
    assert_eq!(karb_markdown::latin_digits("۰۹٠٩ 5 الف"), "0909 5 الف");
}
