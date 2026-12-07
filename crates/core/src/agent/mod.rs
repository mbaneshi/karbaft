//! The site agent: the business brain it reads before editing the site.

pub mod brain;

pub use brain::{Brain, Faq, Service, brain_prompt};
