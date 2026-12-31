//! How an address is asked and what it takes.

use super::{Refuse, Request};
use serde::de::DeserializeOwned;

/// How an address is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

/// What an address takes in a request's body, up to a size in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    Nothing,
    Json(usize),
    Form(usize),
}

impl Request {
    /// The body, read as `T`: what [`Address::takes`] said, JSON or a form.
    pub fn body<T: DeserializeOwned>(&self) -> Result<T, Refuse> {
        Err(Refuse::Failed("a body is not read yet".into()))
    }
}
