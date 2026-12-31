//! How an address is asked and what it takes.

use super::{Refuse, Request};
use crate::command::{CommandError, FieldErrors};
use serde::de::DeserializeOwned;

/// How an address is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// The bytes as they came, of any type: the module judges them.
    Bytes(usize),
}

impl Request {
    /// The body as it arrived, within the size [`Address::takes`] said; set by
    /// the server after the caller was let in.
    ///
    /// [`Address::takes`]: super::Address::takes
    pub fn receive(&mut self, body: Vec<u8>) {
        self.body = body;
    }

    /// The server says a [`Takes::Bytes`] body was too large or cut off.
    pub fn receive_none(&mut self) {
        self.broken = true;
    }

    /// The body of an address that takes [`Takes::Bytes`], as it came.
    pub fn bytes(&self) -> Result<&[u8], Refuse> {
        if !matches!(self.takes, Takes::Bytes(_)) {
            return Err(Refuse::Failed("this address takes no bytes".into()));
        }
        if self.broken {
            let why = "the body is too large or was cut off";
            let errors = FieldErrors::root("invalid", why.to_owned());
            return Err(Refuse::Command(CommandError::Invalid(errors)));
        }
        Ok(&self.body)
    }

    /// The request's header `name`, when it is readable text.
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|h| h.0.eq_ignore_ascii_case(name));
        found.map(|h| h.1.as_str())
    }

    /// The server hands over the request's headers.
    pub fn with_headers(&mut self, headers: Vec<(String, String)>) {
        self.headers = headers;
    }

    /// The body, read as `T`: what [`Address::takes`] said, JSON or a form.
    ///
    /// [`Address::takes`]: super::Address::takes
    pub fn body<T: DeserializeOwned>(&self) -> Result<T, Refuse> {
        let read = match self.takes {
            Takes::Nothing => return Err(Refuse::Failed("this address takes no body".into())),
            Takes::Bytes(_) => return Err(Refuse::Failed("this address gives bytes".into())),
            Takes::Json(_) => serde_json::from_slice(&self.body).map_err(|e| e.to_string()),
            Takes::Form(_) => serde_urlencoded::from_bytes(&self.body).map_err(|e| e.to_string()),
        };
        read.map_err(|e| {
            let why = format!("the body is not what this address takes: {e}");
            Refuse::Command(CommandError::Invalid(FieldErrors::root("invalid", why)))
        })
    }
}
