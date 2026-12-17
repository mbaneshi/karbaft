//! One-time codes sent to a phone: the parts end users (#91) and dashboard
//! users (#192) share. Each keeps its own table; a code is stored only as a
//! hash, compared without an early exit, and burnt after too many misses.

use chrono::{DateTime, Utc};
use rand::RngExt;
use sha2::{Digest, Sha256};

/// Digits in a code.
pub const CODE_DIGITS: u32 = 6;

#[derive(Debug, thiserror::Error)]
pub enum CodeError {
    /// Not an Iranian mobile number.
    #[error("invalid phone number")]
    InvalidPhone,
    /// A code was sent to this phone too recently.
    #[error("a code was sent recently")]
    TooSoon { wait_secs: i64 },
    /// No live code for this phone (never sent, expired, used or burnt).
    #[error("no live code")]
    NoCode,
    /// The code is wrong; `left` tries remain.
    #[error("wrong code")]
    WrongCode { left: i64 },
    /// The code was wrong too often and is gone; ask for a new one.
    #[error("too many wrong codes")]
    Burnt,
    /// The phone already belongs to another account.
    #[error("the phone is taken")]
    PhoneTaken,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for CodeError {
    fn from(e: sqlx::Error) -> Self {
        CodeError::Other(e.into())
    }
}

pub(crate) fn sha_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The stored hash of `code` sent to `phone`, in its table's `domain`.
pub(crate) fn code_hash(domain: &str, phone: &str, code: &str) -> String {
    sha_hex(&format!("{domain}\n{phone}\n{code}"))
}

/// Equal-length comparison without an early exit.
pub(crate) fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

pub(crate) fn new_code() -> String {
    let n = rand::rng().random_range(0..10u32.pow(CODE_DIGITS));
    format!("{n:0width$}", width = CODE_DIGITS as usize)
}

/// A typed code with Persian and Arabic-Indic digits made ASCII, spaces gone.
pub(crate) fn ascii_code(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace())
        .filter_map(|c| match c {
            '۰'..='۹' => char::from_digit(c as u32 - '۰' as u32, 10),
            '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10),
            c => Some(c),
        })
        .collect()
}

/// What a stored code says about a typed one.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Judged {
    Right,
    Expired,
    /// Wrong; store `attempts`, `left` tries remain.
    Wrong {
        attempts: i64,
        left: i64,
    },
    /// Wrong once too often: delete the code.
    Burnt,
}

/// Judges a typed code (already hashed) against a stored row.
pub(crate) fn judge(
    stored: &str,
    expires_at: &str,
    attempts: i64,
    typed: &str,
    max_attempts: i64,
    now: DateTime<Utc>,
) -> Judged {
    if expires_at <= crate::clock::to_db(now).as_str() {
        return Judged::Expired;
    }
    if same(stored, typed) {
        return Judged::Right;
    }
    let attempts = attempts + 1;
    match max_attempts - attempts {
        left if left <= 0 => Judged::Burnt,
        left => Judged::Wrong { attempts, left },
    }
}

/// The last three digits of a phone: all an audit event may carry (K6).
pub fn phone_end(phone: &str) -> String {
    let d: Vec<char> = phone.chars().filter(char::is_ascii_digit).collect();
    d[d.len().saturating_sub(3)..].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn codes_hashes_and_judging() {
        for _ in 0..50 {
            let c = new_code();
            assert_eq!(c.len(), 6);
            assert!(c.bytes().all(|b| b.is_ascii_digit()));
        }
        let h = code_hash("d", "09121234567", "123456");
        assert!(same(&h, &code_hash("d", "09121234567", "123456")));
        assert!(!same(&h, &code_hash("e", "09121234567", "123456")));
        assert!(!same("ab", "abc"));
        assert_eq!(ascii_code(" ۱۲٣ 456"), "123456");
        assert_eq!(phone_end("09121234567"), "567");
        let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let later = crate::clock::to_db(now + chrono::Duration::minutes(1));
        assert_eq!(judge("a", &later, 0, "a", 5, now), Judged::Right);
        assert_eq!(
            judge("a", &later, 0, "b", 5, now),
            Judged::Wrong {
                attempts: 1,
                left: 4
            }
        );
        assert_eq!(judge("a", &later, 4, "b", 5, now), Judged::Burnt);
        assert_eq!(
            judge("a", &crate::clock::to_db(now), 0, "a", 5, now),
            Judged::Expired
        );
    }
}
