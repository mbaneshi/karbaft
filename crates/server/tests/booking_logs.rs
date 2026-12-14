//! K6: nothing a visitor types into the booking form (name, mobile,
//! answers) reaches a `tracing` line. Its own test binary, so no other test
//! shares tracing's process-wide callsite cache with the capturing
//! subscriber.
#![cfg(feature = "appointments")]

mod booking_common;

use axum::http::StatusCode;
use booking_common::*;
use serde_json::json;
use std::sync::{Arc, Mutex};

/// A `tracing` writer into a shared buffer.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn public_logs_hold_no_personal_values() {
    let logs = Captured::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // Global (this binary holds this one test): every thread's lines,
    // spawned tasks and blocking pools included, reach the buffer.
    tracing::subscriber::set_global_default(subscriber).unwrap();
    let t = setup(Setup {
        service: json!({"questions": [{"key": "note", "label": "توضیح", "required": true}]}),
        ..Setup::default()
    })
    .await;
    let html = day_page(&t).await;
    let token = tokens(main_of(&html))[0].clone();
    let answer = "ANSWERSECRET";
    // Refused (bad mobile, missing answer), taken, then booked.
    hold(&t, &token, "0212SECRET", &[("q_0", answer)]).await;
    hold(&t, &token, MOBILE, &[]).await;
    let (s, _, _) = hold(&t, &token, MOBILE, &[("q_0", answer)]).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    hold(&t, &token, "09127654321", &[("q_0", answer)]).await;
    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(!text.is_empty(), "the capture works");
    for secret in [NAME, MOBILE, "0212SECRET", "09127654321", answer] {
        assert!(!text.contains(secret), "{secret} logged:\n{text}");
    }
}
