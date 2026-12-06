//! RFC 9457 problem+json responses: the single error shape of the HTTP API.

use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use ground_core::auth::AuthError;
use ground_core::settings::SettingsError;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Problem {
    status: StatusCode,
    detail: String,
    current_version: Option<i64>,
    errors: Option<BTreeMap<String, String>>,
}

impl Problem {
    fn new(status: StatusCode, detail: impl Into<String>) -> Problem {
        Problem {
            status,
            detail: detail.into(),
            current_version: None,
            errors: None,
        }
    }

    pub fn unauthorized() -> Problem {
        Problem::new(StatusCode::UNAUTHORIZED, "authentication required")
    }

    pub fn forbidden() -> Problem {
        Problem::new(StatusCode::FORBIDDEN, "you do not have permission")
    }

    /// Logs the real error; the response carries only a generic detail.
    pub fn internal(err: &anyhow::Error) -> Problem {
        tracing::error!(error = ?err, "internal server error");
        Problem::new(StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
    }
}

impl From<AuthError> for Problem {
    fn from(e: AuthError) -> Problem {
        match e {
            AuthError::InvalidCredentials => {
                Problem::new(StatusCode::UNAUTHORIZED, "invalid username or password")
            }
            AuthError::Other(err) => Problem::internal(&err),
        }
    }
}

impl From<SettingsError> for Problem {
    fn from(e: SettingsError) -> Problem {
        match e {
            SettingsError::UnknownGroup => {
                Problem::new(StatusCode::NOT_FOUND, "unknown settings group")
            }
            SettingsError::Forbidden => Problem::forbidden(),
            SettingsError::Conflict { current } => Problem {
                current_version: Some(current),
                ..Problem::new(
                    StatusCode::CONFLICT,
                    "settings were changed by someone else",
                )
            },
            SettingsError::Invalid(errors) => Problem {
                errors: Some(errors),
                ..Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "settings are invalid")
            },
            SettingsError::Other(err) => Problem::internal(&err),
        }
    }
}

impl From<JsonRejection> for Problem {
    fn from(r: JsonRejection) -> Problem {
        Problem::new(r.status(), r.body_text())
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let mut body = Map::new();
        body.insert("type".into(), json!("about:blank"));
        body.insert(
            "title".into(),
            json!(self.status.canonical_reason().unwrap_or("Error")),
        );
        body.insert("status".into(), json!(self.status.as_u16()));
        body.insert("detail".into(), json!(self.detail));
        if let Some(v) = self.current_version {
            body.insert("current_version".into(), json!(v));
        }
        if let Some(errors) = self.errors {
            body.insert("errors".into(), json!(errors));
        }
        let mut res = (self.status, Json(Value::Object(body))).into_response();
        res.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/problem+json"),
        );
        res
    }
}
