//! EXPERIMENT (not for dev): a record type read from JSON instead of a Rust
//! struct. Everything a struct would have decided in code is off: no custom
//! check, no hooks, no public rule, no intake, no retention, no versions.

use super::*;

fn same(v: Value) -> Result<Value, serde_json::Error> {
    Ok(v)
}
fn no_check(_: &Value) -> Vec<(String, String)> {
    vec![]
}
fn no_write<'a>(
    _: &'a mut SqliteConnection,
    _: &'a Ctx,
    _: &'a str,
    _: &'a Value,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async { Ok(()) })
}
fn no_delete<'a>(
    _: &'a mut SqliteConnection,
    _: &'a Ctx,
    _: &'a str,
) -> BoxFuture<'a, anyhow::Result<()>> {
    Box::pin(async { Ok(()) })
}

impl EntityDef {
    /// `spec`: `{type, label, label_plural, title_field, schema}`.
    pub fn from_data(module: &str, spec: &Value) -> anyhow::Result<EntityDef> {
        let word = |k: &str| -> anyhow::Result<String> {
            spec[k]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| anyhow::anyhow!("data type: {k} must be a string"))
        };
        let type_ = word("type")?;
        anyhow::ensure!(is_identifier(module), "bad module id {module:?}");
        anyhow::ensure!(is_identifier(&type_), "bad type {type_:?}");
        let mut schema = spec["schema"].clone();
        // A struct's round trip drops undeclared keys; data has no struct,
        // so they are refused instead.
        schema["type"] = "object".into();
        schema["additionalProperties"] = false.into();
        let validator = jsonschema::validator_for(&schema)?;
        Ok(EntityDef {
            module: module.to_owned(),
            table: format!("{module}_{type_}"),
            label: word("label")?,
            label_plural: word("label_plural")?,
            title_field: word("title_field")?,
            version: 1,
            versioned: false,
            intake_fields: vec![],
            agent_proposes: false,
            delete_apart: false,
            retention_days: None,
            retention_where: None,
            audit_values: vec![],
            agent_fields: agent_fields(&schema),
            money_fields: money_fields(&schema),
            own_currency: schema["properties"].get("currency").is_some(),
            public: None,
            public_sql: None,
            phone_fields: fields_of_type(&schema, crate::types::PHONE),
            refs: vec![],
            referenced_by: vec![],
            held_by: &[],
            validator,
            canonical: same,
            check: no_check,
            on_created: no_write,
            on_updated: no_write,
            on_deleted: no_delete,
            schema,
            type_,
        })
    }
}
