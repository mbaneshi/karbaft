//! RFC 9457 problem+json responses: the single error shape of the HTTP API.

use crate::forms::RateLimiter;
use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::Duration;
use karb_core::agent::AgentError;
use karb_core::auth::AuthError;
use karb_core::command::{CommandError, FieldErrors};
use karb_core::settings::SettingsError;
use karb_engine::ChatError;
use serde_json::{Map, Value, json};

#[derive(Debug)]
pub struct Problem {
    status: StatusCode,
    code: &'static str,
    detail: String,
    /// One number the client needs besides the code (kept to one field so
    /// `Problem` stays small).
    number: Option<Number>,
    errors: Option<FieldErrors>,
}

#[derive(Debug, Clone, Copy)]
enum Number {
    /// `current_version`: the version a conflicting write found.
    CurrentVersion(i64),
    /// `left`: tries a one-time code still allows (#192).
    Left(i64),
    /// Nanoseconds until the same request may pass: the header, not the body.
    Wait(i64),
    /// `unfinished` and `charged_rial`: a stopped chat turn and what the
    /// wallet took for it, left out when that is not known.
    Unfinished(Option<i64>),
}

impl Problem {
    /// The wait told where only so many run at once: nobody knows when a place
    /// comes free, so it is short and fixed, as for the busy database.
    pub(crate) const BUSY_WAIT: Duration = Duration::seconds(5);

    pub fn new(status: StatusCode, code: &'static str, detail: impl Into<String>) -> Problem {
        Problem {
            status,
            code,
            detail: detail.into(),
            number: None,
            errors: None,
        }
    }

    /// Adds `left`: how many tries a one-time code still allows.
    pub fn with_left(mut self, left: i64) -> Problem {
        self.number = Some(Number::Left(left));
        self
    }

    pub fn unauthorized() -> Problem {
        Problem::new(
            StatusCode::UNAUTHORIZED,
            "auth.unauthenticated",
            "authentication required",
        )
    }

    pub fn forbidden() -> Problem {
        Problem::new(
            StatusCode::FORBIDDEN,
            "auth.forbidden",
            "you do not have permission",
        )
    }

    pub fn entity_not_found() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "entity.not_found",
            "record not found",
        )
    }

    pub fn module_disabled() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "module.disabled",
            "this module is disabled",
        )
    }

    pub fn changeset_not_found() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "changeset.not_found",
            "changeset not found",
        )
    }

    pub fn conversation_not_found() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "agent.conversation_not_found",
            "conversation not found",
        )
    }

    pub fn turn_not_found() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "agent.turn_not_found",
            "turn not found",
        )
    }

    fn unknown_group() -> Problem {
        Problem::new(
            StatusCode::NOT_FOUND,
            "settings.unknown_group",
            "unknown settings group",
        )
    }

    fn conflict(current: i64) -> Problem {
        Problem {
            number: Some(Number::CurrentVersion(current)),
            ..Problem::new(
                StatusCode::CONFLICT,
                "settings.conflict",
                "settings were changed by someone else",
            )
        }
    }

    fn entity_conflict(current: i64) -> Problem {
        Problem {
            number: Some(Number::CurrentVersion(current)),
            ..Problem::new(
                StatusCode::CONFLICT,
                "entity.conflict",
                "the record was changed by someone else",
            )
        }
    }

    pub(crate) fn invalid(errors: FieldErrors) -> Problem {
        Problem {
            errors: Some(errors),
            ..Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation.failed",
                "the submitted input is invalid",
            )
        }
    }

    /// `validation.failed` with one field error.
    pub fn invalid_field(pointer: &str, code: &str, message: &str) -> Problem {
        let mut errors = FieldErrors::default();
        errors.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
        Problem::invalid(errors)
    }

    /// A full limit as a problem: it cannot be made without its wait.
    pub(crate) fn full(code: &'static str, detail: impl Into<String>, wait: Duration) -> Problem {
        Problem {
            number: Some(Number::Wait(wait.num_nanoseconds().unwrap_or(i64::MAX))),
            ..Problem::new(StatusCode::TOO_MANY_REQUESTS, code, detail)
        }
    }

    pub fn rate_limited(wait: Duration) -> Problem {
        let detail = "too many attempts; try again shortly";
        Problem::full("rate_limited", detail, wait)
    }

    /// Every slot for a bounded piece of work stayed taken past the wait:
    /// nothing was done, the same request can be sent again. Not a rate
    /// limit, which is about what this caller did.
    pub fn busy() -> Problem {
        Problem::full(
            "server.busy",
            "the server is busy; try again",
            Problem::BUSY_WAIT,
        )
    }

    /// Too many failed sign-ins from this address or for this username (#53).
    pub fn too_many_attempts(wait: Duration) -> Problem {
        let detail = "too many failed sign-in attempts; try again later";
        Problem::full("auth.too_many_attempts", detail, wait)
    }

    /// Logs the real error; the response carries only a generic detail.
    pub fn cross_origin() -> Problem {
        Problem::new(
            StatusCode::FORBIDDEN,
            "request.cross_origin",
            "cross-origin requests may not change data",
        )
    }

    pub fn internal(err: &anyhow::Error) -> Problem {
        tracing::error!(error = ?err, "internal server error");
        Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "internal server error",
        )
    }
}

impl From<AuthError> for Problem {
    fn from(e: AuthError) -> Problem {
        match e {
            AuthError::InvalidCredentials => Problem::new(
                StatusCode::UNAUTHORIZED,
                "auth.invalid_credentials",
                "invalid username or password",
            ),
            AuthError::Busy => Problem::rate_limited(Problem::BUSY_WAIT),
            // 403, not 401: the caller is signed in, only the check failed.
            AuthError::WrongPassword => Problem::new(
                StatusCode::FORBIDDEN,
                "auth.wrong_password",
                "the current password is wrong",
            ),
            AuthError::WeakPassword(why) => {
                Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "auth.weak_password", why)
            }
            AuthError::Expired => Problem::new(
                StatusCode::GONE,
                "auth.link_expired",
                "the setup link has expired",
            ),
            AuthError::Other(err) => Problem::internal(&err),
        }
    }
}

impl From<SettingsError> for Problem {
    fn from(e: SettingsError) -> Problem {
        match e {
            SettingsError::UnknownGroup => Problem::unknown_group(),
            SettingsError::Conflict { current } => Problem::conflict(current),
            SettingsError::Invalid(errors) => Problem::invalid(errors),
            SettingsError::Other(err) => Problem::internal(&err),
        }
    }
}

impl From<CommandError> for Problem {
    fn from(e: CommandError) -> Problem {
        match e {
            CommandError::Forbidden { .. } => Problem::forbidden(),
            CommandError::NeedsApproval => Problem::new(
                StatusCode::FORBIDDEN,
                "command.needs_approval",
                "this action needs a person's approval",
            ),
            CommandError::Conflict { current } => Problem::conflict(current),
            CommandError::Invalid(errors) => Problem::invalid(errors),
            CommandError::NotFound(name) => Problem::new(
                StatusCode::NOT_FOUND,
                "command.not_found",
                format!("unknown command: {name}"),
            ),
            CommandError::UnknownGroup => Problem::unknown_group(),
            CommandError::EntityNotFound => Problem::new(
                StatusCode::NOT_FOUND,
                "entity.not_found",
                "record not found",
            ),
            CommandError::EntityConflict { current } => Problem::entity_conflict(current),
            CommandError::EntityReferenced { by, field, count } => {
                let mut p = Problem::new(
                    StatusCode::CONFLICT,
                    "entity.referenced",
                    format!(
                        "this record is still used by {count} {by} record(s) (field {field}); \
                         change or delete those first"
                    ),
                );
                // A payment row is never removed, so it gets its own words.
                if by == "crm_payment" {
                    let why = "a payment is recorded on this deal, so it is not deleted";
                    p.errors = Some(FieldErrors::root("payment.recorded", why.to_owned()));
                    p.detail = why.to_owned();
                }
                p
            }
            CommandError::ModuleDisabled => Problem::new(
                StatusCode::NOT_FOUND,
                "module.disabled",
                "this module is disabled",
            ),
            CommandError::SubscriptionEnded => Problem::new(
                StatusCode::CONFLICT,
                "subscription.ended",
                "اشتراک این امکان تمام شده است. داده‌هایتان را می‌توانید ببینید و خروجی \
                 بگیرید؛ برای تغییر، آن را از صفحهٔ «امکانات سایت» تمدید کنید.",
            ),
            CommandError::ModuleUnknown => {
                Problem::new(StatusCode::NOT_FOUND, "module.unknown", "unknown module")
            }
            CommandError::CapabilityMissing(cap) => Problem::new(
                StatusCode::CONFLICT,
                "capability.missing",
                format!("missing capability: {cap}"),
            ),
            CommandError::EntitlementMissing(feature) => Problem::new(
                StatusCode::CONFLICT,
                "entitlement.missing",
                format!("this site is not entitled to {feature}"),
            ),
            CommandError::ChangesetNotFound => Problem::changeset_not_found(),
            CommandError::ChangesetDecided => Problem::new(
                StatusCode::CONFLICT,
                "changeset.decided",
                "this changeset was already applied or rejected",
            ),
            CommandError::ChangesetStale => Problem::new(
                StatusCode::CONFLICT,
                "changeset.stale",
                "a page changed after this changeset was proposed",
            ),
            CommandError::Busy => Problem::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "server.busy",
                "the server is busy; try again",
            ),
            CommandError::PaymentUnavailable => Problem::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "payment.unavailable",
                "the payment gateway is unavailable; try again shortly",
            ),
            CommandError::ChangesetOp {
                op,
                command,
                source,
            } => {
                let mut p = Problem::from(*source);
                p.detail = format!("operation {op} ({command}): {}", p.detail);
                p
            }
            CommandError::Other(err) => {
                match err.downcast_ref::<karb_module_fleet::DemoRefused>() {
                    // Refused by a record's own hook, with its field.
                    Some(refused) => Problem::invalid(refused.0.clone()),
                    None => match err.downcast_ref::<CommandError>() {
                        Some(CommandError::Invalid(fields)) => Problem::invalid(fields.clone()),
                        _ => Problem::internal(&err),
                    },
                }
            }
        }
    }
}

/// The engine's chat answers with the codes the kernel's turn has, and one
/// more: `agent.paused`, a kill switch.
impl From<ChatError> for Problem {
    fn from(e: ChatError) -> Problem {
        match e {
            ChatError::Missing => AgentError::Missing.into(),
            ChatError::Off => AgentError::Off.into(),
            ChatError::NoLocalModel => AgentError::NoLocalModel.into(),
            ChatError::PicturesOff => AgentError::PicturesOff.into(),
            ChatError::PicturesLocalOnly => AgentError::PicturesLocalOnly.into(),
            ChatError::PictureUnreadable => AgentError::PictureUnreadable.into(),
            ChatError::Unavailable(detail) => AgentError::Unavailable(detail).into(),
            // A chat run is under no engine money limit, so never met.
            ChatError::OverBudget => AgentError::Unavailable("over budget".to_owned()).into(),
            ChatError::InsufficientFunds {
                needed_rial,
                available_rial,
            } => AgentError::InsufficientFunds {
                needed_rial,
                available_rial,
            }
            .into(),
            ChatError::ConversationNotFound => AgentError::ConversationNotFound.into(),
            ChatError::TurnInProgress => AgentError::TurnInProgress.into(),
            ChatError::Paused => Problem::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "agent.paused",
                "the assistant is paused on this site",
            ),
            // The same code, so that a client which knows only it still says
            // "paused".
            ChatError::Stopped { charged_rial } => {
                let mut p = Problem::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "agent.paused",
                    "the assistant was paused before the answer was finished",
                );
                p.number = Some(Number::Unfinished(charged_rial));
                p
            }
            ChatError::Other(err) => AgentError::Other(err).into(),
        }
    }
}

impl From<AgentError> for Problem {
    fn from(e: AgentError) -> Problem {
        match e {
            AgentError::Unavailable(detail) => {
                tracing::warn!(%detail, "ai provider unavailable");
                Problem::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "agent.unavailable",
                    "the ai service is unavailable; try again shortly",
                )
            }
            AgentError::Missing => Problem::from(CommandError::CapabilityMissing("ai".into())),
            AgentError::ConversationNotFound => Problem::conversation_not_found(),
            AgentError::InsufficientFunds {
                needed_rial,
                available_rial,
            } => Problem::new(
                StatusCode::PAYMENT_REQUIRED,
                "wallet.insufficient_funds",
                format!(
                    "the wallet cannot cover this: needed {needed_rial} rial, \
                     available {available_rial} rial"
                ),
            ),
            AgentError::TurnInProgress => Problem::new(
                StatusCode::CONFLICT,
                "agent.turn_in_progress",
                "this message is still being answered; try again shortly",
            ),
            AgentError::Off => Problem::new(
                StatusCode::FORBIDDEN,
                "ai.off",
                "ai is switched off in this site's settings",
            ),
            AgentError::NoLocalModel => Problem::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "ai.no_local_model",
                "this site uses a local model only and none is set up",
            ),
            AgentError::PicturesOff => Problem::new(
                StatusCode::FORBIDDEN,
                "ai.pictures_off",
                "reading pictures is switched off in this site's settings",
            ),
            AgentError::PicturesLocalOnly => Problem::new(
                StatusCode::FORBIDDEN,
                "ai.pictures_local_only",
                "this site uses a local model only and no picture is sent",
            ),
            AgentError::PictureUnreadable => Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "ai.picture_unreadable",
                "the model could not read this picture",
            ),
            AgentError::Other(err) => Problem::internal(&err),
        }
    }
}

impl From<JsonRejection> for Problem {
    fn from(r: JsonRejection) -> Problem {
        Problem::new(r.status(), "request.malformed", r.body_text())
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let mut body = Map::new();
        body.insert("type".into(), json!(format!("/errors/{}", self.code)));
        body.insert("code".into(), json!(self.code));
        body.insert(
            "title".into(),
            json!(self.status.canonical_reason().unwrap_or("Error")),
        );
        body.insert("status".into(), json!(self.status.as_u16()));
        body.insert("detail".into(), json!(self.detail));
        match self.number {
            Some(Number::CurrentVersion(v)) => {
                body.insert("current_version".into(), json!(v));
            }
            Some(Number::Left(n)) => {
                body.insert("left".into(), json!(n));
            }
            Some(Number::Unfinished(charged)) => {
                body.insert("unfinished".into(), json!(true));
                if let Some(rial) = charged {
                    body.insert("charged_rial".into(), json!(rial));
                }
            }
            Some(Number::Wait(_)) | None => {}
        }
        if let Some(errors) = self.errors {
            body.insert("errors".into(), json!(errors.messages));
            body.insert("error_codes".into(), json!(errors.codes));
        }
        let mut res = (self.status, Json(Value::Object(body))).into_response();
        res.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/problem+json"),
        );
        match self.number {
            Some(Number::Wait(nanos)) => RateLimiter::full(Duration::nanoseconds(nanos), res),
            _ => res,
        }
    }
}

#[cfg(test)]
mod refused_by_a_record {
    use super::Problem;
    use karb_core::sdk::{CommandError, FieldErrors};

    /// A record's own check refuses inside the write, so its refusal arrives
    /// wrapped: it is still the caller's field to correct, not our fault.
    #[test]
    fn a_wrapped_refusal_answers_422_with_its_field() {
        let mut fields = FieldErrors::default();
        fields.insert("/from".to_owned(), "overlap".to_owned(), "taken".to_owned());
        let wrapped = CommandError::Other(anyhow::Error::new(CommandError::Invalid(fields)));
        let problem = Problem::from(wrapped);
        let shown = format!("{problem:?}");
        assert!(shown.contains("422") && shown.contains("/from"), "{shown}");
    }
}
