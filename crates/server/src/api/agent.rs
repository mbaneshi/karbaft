use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/agent/tools", get(tools))
}

/// The actor's permitted commands as OpenAI-style function tools. The tool
/// name is the command name with `.` as `__`; the registry forbids `__` in
/// command names, so the mapping is reversible.
async fn tools(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    let list = state.commands.list_for(&user);
    let tools: Vec<Value> = list
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            json!({
                "type": "function",
                "function": {
                    "name": c["name"].as_str().unwrap_or_default().replace('.', "__"),
                    "description": c["description"],
                    "parameters": parameters(&c["input_schema"]),
                }
            })
        })
        .collect();
    Json(json!({ "tools": tools }))
}

/// Strip `$schema` and `title`; keep `$defs`/`definitions` for `$ref`s.
fn parameters(schema: &Value) -> Value {
    let mut obj = schema.as_object().cloned().unwrap_or_default();
    obj.remove("$schema");
    obj.remove("title");
    obj.entry("type").or_insert_with(|| json!("object"));
    Value::Object(obj)
}
