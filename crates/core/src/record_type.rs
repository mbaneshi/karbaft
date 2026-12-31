//! What a read needs to know of a record type, and nothing else of it.

#[derive(Clone, Copy)]
pub(crate) struct RecordType<'a> {
    pub(crate) name: &'a str,
    pub(crate) table: &'a str,
    pub(crate) schema: &'a serde_json::Value,
    /// The field that holds the customer a record belongs to.
    pub(crate) owner: Option<&'static str>,
}

/// A [`RecordType`] held: what a hook keeps of its module's types.
#[derive(Debug, Clone)]
pub(crate) struct Kin {
    name: String,
    table: String,
    schema: serde_json::Value,
    owner: Option<&'static str>,
}

impl Kin {
    pub(crate) fn of(t: RecordType<'_>) -> Kin {
        Kin {
            name: t.name.to_owned(),
            table: t.table.to_owned(),
            schema: t.schema.clone(),
            owner: t.owner,
        }
    }

    pub(crate) fn record_type(&self) -> RecordType<'_> {
        RecordType {
            name: &self.name,
            table: &self.table,
            schema: &self.schema,
            owner: self.owner,
        }
    }
}

/// The names of a module's commands, set once they are built.
pub(crate) type Commanded =
    std::sync::OnceLock<(std::sync::Arc<dyn crate::clock::Clock>, Vec<String>)>;

/// Whose rows a read or a write reaches, of a type that has an owner. A type
/// without one is reached as ever.
#[derive(Clone, Default)]
pub(crate) enum Sees {
    /// Nobody was named ([`crate::module_db::Db::caller`]), or an agent: an
    /// error, so that forgetting never shows everybody's.
    #[default]
    Unsaid,
    /// The server's read of a module that names no caller: as `Unsaid`, and
    /// told nothing of what waits.
    Unnamed,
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
