//! The assistant's tools: three reads, the page edits it drafts and
//! simulates, and the record changes it checks with a dry run. Nothing here
//! has an effect: a resumed step asks again, and the drafted ops are read
//! back from the journal's earlier steps.
//!
//! The runner hands these calls over without its policy and argument checks,
//! so both are done here, and a mistake comes back as `{"error": ..}`, never
//! as `Err`: an error would leave the turn unanswered.

use super::AssistantDeps;
use crate::journal::{StepKind, StepRecord, StepStatus};
use anyhow::{Context as _, anyhow};
use karb_core::agent::tools::{command_name, command_tools};
use karb_core::agent::turn::OUR_NOTES;
use karb_core::agent::{ASSISTANT_ORIGIN, Brain, update_input};
use karb_core::capability::{ToolCall, ToolSpec};
use karb_core::changeset::{FieldErrorsAt, Op, SIMULATED_COMMANDS};
use karb_core::command::{Autonomy, CommandError, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::entity::partial;
use karb_core::settings::SettingsGroup;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The read tools, by name.
pub(super) const READ_TOOLS: [&str; 3] = ["read__pages", "read__page", "read__brain"];

/// What the model reads for a drafted change.
const QUEUED: &str = "queued for owner approval";

/// The key of a drafted change in a step's stored output. No read result and
/// no refusal has it.
const DRAFT: &str = "$queued";

/// Commands whose `version` is set from the queued chain, and the input
/// field naming their page.
const PAGE_OPS: [(&str, &str); 4] = [
    ("page.change", "page_id"),
    ("page.set_block", "page_id"),
    ("page.add_block", "page_id"),
    ("page.update", "id"),
];

fn page_key(command: &str) -> Option<&'static str> {
    PAGE_OPS
        .iter()
        .find(|(c, _)| *c == command)
        .map(|(_, k)| *k)
}

/// What one turn offers the model.
struct Toolbox {
    specs: Vec<ToolSpec>,
    /// Read tools offered.
    reads: BTreeSet<&'static str>,
    /// Commands offered, by command name.
    commands: BTreeSet<String>,
    /// Record writes offered (`<type>.create`, `<type>.update`): proposed,
    /// never queued in the changeset.
    records: BTreeSet<String>,
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": properties, "required": required})
}

fn toolbox(deps: &AssistantDeps, ctx: &Ctx) -> Toolbox {
    let mut specs = Vec::new();
    let mut reads = BTreeSet::new();
    if deps.page.is_some() && ctx.actor.can("page:read") {
        specs.push(ToolSpec {
            name: "read__pages".into(),
            description: "List the site's pages: id, slug, title and version.".into(),
            parameters: object(json!({}), &[]),
        });
        specs.push(ToolSpec {
            name: "read__page".into(),
            description: "Read one page in full: its blocks and their props.".into(),
            parameters: object(json!({"id": {"type": "string"}}), &["id"]),
        });
        reads.extend(["read__pages", "read__page"]);
    }
    if ctx.actor.can("settings:read") {
        specs.push(ToolSpec {
            name: "read__brain".into(),
            description: "Read the business profile: services, area, hours, tone, FAQs.".into(),
            parameters: object(json!({}), &[]),
        });
        reads.insert("read__brain");
    }
    let list = deps.commands.list_for(&ctx.actor);
    let mut commands = BTreeSet::new();
    let mut records = BTreeSet::new();
    for mut spec in command_tools(&list) {
        let command = command_name(&spec.name);
        if proposes(deps, &command) {
            // The turn fills the version of the row an update names, and
            // the fields the model leaves out.
            if let Some((type_, "update")) = command.split_once('.')
                && let Some(def) = deps.records.as_ref().and_then(|r| r.defs.get(type_))
            {
                without_version(&mut spec.parameters);
                spec.parameters = partial::schema(def, spec.parameters);
            }
            without_form_hints(&mut spec.parameters);
            records.insert(command);
            specs.push(spec);
            continue;
        }
        // Only what the changeset preview can show (`SIMULATED_COMMANDS`).
        if !SIMULATED_COMMANDS.contains(&command.as_str()) {
            continue;
        }
        if page_key(&command).is_some() {
            without_version(&mut spec.parameters);
        }
        commands.insert(command);
        specs.push(spec);
    }
    Toolbox {
        specs,
        reads,
        commands,
        records,
    }
}

pub(super) fn specs(deps: &AssistantDeps, ctx: &Ctx) -> Vec<ToolSpec> {
    toolbox(deps, ctx).specs
}

/// True for `<type>.create` and `<type>.update` of a record type that opted in.
fn proposes(deps: &AssistantDeps, command: &str) -> bool {
    let Some(records) = &deps.records else {
        return false;
    };
    command.split_once('.').is_some_and(|(type_, verb)| {
        matches!(verb, "create" | "update") && records.defs.contains_key(type_)
    })
}

/// The turn owns page versions, so the model is not asked for one.
fn without_version(params: &mut Value) {
    if let Some(p) = params.get_mut("properties").and_then(Value::as_object_mut) {
        p.remove("version");
    }
    if let Some(r) = params.get_mut("required").and_then(Value::as_array_mut) {
        r.retain(|v| v != "version");
    }
}

/// What only the dashboard's form reads in a record's schema. A model is
/// given the fields, their types, limits and labels, not how the form lays
/// them out or the examples it shows a person.
const FORM_ONLY: &[&str] = &[
    "x-hint",
    "x-widget",
    "x-order",
    "x-icon",
    "x-section",
    "x-menu",
    "x-menu-order",
    "x-menu-advanced",
    "x-show-when",
];

/// Removes the form-only keywords from a schema, at every depth.
fn without_form_hints(schema: &mut Value) {
    match schema {
        Value::Object(o) => {
            o.retain(|k, _| !FORM_ONLY.iter().chain(OUR_NOTES).any(|n| n == k));
            o.values_mut().for_each(without_form_hints);
        }
        Value::Array(a) => a.iter_mut().for_each(without_form_hints),
        _ => {}
    }
}

fn tool_error(message: &str) -> Value {
    json!({ "error": message })
}

/// Field errors as the model reads them: `{pointer: {code, message}}`.
fn field_errors(errors: &FieldErrors) -> Value {
    let map: serde_json::Map<String, Value> = errors
        .codes
        .iter()
        .map(|(ptr, code)| {
            (
                ptr.clone(),
                json!({"code": code, "message": errors.messages[ptr]}),
            )
        })
        .collect();
    Value::Object(map)
}

fn simulation_error(e: &FieldErrorsAt) -> Value {
    json!({"error": "the edit was not queued", "errors": field_errors(&e.errors)})
}

/// What a step's stored output reads as to the model: a drafted change says
/// it was queued, a plain sentence is itself, anything else is its JSON.
pub(super) fn shown(output: &Value) -> String {
    match output {
        Value::Object(o) if o.contains_key(DRAFT) => QUEUED.to_owned(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The turn's drafted changes, in the order asked, read back from its steps.
#[derive(Default)]
pub(super) struct Drafts {
    /// Page edits: one changeset.
    pub(super) ops: Vec<Op>,
    /// Record changes: one proposal each.
    pub(super) records: Vec<Op>,
}

pub(super) fn drafts(steps: &[StepRecord]) -> anyhow::Result<Drafts> {
    let mut drafts = Drafts::default();
    for s in steps {
        if (s.kind, s.status) != (StepKind::Tool, StepStatus::Done) {
            continue;
        }
        let Some(queued) = s.output.as_ref().and_then(|o| o.get(DRAFT)) else {
            continue;
        };
        let op: Op = serde_json::from_value(queued.clone()).context("stored draft corrupt")?;
        match s.output.as_ref().is_some_and(|o| o["record"] == true) {
            true => drafts.records.push(op),
            false => drafts.ops.push(op),
        }
    }
    Ok(drafts)
}

fn queued(op: &Op, record: bool) -> Value {
    json!({ DRAFT: op, "record": record })
}

/// What the model reads when a record change is refused.
fn not_queued(e: &CommandError) -> Value {
    match e {
        CommandError::Invalid(errors) => {
            json!({"error": "the change was not queued", "errors": field_errors(errors)})
        }
        e => json!({"error": "the change was not queued", "code": e.code()}),
    }
}

/// A record change the model asked for: checked now with the command's dry
/// run, so the model sees a refusal and can correct it; filed when the turn
/// ends. An update is completed from the row it names ([`update_input`]).
async fn record_tool(
    deps: &AssistantDeps,
    ctx: &Ctx,
    proposed: usize,
    command: String,
    mut input: Value,
) -> anyhow::Result<Value> {
    let Some(records) = &deps.records else {
        return Ok(tool_error("unknown tool"));
    };
    // Only a write that needs a person is proposed: a command an agent could
    // run itself is never taken here.
    if deps.commands.autonomy(&command) != Some(Autonomy::Ask) {
        return Ok(tool_error("this change cannot be proposed"));
    }
    // The queue has a cap: a call that would not fit is refused now, so the
    // model can say so, and not after the turn was billed.
    let room = records
        .proposals
        .room_for(ASSISTANT_ORIGIN, &ctx.actor.sub)
        .await?;
    if proposed >= room as usize {
        return Ok(tool_error(
            "too many changes are waiting for the owner; this one was not queued",
        ));
    }
    let mut sent = None;
    if let Some((type_, "update")) = command.split_once('.')
        && let Some(def) = records.defs.get(type_)
    {
        let filled = match update_input(&deps.entities, def, &input).await {
            Ok(filled) => filled,
            Err(e) => return Ok(not_queued(&e)),
        };
        sent = Some(std::mem::replace(&mut input, filled));
    }
    Ok(
        match deps.commands.dry_run(ctx, &command, input.clone()).await {
            Ok(Some(_)) => queued(&Op { command, input }, true),
            Ok(None) => tool_error("this change cannot be proposed"),
            Err(e) => not_queued(&match &sent {
                Some(sent) => partial::guard(sent, e),
                None => e,
            }),
        },
    )
}

/// The `version` the next op on `page_id` must carry: the stored version
/// plus one per op already queued on that page (what simulation expects).
async fn chain_version(deps: &AssistantDeps, draft: &[Op], page_id: &str) -> anyhow::Result<i64> {
    let Some(def) = deps.page.as_deref() else {
        return Ok(0);
    };
    let stored = deps
        .entities
        .get(def, page_id)
        .await?
        .and_then(|row| row["version"].as_i64())
        .unwrap_or(0);
    let queued = draft
        .iter()
        .filter(|op| {
            page_key(&op.command)
                .is_some_and(|k| op.input.get(k).and_then(Value::as_str) == Some(page_id))
        })
        .count();
    Ok(stored + i64::try_from(queued)?)
}

async fn read_tool(deps: &AssistantDeps, name: &str, args: &Value) -> anyhow::Result<Value> {
    match name {
        "read__pages" => {
            let def = deps.page.as_deref().context("no page entity")?;
            let list = deps.entities.list(def, None, None, 200).await?;
            let pages: Vec<Value> = list["items"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|p| {
                    json!({"id": p["id"], "slug": p["data"]["slug"], "title": p["data"]["title"],
                           "version": p["version"]})
                })
                .collect();
            Ok(Value::Array(pages))
        }
        "read__page" => {
            let def = deps.page.as_deref().context("no page entity")?;
            let Some(id) = args.get("id").and_then(Value::as_str) else {
                return Ok(tool_error("id is required"));
            };
            Ok(match deps.entities.get(def, id).await? {
                Some(mut row) => {
                    // Every section's id, so page__change can name it.
                    karb_core::site::node::fill_section_ids(&mut row["data"]["doc"]);
                    // Style keys this version cannot read, so it can say so.
                    let bad = karb_core::site::node::style_problems(&row["data"]["doc"]);
                    if !bad.is_empty() {
                        row["style_problems"] = json!(bad);
                    }
                    row
                }
                None => tool_error("no page with this id"),
            })
        }
        "read__brain" => {
            let (value, _) = deps
                .settings
                .get(<Brain as SettingsGroup>::GROUP)
                .await
                .map_err(|e| anyhow!("{e}"))?;
            Ok(value)
        }
        other => Err(anyhow!("not a read tool: {other}")),
    }
}

async fn answer(
    deps: &AssistantDeps,
    ctx: &Ctx,
    call: &ToolCall,
    earlier: &[StepRecord],
) -> anyhow::Result<Value> {
    let tools = toolbox(deps, ctx);
    let command = command_name(&call.name);
    let is_read = tools.reads.contains(call.name.as_str());
    let is_record = tools.records.contains(&command);
    if !is_read && !is_record && !tools.commands.contains(&command) {
        return Ok(tool_error("unknown tool"));
    }
    let raw = call.arguments.trim();
    let mut input = if raw.is_empty() {
        json!({})
    } else {
        match serde_json::from_str::<Value>(raw) {
            Ok(v @ Value::Object(_)) => v,
            _ => return Ok(tool_error("arguments must be a JSON object")),
        }
    };
    if is_read {
        return read_tool(deps, &call.name, &input).await;
    }
    let mut drafts = drafts(earlier)?;
    if is_record {
        return record_tool(deps, ctx, drafts.records.len(), command, input).await;
    }
    if let Some(key) = page_key(&command)
        && let Some(page_id) = input.get(key).and_then(Value::as_str).map(str::to_owned)
    {
        input["version"] = json!(chain_version(deps, &drafts.ops, &page_id).await?);
    }
    let op = Op { command, input };
    let out = queued(&op, false);
    drafts.ops.push(op);
    Ok(match deps.changesets.simulate(&drafts.ops).await {
        Ok(_) => out,
        Err(e) => simulation_error(&e),
    })
}

/// The answer to one offered call. Never fails: what goes wrong inside is
/// told to the model, and logged by its tool name only.
pub(super) async fn handle(
    deps: &AssistantDeps,
    ctx: &Ctx,
    call: &ToolCall,
    earlier: &[StepRecord],
) -> Value {
    match answer(deps, ctx, call, earlier).await {
        Ok(output) => output,
        Err(_) => {
            // No error text: it can quote the arguments.
            tracing::warn!(tool = %command_name(&call.name), "an assistant tool failed");
            tool_error("the tool failed")
        }
    }
}
