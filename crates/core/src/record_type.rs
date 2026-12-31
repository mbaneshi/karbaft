//! What a read needs to know of a record type, and nothing else of it.

#[derive(Clone, Copy)]
pub(crate) struct RecordType<'a> {
    pub(crate) name: &'a str,
    pub(crate) table: &'a str,
    pub(crate) schema: &'a serde_json::Value,
    pub(crate) changes: &'static [crate::shape_change::Change],
    /// The field that holds the customer a record belongs to.
    pub(crate) owner: Option<&'static str>,
}

/// Whose rows a read or a write reaches, of a type that has an owner. A type
/// without one is reached as ever.
#[derive(Clone, Default)]
pub(crate) enum Sees {
    /// Nobody was named ([`crate::module_db::Db::caller`]), or an agent: an
    /// error, so that forgetting never shows everybody's.
    #[default]
    Unsaid,
    /// Staff and the site's jobs, with whatever right the command asked.
    All,
    /// A signed-in customer: their own.
    Own(String),
    /// A visitor who is not signed in.
    Nothing,
}

impl Sees {
    /// The refusal of a type with an owner when nobody was named.
    pub(crate) fn unsaid(kind: &str) -> anyhow::Error {
        anyhow::anyhow!("{kind} is a customer's: ask through db.caller(ctx) (no agent yet)")
    }
}
