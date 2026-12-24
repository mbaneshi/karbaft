//! Meta's two messaging channels for the foreign lane: Instagram messaging
//! ([`instagram`]) and the official WhatsApp Cloud API ([`whatsapp`]). They sit in one
//! crate because they share the webhook rules and the Graph error shape ([`webhook`],
//! [`graph`]); each has a sender (`MessengerProvider`) and a hook (`InboundProvider`).
//!
//! The unofficial WhatsApp bridge is not this: it stays limited to the owner's own number.
//!
//! **Unconfirmed.** Paths, field names and error codes are from Meta's public documentation
//! as read (see the adapter facts spec) and are worth re-checking against a real test
//! account before a go-live. No token or secret ever enters an error or a `Debug` output,
//! and a response body is never copied into an error.

pub mod graph;
pub mod instagram;
pub mod refresh;
pub mod webhook;
pub mod whatsapp;
