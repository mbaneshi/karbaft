//! The contract: one description of everything a shell may send and draw
//! (target architecture, part 1). `export` reads the same registries the
//! running site serves at `/v1/commands`, `/v1/modules`, `/v1/schema` and
//! `/v1/views`, with nothing that belongs to one site (no on/off state, no
//! permission filter, no time). `breaking` compares two exports and names
//! what a client built for the older one would lose.

use crate::app::AppState;
use karb_core::site::source;
use karb_core::view;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The shape of the exported document. It changes only when a key of the
/// document itself is renamed or removed, never when a module adds a command.
pub const FORMAT: u32 = 1;

/// `{format, karb, commands, records, settings, views, reads, sources}`.
pub fn export(state: &AppState) -> Value {
    let mut records: Vec<Value> = Vec::new();
    if let Value::Array(modules) = state.modules.list() {
        for m in modules {
            let id = m["id"].clone();
            for e in m["entities"].as_array().into_iter().flatten() {
                let mut e = e.clone();
                e["module"] = id.clone();
                records.push(e);
            }
        }
    }
    records.sort_by(|a, b| key(a, "type").cmp(key(b, "type")));
    let settings = state.registry.schemas()["groups"].take();
    json!({
        "format": FORMAT,
        "karb": crate::api::site::VERSION,
        "commands": state.commands.list(),
        "records": records,
        "settings": settings,
        "views": view::views_json(),
        "reads": view::reads_json(),
        "sources": source::sources_json(),
    })
}

fn key<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}

/// The items of `doc[section]` by their `id` key.
fn by<'a>(doc: &'a Value, section: &str, id: &str) -> BTreeMap<&'a str, &'a Value> {
    doc[section]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| Some((v[id].as_str()?, v)))
        .collect()
}

fn props(schema: &Value) -> Option<&Map<String, Value>> {
    schema["properties"].as_object()
}

fn required(schema: &Value) -> Vec<&str> {
    let all = schema["required"].as_array().into_iter().flatten();
    all.filter_map(Value::as_str).collect()
}

/// What a client built for `old` loses on `new`, one plain line each; empty
/// when `new` only adds. Checked: a command, record type, settings group,
/// view, read or source that is gone; a field of a command's input, a
/// record or a settings group that is gone; a command input that now
/// requires a field it did not; a command a visitor or an agent could run
/// and no longer can.
pub fn breaking(old: &Value, new: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if old["format"] != new["format"] {
        out.push(format!(
            "format changed from {} to {}",
            old["format"], new["format"]
        ));
        return out;
    }
    let was = by(old, "commands", "name");
    let now = by(new, "commands", "name");
    for (name, o) in &was {
        let Some(n) = now.get(name) else {
            out.push(format!("command {name} removed"));
            continue;
        };
        let (os, ns) = (&o["input_schema"], &n["input_schema"]);
        fields_removed(&mut out, &format!("command {name}"), os, ns);
        let had = required(os);
        for f in required(ns) {
            if !had.contains(&f) {
                out.push(format!("command {name}: input field {f} is now required"));
            }
        }
        if o["visitor"] == json!(true) && n["visitor"] != json!(true) {
            out.push(format!("command {name}: closed to visitors"));
        }
        if o["autonomy"] != json!("never") && n["autonomy"] == json!("never") {
            out.push(format!("command {name}: closed to agents"));
        }
    }
    let was = by(old, "records", "type");
    let now = by(new, "records", "type");
    for (type_, o) in &was {
        match now.get(type_) {
            None => out.push(format!("record {type_} removed")),
            Some(n) => fields_removed(
                &mut out,
                &format!("record {type_}"),
                &o["schema"],
                &n["schema"],
            ),
        }
    }
    let was = by(old, "settings", "group");
    let now = by(new, "settings", "group");
    for (group, o) in &was {
        match now.get(group) {
            None => out.push(format!("settings group {group} removed")),
            Some(n) => fields_removed(
                &mut out,
                &format!("settings group {group}"),
                &o["schema"],
                &n["schema"],
            ),
        }
    }
    for (section, id, word) in [
        ("views", "type", "view"),
        ("reads", "name", "read"),
        ("sources", "name", "source"),
    ] {
        let now = by(new, section, id);
        for name in by(old, section, id).keys() {
            if !now.contains_key(name) {
                out.push(format!("{word} {name} removed"));
            }
        }
    }
    out
}

fn fields_removed(out: &mut Vec<String>, what: &str, old: &Value, new: &Value) {
    // A schema with no `properties` has no fields, so all the old ones are gone.
    let none = Map::new();
    let (o, n) = (props(old).unwrap_or(&none), props(new).unwrap_or(&none));
    for f in o.keys().filter(|f| !n.contains_key(*f)) {
        out.push(format!("{what}: field {f} removed"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(commands: Value) -> Value {
        json!({"format": FORMAT, "commands": commands, "records": [], "settings": [],
               "views": [], "reads": [], "sources": []})
    }

    fn cmd(name: &str, props: Value, required: Value) -> Value {
        json!({"name": name, "autonomy": "ask", "visitor": false,
               "input_schema": {"properties": props, "required": required}})
    }

    #[test]
    fn a_new_schema_without_properties_has_lost_every_field() {
        let old = doc(json!([cmd("a.do", json!({"x": {}, "y": {}}), json!([]))]));
        let new = doc(json!([{"name": "a.do", "autonomy": "ask", "visitor": false,
                              "input_schema": {}}]));
        assert_eq!(breaking(&old, &new).len(), 2);
    }

    #[test]
    fn additions_do_not_break() {
        let old = doc(json!([cmd("a.do", json!({"x": {}}), json!(["x"]))]));
        let new = doc(json!([
            cmd("a.do", json!({"x": {}, "y": {}}), json!(["x"])),
            cmd("b.do", json!({}), json!([])),
        ]));
        assert!(breaking(&old, &new).is_empty());
    }

    #[test]
    fn a_removed_command_and_field_and_a_new_required_field_break() {
        let old = doc(json!([
            cmd("a.do", json!({"x": {}, "y": {}}), json!([])),
            cmd("b.do", json!({}), json!([])),
        ]));
        let new = doc(json!([cmd(
            "a.do",
            json!({"x": {}, "z": {}}),
            json!(["z"])
        )]));
        assert_eq!(
            breaking(&old, &new),
            [
                "command a.do: field y removed",
                "command a.do: input field z is now required",
                "command b.do removed",
            ]
        );
    }

    #[test]
    fn a_removed_record_field_view_and_source_break() {
        let mut old = doc(json!([]));
        old["records"] =
            json!([{"type": "lead", "schema": {"properties": {"name": {}, "phone": {}}}}]);
        old["views"] = json!([{"type": "leads.table"}]);
        old["sources"] = json!([{"name": "posts"}]);
        let mut new = doc(json!([]));
        new["records"] = json!([{"type": "lead", "schema": {"properties": {"name": {}}}}]);
        assert_eq!(
            breaking(&old, &new),
            [
                "record lead: field phone removed",
                "view leads.table removed",
                "source posts removed",
            ]
        );
    }

    #[test]
    fn a_command_closed_to_agents_or_visitors_breaks() {
        let mut o = cmd("a.do", json!({}), json!([]));
        o["visitor"] = json!(true);
        let mut n = cmd("a.do", json!({}), json!([]));
        n["autonomy"] = json!("never");
        assert_eq!(
            breaking(&doc(json!([o])), &doc(json!([n]))),
            [
                "command a.do: closed to visitors",
                "command a.do: closed to agents"
            ]
        );
    }
}
