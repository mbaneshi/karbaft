//! Argon2 (about 19 MiB and a core per call) and its queue, the new-password
//! rule, tokens and why a sign-in fails. Uses nothing else of the kernel.

use anyhow::anyhow;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use tokio::sync::Semaphore;

pub(crate) fn token_hash(token: &str) -> String {
    crate::hash::sha256_hex(token.as_bytes())
}

pub(crate) fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("invalid credentials")]
    InvalidCredentials,
    /// Every password-hashing slot stayed busy past the wait limit.
    #[error("too many concurrent password checks")]
    Busy,
    /// The current password given for a change is not the user's.
    #[error("current password is wrong")]
    WrongPassword,
    /// A new password that fails [`check_new_password`].
    #[error("{0}")]
    WeakPassword(String),
    /// A one-time setup link past its expiry. The row stays, so the site
    /// can still send this owner a new one (#355).
    #[error("the link has expired")]
    Expired,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for AuthError {
    fn from(e: sqlx::Error) -> Self {
        AuthError::Other(e.into())
    }
}

/// The shortest new password accepted, in characters (H0-10).
pub const MIN_PASSWORD_CHARS: usize = 8;

/// The rule for a new password: at least [`MIN_PASSWORD_CHARS`]
/// characters and not only spaces.
pub fn check_new_password(password: &str) -> Result<(), AuthError> {
    if password.trim().is_empty() || password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(AuthError::WeakPassword(format!(
            "a password needs at least {MIN_PASSWORD_CHARS} characters"
        )));
    }
    Ok(())
}

/// Verified against when the username is unknown, so an unknown account waits
/// and works like a known one. A hash at the current Argon2 parameters.
pub(crate) const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$s0kmfBVPQ+A24FcusNUTXA$fuR4Hy4aduz0zhJBNj/hEVAOsyM0WmZKNRvoDV+AUAI";

/// Password checks and hashes that run at once; the rest wait their turn.
pub const PASSWORD_SLOTS: usize = 2;

/// How long a request waits for its turn before it is told to try again.
const REQUEST_WAIT: Duration = Duration::from_secs(2);

/// How long the command line waits: there is no client to hold up.
const COMMAND_WAIT: Duration = Duration::from_secs(60);

struct Slots {
    permits: Arc<Semaphore>,
    running: AtomicUsize,
    peak: AtomicUsize,
}

impl Slots {
    fn new(n: usize) -> Arc<Slots> {
        Arc::new(Slots {
            permits: Arc::new(Semaphore::new(n)),
            running: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        })
    }
}

/// The one set of slots of this process.
static SHARED: LazyLock<Arc<Slots>> = LazyLock::new(|| Slots::new(PASSWORD_SLOTS));

/// The queue in front of Argon2, which only this file runs. Waiters are served
/// in arrival order; one that waits too long gets [`AuthError::Busy`].
#[derive(Clone)]
pub struct PasswordGate {
    slots: Arc<Slots>,
    wait: Duration,
}

impl PasswordGate {
    /// A gate with its own slots, never more than [`PASSWORD_SLOTS`], so a
    /// test can hold or count them. Product code uses [`Self::standard`].
    pub fn new(slots: usize, wait: Duration) -> PasswordGate {
        PasswordGate {
            slots: Slots::new(slots.min(PASSWORD_SLOTS)),
            wait,
        }
    }

    /// The process's shared slots, with the wait of a request.
    pub fn standard() -> PasswordGate {
        PasswordGate {
            slots: SHARED.clone(),
            wait: REQUEST_WAIT,
        }
    }

    /// The process's shared slots, with the wait of the command line.
    pub(crate) fn command() -> PasswordGate {
        PasswordGate {
            slots: SHARED.clone(),
            wait: COMMAND_WAIT,
        }
    }

    /// The underlying semaphore, so tests can hold permits.
    pub fn semaphore(&self) -> Arc<Semaphore> {
        self.slots.permits.clone()
    }

    /// The most Argon2 calls that ever ran at once on these slots.
    pub fn peak(&self) -> usize {
        self.slots.peak.load(Ordering::SeqCst)
    }
}

impl PasswordGate {
    pub(crate) async fn hash(&self, password: &str) -> Result<String, AuthError> {
        let password = password.to_owned();
        let phc = self
            .run(move || {
                Argon2::default()
                    .hash_password(password.as_bytes())
                    .map(|h| h.to_string())
                    .map_err(|e| anyhow!("hashing password: {e}"))
            })
            .await??;
        Ok(phc)
    }

    pub(crate) async fn verify(&self, password: &str, phc: &str) -> Result<bool, AuthError> {
        let (password, phc) = (password.to_owned(), phc.to_owned());
        self.run(move || {
            PasswordHash::new(&phc).is_ok_and(|h| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &h)
                    .is_ok()
            })
        })
        .await
    }

    /// Runs `f` off the async threads once a slot is free. Giving up while
    /// waiting leaves the queue; the slot travels with `f`, so a caller
    /// that goes away does not free it while `f` still runs.
    async fn run<T, F>(&self, f: F) -> Result<T, AuthError>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let slots = self.slots.clone();
        let permit = tokio::time::timeout(self.wait, self.semaphore().acquire_owned())
            .await
            .map_err(|_| AuthError::Busy)?
            .map_err(|e| AuthError::Other(e.into()))?;
        tokio::task::spawn_blocking(move || {
            let running = slots.running.fetch_add(1, Ordering::SeqCst) + 1;
            slots.peak.fetch_max(running, Ordering::SeqCst);
            let out = f();
            slots.running.fetch_sub(1, Ordering::SeqCst);
            drop(permit);
            out
        })
        .await
        .map_err(|e| AuthError::Other(e.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An unknown account must cost what a known one costs.
    #[test]
    fn the_dummy_hash_has_the_current_parameters() {
        let dummy = PasswordHash::new(super::DUMMY_HASH).expect("parses");
        let fresh = Argon2::default()
            .hash_password(b"any password at all")
            .expect("hashes")
            .to_string();
        let fresh = PasswordHash::new(&fresh).expect("parses");
        assert_eq!(dummy.algorithm, fresh.algorithm);
        assert_eq!(dummy.version, fresh.version);
        assert_eq!(dummy.params, fresh.params);
        assert_eq!(dummy.hash.map(|h| h.len()), fresh.hash.map(|h| h.len()));
    }
}
