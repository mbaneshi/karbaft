//! Limits on how often something may be done: a module declares them when it
//! registers, an address takes a use of one or several. Counted in memory, so a
//! restart forgets them; a key is held only as a hash, until its window ends.

use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Keys one limit holds; full, a new key is refused and no live one is lost.
const MAX_KEYS: usize = 10_000;

/// Changes at every start, so a hash says nothing of its key afterwards.
static SECRET: LazyLock<[u8; 32]> = LazyLock::new(rand::random);

type Key = [u8; 32];

fn hidden(key: &str) -> Key {
    let both = Sha256::new().chain_update(*SECRET).chain_update(key);
    both.finalize().into()
}

struct One {
    number: usize,
    window: TimeDelta,
    keys: HashMap<Key, VecDeque<DateTime<Utc>>>,
}

impl One {
    fn forget(&mut self, now: DateTime<Utc>) {
        let from = now - self.window;
        self.keys.retain(|_, uses| {
            uses.retain(|at| *at > from);
            !uses.is_empty()
        });
    }

    /// Counts a use, or says how long until there is room for one.
    fn take(&mut self, key: Key, now: DateTime<Utc>) -> Result<(), TimeDelta> {
        if self.keys.len() >= MAX_KEYS && !self.keys.contains_key(&key) {
            self.forget(now);
            if self.keys.len() >= MAX_KEYS {
                return Err(self.window);
            }
        }
        let uses = self.keys.entry(key).or_default();
        uses.retain(|at| *at > now - self.window);
        if uses.len() < self.number {
            uses.push_back(now);
            return Ok(());
        }
        let wait = uses
            .front()
            .map_or(self.window, |at| *at + self.window - now);
        if uses.is_empty() {
            self.keys.remove(&key);
        }
        Err(wait)
    }

    fn give_back(&mut self, key: &Key, at: DateTime<Utc>) {
        if let Some(uses) = self.keys.get_mut(key) {
            if let Some(i) = uses.iter().rposition(|u| *u == at) {
                uses.remove(i);
            }
            if uses.is_empty() {
                self.keys.remove(key);
            }
        }
    }
}

/// The limits one module declared, and what they have counted.
#[derive(Default)]
pub struct Limits(Mutex<HashMap<&'static str, One>>);

impl Limits {
    fn lock(&self) -> MutexGuard<'_, HashMap<&'static str, One>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// At most `number` uses of `name` by one key in any `window`. One name
    /// twice, or a window of zero, stops the start.
    pub fn declare(&self, name: &'static str, number: u32, window: Duration) {
        assert!(!window.is_zero(), "the limit {name} has no window");
        let one = One {
            number: number as usize,
            window: TimeDelta::from_std(window).expect("a window that fits"),
            keys: HashMap::new(),
        };
        let twice = self.lock().insert(name, one).is_some();
        assert!(!twice, "the limit {name} is declared twice");
    }

    /// Drops every use older than its window, and the keys left with none.
    pub fn forget(&self, now: DateTime<Utc>) {
        self.lock().values_mut().for_each(|one| one.forget(now));
    }
}

/// The uses one call took.
#[must_use = "dropped, the uses stay counted"]
pub struct Used {
    limits: Arc<Limits>,
    taken: Vec<(&'static str, Key)>,
    at: DateTime<Utc>,
}

impl Used {
    /// What succeeded, or stored nothing, does not count.
    pub fn give_back(self) {
        let mut all = self.limits.lock();
        for (name, key) in &self.taken {
            if let Some(one) = all.get_mut(name) {
                one.give_back(key, self.at);
            }
        }
    }
}

/// Why a call takes nothing.
pub enum Refused<'a> {
    /// The longest of the waits until all have room, in whole seconds, rounded up.
    Full(Duration),
    Unknown(&'a str),
    /// No key: everyone without one would be counted as one.
    NoKey(&'a str),
}

impl Limits {
    /// One use of each `(limit, key)`, all or none. An empty key is an error.
    pub fn take<'a>(
        self: &Arc<Self>,
        asks: &[(&'a str, &str)],
        now: DateTime<Utc>,
    ) -> Result<Used, Refused<'a>> {
        if let Some((name, _)) = asks.iter().find(|(_, key)| key.is_empty()) {
            return Err(Refused::NoKey(name));
        }
        let mut all = self.lock();
        if let Some((name, _)) = asks.iter().find(|(name, _)| !all.contains_key(*name)) {
            return Err(Refused::Unknown(name));
        }
        let (mut taken, mut wait) = (Vec::new(), None);
        for (name, key) in asks {
            let (&name, _) = all.get_key_value(*name).expect("looked for above");
            let key = hidden(key);
            match all.get_mut(name).expect("just found").take(key, now) {
                Ok(()) => taken.push((name, key)),
                Err(w) => wait = wait.max(Some(w)),
            }
        }
        let Some(wait) = wait else {
            let limits = self.clone();
            return Ok(Used {
                limits,
                taken,
                at: now,
            });
        };
        for (name, key) in &taken {
            all.get_mut(name).expect("just taken").give_back(key, now);
        }
        let wait = wait.to_std().unwrap_or_default();
        let part = u64::from(wait.subsec_nanos() > 0);
        Err(Refused::Full(Duration::from_secs(wait.as_secs() + part)))
    }
}

/// A key that shows nothing of `text`, the same until the next start.
pub fn opaque(text: &str) -> String {
    hidden(text).iter().map(|b| format!("{b:02x}")).collect()
}
