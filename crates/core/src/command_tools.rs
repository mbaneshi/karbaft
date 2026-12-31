//! Commands as agent tools: the command name with `.` as `__` (the registry
//! forbids `__` in command names, so the mapping is reversible) and the
//! input schema as the tool's parameters.

use crate::capability::ToolSpec;
use serde_json::{Value, json};

/// Notes for the server alone: no model and no key is given them.
pub const OUR_NOTES: &[&str] = &["x-sample-text"];

pub fn tool_name(command: &str) -> String {
    command.replace('.', "__")
}

pub fn command_name(tool: &str) -> String {
    tool.replace("__", ".")
}

/// Strip `$schema` and `title`; keep `$defs`/`definitions` for `$ref`s.
pub fn parameters(schema: &Value) -> Value {
    let mut obj = schema.as_object().cloned().unwrap_or_default();
    obj.remove("$schema");
    obj.remove("title");
    obj.entry("type").or_insert_with(|| json!("object"));
    Value::Object(obj)
}

/// One tool per entry of `Commands::list_for` output.
pub fn command_tools(list: &Value) -> Vec<ToolSpec> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|c| ToolSpec {
            name: tool_name(c["name"].as_str().unwrap_or_default()),
            description: c["description"].as_str().unwrap_or_default().to_owned(),
            parameters: parameters(&c["input_schema"]),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        assert_eq!(tool_name("page.set_block"), "page__set_block");
        assert_eq!(command_name("page__set_block"), "page.set_block");
    }

    #[test]
    fn parameters_strip_schema_and_title() {
        let p = parameters(&json!({"$schema": "x", "title": "T", "properties": {}}));
        assert_eq!(p, json!({"type": "object", "properties": {}}));
    }
}
