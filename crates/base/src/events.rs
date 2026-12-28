//! In-process event bus. Modules never call each other directly; they emit and
//! subscribe to events (for example, the live config reloads on SettingsChanged).

use tokio::sync::broadcast;

const CAPACITY: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    SettingsChanged {
        group: String,
    },
    /// An entity row was committed; `event` is `created`, `updated` or `deleted`.
    EntityChanged {
        type_: String,
        id: String,
        event: String,
    },
}

#[derive(Clone)]
pub struct Bus {
    tx: broadcast::Sender<Event>,
}

impl Bus {
    pub fn new() -> Bus {
        let (tx, _) = broadcast::channel(CAPACITY);
        Bus { tx }
    }

    /// Never fails: with no subscribers the event is simply dropped.
    pub fn emit(&self, e: Event) {
        let _ = self.tx.send(e);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }
}

impl Default for Bus {
    fn default() -> Self {
        Bus::new()
    }
}
