//! The one answer when a limit is full: 429 and a `Retry-After` that is true.

#![allow(dead_code)] // not every test file needs both

use axum::http::{HeaderMap, StatusCode, header};

/// The seconds a 429 tells to wait; anything else is a failure.
pub fn told(status: StatusCode, headers: &HeaderMap) -> i64 {
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let wait = headers.get(header::RETRY_AFTER).expect("Retry-After");
    let wait = wait.to_str().unwrap().parse().unwrap();
    assert!(wait >= 1, "{wait}");
    wait
}

/// [`told`], for a limit whose oldest hit was `ago` seconds before: what is
/// left of `window`, give or take the time the test itself took.
pub fn told_of(status: StatusCode, headers: &HeaderMap, window: i64, ago: i64) {
    let wait = told(status, headers);
    let left = window - ago;
    assert!((left - 30..=left).contains(&wait), "{wait} s, not {left}");
}
