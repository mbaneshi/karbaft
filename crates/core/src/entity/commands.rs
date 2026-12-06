//! The generated `<type>.create|update|delete` commands.

use super::{EntityDef, EntityStore};
use crate::command::{Autonomy, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Op {
    Create,
    Update,
    Delete,
}

struct CrudCommand {
    def: Arc<EntityDef>,
    store: EntityStore,
    op: Op,
    name: String,
    permission: String,
    description: String,
}

#[derive(Deserialize)]
struct CreateIn {
    data: Value,
}
#[derive(Deserialize)]
struct UpdateIn {
    id: String,
    data: Value,
    version: i64,
}
#[derive(Deserialize)]
struct DeleteIn {
    id: String,
    version: i64,
}

fn parse<T: serde::de::DeserializeOwned>(input: Value) -> Result<T, CommandError> {
    serde_json::from_value(input).map_err(|e| {
        CommandError::Invalid(FieldErrors::root(
            "invalid",
            format!("input does not match the command's schema: {e}"),
        ))
    })
}

/// `{ properties: { data: <entity schema> } }` with the entity's `$defs`
/// hoisted to the root so `#/$defs/...` references keep resolving.
fn input_schema(def: &EntityDef, with_id: bool, with_version: bool, with_data: bool) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = vec![];
    let mut defs = None;
    if with_id {
        properties.insert("id".into(), json!({"type": "string"}));
        required.push("id");
    }
    if with_data {
        let mut data = def.schema.clone();
        if let Some(o) = data.as_object_mut() {
            o.remove("$schema");
            defs = o.remove("$defs");
        }
        properties.insert("data".into(), data);
        required.push("data");
    }
    if with_version {
        properties.insert(
            "version".into(),
            json!({"type": "integer", "description": "The version the caller last saw."}),
        );
        required.push("version");
    }
    let mut schema = json!({"type": "object", "properties": properties, "required": required});
    if let Some(defs) = defs {
        schema["$defs"] = defs;
    }
    schema
}

#[async_trait]
impl ErasedCommand for CrudCommand {
    fn name(&self) -> &str {
        &self.name
    }
    fn description(&self) -> &str {
        &self.description
    }
    fn permission(&self) -> &str {
        &self.permission
    }
    fn autonomy(&self) -> Autonomy {
        match self.op {
            Op::Create | Op::Update => Autonomy::Auto,
            Op::Delete => Autonomy::Ask,
        }
    }
    fn input_schema(&self) -> Value {
        match self.op {
            Op::Create => input_schema(&self.def, false, false, true),
            Op::Update => input_schema(&self.def, true, true, true),
            Op::Delete => input_schema(&self.def, true, true, false),
        }
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        match self.op {
            Op::Create => {
                let i: CreateIn = parse(input)?;
                let (id, version) = self.store.create(ctx, &self.def, i.data).await?;
                Ok(json!({"id": id, "version": version}))
            }
            Op::Update => {
                let i: UpdateIn = parse(input)?;
                let version = self
                    .store
                    .update(ctx, &self.def, &i.id, i.data, i.version)
                    .await?;
                Ok(json!({"version": version}))
            }
            Op::Delete => {
                let i: DeleteIn = parse(input)?;
                self.store.delete(ctx, &self.def, &i.id, i.version).await?;
                Ok(json!({}))
            }
        }
    }
}

/// `<type>.create`, `<type>.update`, `<type>.delete`, in that order.
pub fn crud_commands(def: Arc<EntityDef>, store: EntityStore) -> Vec<Box<dyn ErasedCommand>> {
    [
        (Op::Create, "create", "Create"),
        (Op::Update, "update", "Update"),
        (Op::Delete, "delete", "Delete"),
    ]
    .into_iter()
    .map(|(op, verb, text)| {
        Box::new(CrudCommand {
            def: def.clone(),
            store: store.clone(),
            op,
            name: format!("{}.{verb}", def.type_),
            permission: format!("{}:write", def.type_),
            description: format!(
                "{text} a {} ({}); {}.",
                def.type_,
                def.label,
                match op {
                    Op::Create => "returns its id and version",
                    Op::Update => "optimistic lock by version",
                    Op::Delete => "optimistic lock by version, needs approval for agents",
                }
            ),
        }) as Box<dyn ErasedCommand>
    })
    .collect()
}
