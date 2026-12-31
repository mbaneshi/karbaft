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
    /// One file, sent as the body itself.
    File(usize),
}

impl Request {
    /// The body as it arrived, within the size [`Address::takes`] said; set by
    /// the server after the caller was let in.
    ///
    /// [`Address::takes`]: super::Address::takes
    pub fn receive(&mut self, body: Vec<u8>) {
        self.body = body;
    }

    /// The body, read as `T`: what [`Address::takes`] said, JSON or a form.
    ///
    /// [`Address::takes`]: super::Address::takes
    pub fn body<T: DeserializeOwned>(&self) -> Result<T, Refuse> {
        let read = match self.takes {
            Takes::Nothing => return Err(Refuse::Failed("this address takes no body".into())),
            Takes::File(_) => return Err(Refuse::Failed("a file is read with file()".into())),
            Takes::Json(_) => serde_json::from_slice(&self.body).map_err(|e| e.to_string()),
            Takes::Form(_) => serde_urlencoded::from_bytes(&self.body).map_err(|e| e.to_string()),
        };
        read.map_err(|e| {
            let why = format!("the body is not what this address takes: {e}");
            Refuse::Command(CommandError::Invalid(FieldErrors::root("invalid", why)))
        })
    }

    /// The one file of [`Takes::File`]: the type the caller says it is, and
    /// its bytes. Neither is checked; a name comes in the query.
    pub fn file(&self) -> Result<(&str, &[u8]), Refuse> {
        match self.takes {
            Takes::File(_) => Ok((&self.content_type, &self.body)),
            _ => Err(Refuse::Failed("this address takes no file".into())),
        }
    }

    /// The type the caller says the body is; set by the server beside
    /// [`Request::receive`].
    pub fn receive_type(&mut self, content_type: &str) {
        content_type.clone_into(&mut self.content_type);
    }
}
