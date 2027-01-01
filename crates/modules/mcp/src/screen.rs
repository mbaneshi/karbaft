//! What the keys screen asks of a signed-in person.
//!
//! - `GET /v1/api/names`: what a key of this person could be given.
//! - `GET /v1/mcp/types`: the record types one could reach.
//! - `GET /v1/reads/mcp.keys`: the person's own keys.

use crate::http::{also, surface};
use karb_core::sdk::{
    Address, Answer, CommandError, ModuleBuilder, NamedRead, Read, Refuse, Request, Who,
    async_trait,
};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MANAGE: &[&str] = &["mcp:manage"];

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.address(Types);
    m.address(Names);
    let keys = NamedRead::new("mcp.keys").rows("keys").of::<KeyRow>();
    let keys = keys.mine("کلیدهای من", "mcp:manage");
    m.named_read(keys.load(|read, _| Box::pin(keys_of(read))));
}

/// How far a key reaches. The list of what it is limited to stands beside it.
#[derive(Serialize, JsonSchema, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["هر چه باز است", "بخشی از آن", "هیچ"]))]
enum Reach {
    All,
    #[serde(rename = "some")]
    Part,
    Nothing,
}

/// A program's key is limited to its calls, an assistant's to its types. No
/// limit is absent; an empty one reaches nothing. The two never change places.
fn reach(types: Option<&[String]>, api: Option<&[String]>) -> Reach {
    match api.or(types) {
        None => Reach::All,
        Some([]) => Reach::Nothing,
        Some(_) => Reach::Part,
    }
}

/// A key as `mcp.key.list` gives it, never the key or its hash. A read's field
/// is one plain value: a list is its names with commas between.
#[derive(Serialize, JsonSchema)]
struct KeyRow {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نام"))]
    label: String,
    #[schemars(extend("x-label" = "ساخته‌شده", "x-widget" = "datetime"))]
    created_at: String,
    #[schemars(extend("x-label" = "پایان", "x-widget" = "datetime"))]
    expires_at: String,
    #[schemars(extend("x-label" = "آخرین استفاده", "x-widget" = "datetime"))]
    last_used_at: Option<String>,
    #[schemars(extend("x-label" = "دسترسی"))]
    reach: Reach,
    /// Absent for no limit; empty for a key that reaches nothing.
    #[schemars(extend("x-label" = "نوع‌ها"))]
    types: Option<String>,
    #[schemars(extend("x-label" = "منتشرنشده‌ها را می‌بیند"))]
    unpublished: bool,
    /// Absent for an MCP key.
    #[schemars(extend("x-label" = "کارهای مجاز برنامه"))]
    api: Option<String>,
}

async fn keys_of(read: &mut Read) -> Result<Value, CommandError> {
    let me = read.me()?;
    let keys = crate::own_keys(read, &me.id, me.now).await?;
    let joined = |names: Vec<String>| names.join(",");
    let rows: Vec<KeyRow> = keys
        .into_iter()
        .map(|k| KeyRow {
            reach: reach(k.types.as_deref(), k.api.as_deref()),
            id: k.id,
            label: k.label,
            created_at: k.created_at,
            expires_at: k.expires_at,
            last_used_at: k.last_used_at,
            types: k.types.map(joined),
            unpublished: k.unpublished,
            api: k.api.map(joined),
        })
        .collect();
    Ok(json!({ "keys": rows }))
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

#[cfg(test)]
mod tests {
    use super::{Reach, reach};

    #[test]
    fn no_limit_is_all_and_an_empty_limit_is_nothing() {
        let (empty, one) = (Vec::<String>::new(), vec!["page".to_owned()]);
        assert_eq!(reach(None, None), Reach::All);
        assert_eq!(reach(Some(&empty), None), Reach::Nothing);
        assert_eq!(reach(Some(&one), None), Reach::Part);
        assert_eq!(reach(None, Some(&one)), Reach::Part);
    }
}
