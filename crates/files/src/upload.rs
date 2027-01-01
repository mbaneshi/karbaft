//! What a small upload waits for: the site's room, a member's turn, and its
//! own body.

use crate::Storage;
use chrono::{DateTime, Utc};
use futures_util::{Stream, StreamExt};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a `small` upload body may take. A slow client holds a
/// connection, and a member's one upload slot, for as long as the server
/// waits for it, so both bounds are on.
#[derive(Debug, Clone, Copy)]
pub struct UploadTimeouts {
    /// No byte for this long ends the upload.
    pub idle: Duration,
    /// The whole body must have arrived by then, however it trickles.
    pub total: Duration,
}

impl Default for UploadTimeouts {
    /// 10 MiB in 2 minutes is about 90 KiB/s: slow links still finish.
    fn default() -> Self {
        UploadTimeouts {
            idle: Duration::from_secs(20),
            total: Duration::from_secs(120),
        }
    }
}

/// Why an upload body was not read.
#[derive(Debug)]
pub enum BodyError {
    TooLarge,
    TimedOut,
    Interrupted,
}

/// Members with an upload under way.
#[derive(Default)]
pub struct MemberTurns {
    busy: Arc<Mutex<HashSet<String>>>,
}

impl MemberTurns {
    /// The member's one upload, or `None` while another is under way. Taken
    /// before the body is read and held until the file is stored: one body
    /// per member in memory, and uploads arriving together cannot all pass
    /// the file count. A slow client holds up nobody but itself.
    pub fn take(&self, subject: &str) -> Option<MemberTurn> {
        let mut busy = self.busy.lock().expect("not poisoned");
        busy.insert(subject.to_owned()).then(|| MemberTurn {
            busy: self.busy.clone(),
            subject: subject.to_owned(),
        })
    }
}

/// Frees the member's turn when dropped.
pub struct MemberTurn {
    busy: Arc<Mutex<HashSet<String>>>,
    subject: String,
}

impl Drop for MemberTurn {
    fn drop(&mut self) {
        let mut busy = self.busy.lock().expect("not poisoned");
        busy.remove(&self.subject);
    }
}

/// Reads an upload body of at most `max` bytes, giving up when it stalls or
/// drags on past `t`.
pub async fn read_body<B: AsRef<[u8]>, E>(
    body: impl Stream<Item = Result<B, E>>,
    t: UploadTimeouts,
    max: u64,
) -> Result<Vec<u8>, BodyError> {
    let read = async {
        let mut stream = std::pin::pin!(body);
        let mut out = Vec::new();
        loop {
            match tokio::time::timeout(t.idle, stream.next()).await {
                Err(_) => return Err(BodyError::TimedOut),
                Ok(None) => return Ok(out),
                Ok(Some(Err(_))) => return Err(BodyError::Interrupted),
                Ok(Some(Ok(chunk))) => {
                    if (out.len() + chunk.as_ref().len()) as u64 > max {
                        return Err(BodyError::TooLarge);
                    }
                    out.extend_from_slice(chunk.as_ref());
                }
            }
        }
    };
    tokio::time::timeout(t.total, read)
        .await
        .unwrap_or(Err(BodyError::TimedOut))
}

impl Storage {
    /// Whether the site can hold `incoming` more bytes under `cap` (0 = no
    /// cap). Concurrent uploads can overshoot by at most what they carry at
    /// once.
    pub async fn has_room(
        &self,
        cap: u64,
        incoming: u64,
        now: DateTime<Utc>,
    ) -> Result<bool, sqlx::Error> {
        if cap == 0 {
            return Ok(true);
        }
        let used = self.bytes_held(now).await?;
        Ok(used.saturating_add(incoming) <= cap)
    }
}
