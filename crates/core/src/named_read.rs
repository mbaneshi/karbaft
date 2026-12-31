//! A named read: what one module lets another read of it, by name. The owner
//! declares it with `ModuleBuilder::named_read`; the reader says the name
//! under `asks` in its manifest and asks with `Db::ask`, `Read::ask` or
//! `Tx::ask`. Neither names the other's crate, tables or fields.
//!
//! ```ignore
//! m.named_read(
//!     NamedRead::new("licenses.one")
//!         .value("licence").gives(&["id", "title", "issuer"])
//!         .rows("items").gives(&["kind", "seq", "label"])
//!         .narrow_by(&["id"])
//!         .load(one),
//! );
//! ```
//!
//! No person's right is asked: the owner chose what leaves, the reader said
//! in its manifest that it takes it. What it then shows, it answers for.

use crate::module_db::Read;
use crate::public_page::PageFuture;
use serde_json::Value;

/// Makes the answer: one object, a key for each part. It gets a [`Read`] with
/// the owner's records, and what the reader narrowed by. Inside a reader's
/// open write it sees that write. It writes nothing. `PageError::NotFound`:
/// there is no such thing.
pub(crate) type Load = for<'a> fn(&'a mut Read, Value) -> PageFuture<'a>;

/// One section of the answer.
#[expect(dead_code, reason = "names first; the inside is the next commit")]
pub(crate) struct Part {
    pub key: &'static str,
    /// Rows, or one object.
    pub rows: bool,
    /// Exactly these leave the module, whatever `load` answered.
    pub gives: &'static [&'static str],
}

#[expect(dead_code, reason = "names first; the inside is the next commit")]
pub struct NamedRead {
    pub(crate) name: &'static str,
    pub(crate) parts: Vec<Part>,
    pub(crate) narrow: &'static [&'static str],
    pub(crate) load: Option<Load>,
}

impl NamedRead {
    /// `name`: `<module>.<name>`. It is kept for good; a changed meaning is a
    /// new name.
    pub fn new(name: &'static str) -> NamedRead {
        NamedRead {
            name,
            parts: Vec::new(),
            narrow: &[],
            load: None,
        }
    }

    /// A part that is one object.
    pub fn value(self, key: &'static str) -> NamedRead {
        self.part(key, false)
    }

    /// A part that is rows.
    pub fn rows(self, key: &'static str) -> NamedRead {
        self.part(key, true)
    }

    /// The fields of the part before it that another module gets. A part
    /// without them stays with the owner.
    pub fn gives(mut self, fields: &'static [&'static str]) -> NamedRead {
        if let Some(part) = self.parts.last_mut() {
            part.gives = fields;
        }
        self
    }

    /// What a reader may narrow by, each to one text, number or yes/no.
    pub fn narrow_by(mut self, names: &'static [&'static str]) -> NamedRead {
        self.narrow = names;
        self
    }

    pub fn load(mut self, load: Load) -> NamedRead {
        self.load = Some(load);
        self
    }

    fn part(mut self, key: &'static str, rows: bool) -> NamedRead {
        let gives = &[];
        self.parts.push(Part { key, rows, gives });
        self
    }
}
