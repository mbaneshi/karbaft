use crate::{
    api::auth::{CurrentUser, Proof, proven},
    app::AppState,
    limiter::ClientKey,
    problem::Problem,
};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use karb_core::{auth::Actor, ctx::Ctx, staff};
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/commands", get(list))
        .route("/commands/{name}", post(run))
}

/// Every command an actor could run: the seed of the future MCP tool list.
async fn list(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    Json(state.commands.list_for(&user))
}

/// The body is the command's input. Policy and autonomy are decided by the
/// registry before the input's shape is looked at.
async fn run(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    CurrentUser(user): CurrentUser,
    Path(name): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(mut input) = body?;
    asks_proof(&state, &client, &user, &name, &mut input).await?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    Ok(Json(state.commands.run(&ctx, &name, input).await?))
}

/// The commands that can give management rights, or a way into an account
/// that has them, take the proof beside their
/// input; it is taken out here and judged when rights would be given.
async fn asks_proof(
    state: &AppState,
    client: &str,
    user: &Actor,
    name: &str,
    input: &mut Value,
) -> Result<(), Problem> {
    if !matches!(
        name,
        "users.add" | "users.set_role" | "users.set_active" | "users.sign_in_link"
    ) {
        return Ok(());
    }
    let Some(fields) = input.as_object_mut() else {
        return Ok(());
    };
    let mut take = |key: &str| {
        fields
            .remove(key)
            .and_then(|v| v.as_str().map(str::to_owned))
    };
    let proof = Proof {
        password: take("password"),
        current_code: take("current_code"),
    };
    if !user.can(staff::PERMISSION) {
        return Ok(());
    }
    let (role, to) = (input["role"].as_str(), input["id"].as_str());
    // A change to oneself is refused by the command; off takes rights away.
    let asks = match (name, role, to) {
        (_, _, Some(to)) if to == user.sub => return Ok(()),
        ("users.add" | "users.set_role", Some(role), _) => {
            staff::gives_management(&state.pool, role, to).await
        }
        ("users.set_active", _, Some(to)) if input["active"] == true => {
            staff::holds_management(&state.pool, to).await
        }
        ("users.sign_in_link", _, Some(to)) => staff::holds_management(&state.pool, to).await,
        _ => return Ok(()),
    }
    .map_err(|e| Problem::internal(&e))?;
    if asks {
        proven(state, client, user, &proof).await?;
    }
    Ok(())
}
