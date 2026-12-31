//! A person's text as safe HTML: Markdown and formulas. Raw HTML and
//! dangerous links never pass; every function is a function of its values.

mod markdown;
mod mathml;

pub use markdown::{first_paragraph, markdown_to_html, safe_href};
