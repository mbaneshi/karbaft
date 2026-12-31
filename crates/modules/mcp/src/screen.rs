//! What the keys screen asks of a signed-in person.
//!
//! - `GET /v1/api/names`: what a key of this person could be given.
//! - `GET /v1/mcp/types`: the record types one could reach.

use crate::http::{also, surface};
use karb_core::sdk::{Address, Answer, ModuleBuilder, Refuse, Request, Who, async_trait};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MANAGE: &[&str] = &["mcp:manage"];

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.address(Types);
    m.address(Names);
}

fn ok(items: Vec<Value>) -> Result<Answer, Refuse> {
    let body = json!({ "items": items });
    Ok(Answer::Data { status: 200, body })
}

/// The record types a key of the signed-in person could reach, each with its
/// label and whether an agent may read it and propose changes to it. Session
/// only; a key never sees it.
struct Types;

#[async_trait]
impl Address for Types {
    fn path(&self) -> &'static str {
        "/v1/mcp/types"
    }
    fn who(&self) -> Who {
        Who::Person(MANAGE)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        // By type: its label, whether it is read, whether it is proposed to.
        let mut types: BTreeMap<String, (String, bool, bool)> = BTreeMap::new();
        for offered in req.agent()?.offered() {
            let (Some(label), Some((type_, verb))) = (offered.of, offered.command.split_once('.'))
            else {
                continue;
            };
            let entry = types.entry(type_.to_owned()).or_default();
            entry.0 = label;
            entry.1 |= verb == "read";
            entry.2 |= matches!(verb, "create" | "update");
        }
        let items = types
            .into_iter()
            .filter(|(_, (_, read, propose))| *read || *propose)
            .map(|(type_, (label, read, propose))| {
                json!({"type": type_, "label": label, "read": read, "propose": propose})
            })
            .collect();
        ok(items)
    }
}

/// What a key of the signed-in person could be given.
struct Names;

#[async_trait]
impl Address for Names {
    fn path(&self) -> &'static str {
        "/v1/api/names"
    }
    fn who(&self) -> Who {
        Who::Person(MANAGE)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let door = req.agent()?;
        let (all, also) = (true, also());
        let published = door.offered_to_a_key(&also, !all);
        let offered = door.offered_to_a_key(&also, all);
        let items = surface(offered, Some(&published))
            .into_iter()
            .map(|(name, g)| {
                json!({"name": name, "label": g.label, "waits": g.waits,
                    "unpublished_only": g.unpublished_only})
            })
            .collect();
        ok(items)
    }
}
