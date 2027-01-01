//! A refused send on a visitor's own page (cart, checkout, order) is answered
//! with a redirect, so that Back and reload never ask to send it again. What
//! was typed waits here for that one reader, in memory only: it is never
//! written down or logged, and goes after half an hour, on a restart, or when
//! [`MAX`] newer ones have come. The address holds only a random id.
//!
//! What a page's own command gave waits here in the same way: its address may
//! no longer open the page once the command is done.

use chrono::{DateTime, Duration, Utc};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;

/// The most kept at once; a form body is capped, so this bounds the memory.
const MAX: usize = 256;
const KEPT_FOR: Duration = Duration::minutes(30);

/// A refusal to be shown: the field errors and what was typed.
#[derive(Clone)]
pub(crate) struct Refusal {
    pub errors: BTreeMap<String, String>,
    pub values: BTreeMap<String, String>,
    /// Put off by a limit, not found wrong.
    pub limited: bool,
}

/// What waits: a refusal, or what a page's command gave.
#[derive(Clone)]
enum Waits {
    Refused(Refusal),
    Done(Value),
}

struct Entry {
    id: String,
    path: String,
    at: DateTime<Utc>,
    what: Waits,
}

#[derive(Default)]
pub struct Flash(Mutex<VecDeque<Entry>>);

impl Flash {
    /// Keeps `refusal` for the page at `path` and returns its id.
    pub(crate) fn keep(&self, path: &str, refusal: Refusal, now: DateTime<Utc>) -> String {
        self.put(path, Waits::Refused(refusal), now)
    }

    /// Keeps what a command gave for the page at `path` and returns its id.
    pub(crate) fn keep_done(&self, path: &str, gave: Value, now: DateTime<Utc>) -> String {
        self.put(path, Waits::Done(gave), now)
    }

    fn put(&self, path: &str, what: Waits, now: DateTime<Utc>) -> String {
        let id: String = rand::random::<[u8; 16]>()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mut kept = self.0.lock().unwrap_or_else(|p| p.into_inner());
        while kept.len() >= MAX || kept.front().is_some_and(|e| now - e.at >= KEPT_FOR) {
            kept.pop_front();
        }
        kept.push_back(Entry {
            id: id.clone(),
            path: path.to_owned(),
            at: now,
            what,
        });
        id
    }

    /// The refusal `id` names, for its own page only.
    pub(crate) fn read(&self, id: &str, path: &str, now: DateTime<Utc>) -> Option<Refusal> {
        match self.get(id, path, now)? {
            Waits::Refused(refusal) => Some(refusal),
            Waits::Done(_) => None,
        }
    }

    /// What the command gave that `id` names, for its own page only.
    pub(crate) fn done(&self, id: &str, path: &str, now: DateTime<Utc>) -> Option<Value> {
        match self.get(id, path, now)? {
            Waits::Done(gave) => Some(gave),
            Waits::Refused(_) => None,
        }
    }

    fn get(&self, id: &str, path: &str, now: DateTime<Utc>) -> Option<Waits> {
        let kept = self.0.lock().unwrap_or_else(|p| p.into_inner());
        kept.iter()
            .find(|e| e.id == id && e.path == path && now - e.at < KEPT_FOR)
            .map(|e| e.what.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_for_its_page_for_a_while_and_bounded() {
        let at = |secs: i64| DateTime::from_timestamp(1_800_000_000 + secs, 0).unwrap();
        let empty = Refusal {
            errors: BTreeMap::new(),
            values: BTreeMap::new(),
            limited: false,
        };
        let flash = Flash::default();
        let id = flash.keep("/a", empty.clone(), at(0));
        assert!(flash.read(&id, "/a", at(1799)).is_some());
        assert!(flash.read(&id, "/b", at(1)).is_none());
        assert!(flash.read(&id, "/a", at(1800)).is_none());
        // One kind is never read as the other.
        assert!(flash.done(&id, "/a", at(1)).is_none());
        let done = flash.keep_done("/a", Value::from(1), at(0));
        assert_eq!(flash.done(&done, "/a", at(1)), Some(Value::from(1)));
        assert!(flash.done(&done, "/b", at(1)).is_none());
        assert!(flash.read(&done, "/a", at(1)).is_none());
        for _ in 0..MAX {
            flash.keep("/b", empty.clone(), at(1));
        }
        assert!(flash.read(&id, "/a", at(2)).is_none());
        assert_eq!(flash.0.lock().unwrap().len(), MAX);
    }
}
