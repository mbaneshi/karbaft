//! What a read needs to know of a record type, and nothing else of it.

#[derive(Clone, Copy)]
pub(crate) struct RecordType<'a> {
    pub(crate) name: &'a str,
    pub(crate) table: &'a str,
    pub(crate) schema: &'a serde_json::Value,
    pub(crate) changes: &'static [crate::shape_change::Change],
}
