use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::policy::Decision;
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new().route("/modules", get(list))
}

/// Modules the actor may see: `modules:read`, or `<type>:read` on any entity.
async fn list(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    let all = matches!(state.policy.check(&user, "modules:read"), Decision::Allow);
    let mut modules = state.modules.list();
    if let Value::Array(items) = &mut modules {
        items.retain(|m| {
            all || m["entities"].as_array().is_some_and(|es| {
                es.iter().any(|e| {
                    let perm = format!("{}:read", e["type"].as_str().unwrap_or_default());
                    matches!(state.policy.check(&user, &perm), Decision::Allow)
                })
            })
        });
    }
    with_timezone(&mut modules, &state.config.timezone);
    crate::readiness::describe(&state, &mut modules).await;
    Json(modules)
}

/// Date-time fields (`x-widget: datetime`) carry the site's timezone as
/// `x-timezone`: the dashboard shows and picks the time there and sends UTC.
fn with_timezone(modules: &mut Value, tz: &str) {
    let Value::Array(items) = modules else { return };
    for m in items {
        let Some(entities) = m["entities"].as_array_mut() else {
            continue;
        };
        for e in entities {
            let Some(props) = e["schema"]["properties"].as_object_mut() else {
                continue;
            };
            for f in props.values_mut() {
                if f["x-widget"] == "datetime"
                    && let Some(f) = f.as_object_mut()
                {
                    f.insert("x-timezone".into(), Value::String(tz.to_owned()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::with_timezone;
    use serde_json::json;

    #[test]
    fn datetime_fields_get_the_site_timezone() {
        let mut m = json!([{"entities": [{"schema": {"properties": {
            "at": {"x-widget": "datetime"},
            "title": {"x-widget": "text"}
        }}}]}]);
        with_timezone(&mut m, "Asia/Tehran");
        let props = &m[0]["entities"][0]["schema"]["properties"];
        assert_eq!(props["at"]["x-timezone"], "Asia/Tehran");
        assert!(props["title"].get("x-timezone").is_none());
    }
}
