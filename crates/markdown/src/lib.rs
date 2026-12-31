//! A person's text as safe HTML: Markdown and formulas. Raw HTML and
//! dangerous links never pass; every function is a function of its values.

mod markdown;
mod mathml;

pub use markdown::{first_paragraph, markdown_to_html, safe_href};

/// Persian `۰-۹` and Arabic `٠-٩` digits to ASCII. The kernel has the same in
/// `jalali`; this copy keeps the crate free of it, and a test of the server
/// (`markdown_digits.rs`) holds the two to one answer.
pub fn latin_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            _ => c,
        })
        .collect()
}
