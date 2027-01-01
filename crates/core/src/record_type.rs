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

/// Whether a type of this schema has no field `key`. Never true of a schema
/// that takes keys it does not list: there every key is data.
pub(crate) fn unknown_key(schema: &serde_json::Value, key: &str) -> bool {
    let open = !matches!(
        schema.get("additionalProperties"),
        None | Some(serde_json::Value::Bool(false))
    );
    let props = schema.get("properties").and_then(|p| p.as_object());
    !open && props.is_some_and(|p| !p.contains_key(key))
}

/// A stored row as a read gives it: without the keys a save keeps for a newer
/// version and this one does not know.
pub(crate) fn known_only(schema: &serde_json::Value, data: &mut serde_json::Value) {
    if let Some(data) = data.as_object_mut() {
        data.retain(|key, _| !unknown_key(schema, key));
    }
}

/// A [`RecordType`] held: what a hook keeps of its module's types.
#[derive(Debug, Clone)]
pub(crate) struct Kin {
    name: String,
    table: String,
    schema: serde_json::Value,
    changes: &'static [crate::shape_change::Change],
    owner: Option<&'static str>,
}

impl Kin {
    pub(crate) fn of(t: RecordType<'_>) -> Kin {
        Kin {
            name: t.name.to_owned(),
            table: t.table.to_owned(),
            schema: t.schema.clone(),
            changes: t.changes,
            owner: t.owner,
        }
    }

    pub(crate) fn record_type(&self) -> RecordType<'_> {
        RecordType {
            name: &self.name,
            table: &self.table,
            schema: &self.schema,
            changes: self.changes,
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
