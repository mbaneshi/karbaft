//! Block-level page edits. `set_block` and `add_block` are pure (page in,
//! page out) so a changeset can be simulated and previewed without writing;
//! the commands store the result through the entity update path.

use super::page::{Block, Page};
use crate::command::{Autonomy, Command, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{Entity, EntityDef, EntityStore};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::sync::Arc;

fn one(pointer: &str, code: &str, message: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    e
}

fn locate(page: &Page, id: &str) -> Option<(usize, usize)> {
    page.doc
        .sections
        .iter()
        .enumerate()
        .find_map(|(i, s)| s.blocks.iter().position(|b| b.id == id).map(|j| (i, j)))
}

/// Runs `Page::check` on the edited page and keeps the errors under `at`
/// (the block's own path), rewritten to start with `to`.
fn check_block(
    page: &Page,
    at: &str,
    to: &str,
    type_code: Option<&str>,
) -> Result<(), FieldErrors> {
    let data = serde_json::to_value(page).expect("page serializes");
    let mut errors = FieldErrors::default();
    for (ptr, code) in Page::check(&data) {
        if let Some(rest) = ptr.strip_prefix(at) {
            let code = match (code.as_str(), type_code) {
                ("block.unknown", Some(c)) => c.to_owned(),
                _ => code,
            };
            errors.insert(format!("{to}{rest}"), code.clone(), code);
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Shallow-merges `props` into the block's props; a `null` value removes the key.
pub fn set_block(page: &Page, block_id: &str, props: &Value) -> Result<Page, FieldErrors> {
    let Some((i, j)) = locate(page, block_id) else {
        return Err(one("/block_id", "block.not_found", "no block with this id"));
    };
    let Some(patch) = props.as_object() else {
        return Err(one("/props", "type", "props must be an object"));
    };
    let mut out = page.clone();
    let block = &mut out.doc.sections[i].blocks[j];
    let mut merged: Map<String, Value> = block.props.as_object().cloned().unwrap_or_default();
    for (k, v) in patch {
        if v.is_null() {
            merged.remove(k);
        } else {
            merged.insert(k.clone(), v.clone());
        }
    }
    block.props = Value::Object(merged);
    check_block(
        &out,
        &format!("/doc/sections/{i}/blocks/{j}/props"),
        "/props",
        None,
    )?;
    Ok(out)
}

/// Inserts a new section holding `block` after the section containing
/// `after`, or as the last section when `after` is `None`.
pub fn add_block(page: &Page, after: Option<&str>, block: &Block) -> Result<Page, FieldErrors> {
    let at = match after {
        None => page.doc.sections.len(),
        Some(id) => match locate(page, id) {
            Some((i, _)) => i + 1,
            None => return Err(one("/after", "block.not_found", "no block with this id")),
        },
    };
    if locate(page, &block.id).is_some() {
        return Err(one(
            "/block/id",
            "block.taken",
            "block id already used on this page",
        ));
    }
    let mut out = page.clone();
    out.doc.sections.insert(
        at,
        super::page::Section {
            blocks: vec![block.clone()],
        },
    );
    let id_ok = (1..=40).contains(&block.id.len());
    if !id_ok {
        return Err(one(
            "/block/id",
            "block.id",
            "block id must be 1..=40 characters",
        ));
    }
    check_block(
        &out,
        &format!("/doc/sections/{at}/blocks/0"),
        "/block",
        Some("block.type"),
    )?;
    Ok(out)
}

#[derive(Deserialize, JsonSchema)]
pub struct SetBlockInput {
    pub page_id: String,
    pub version: i64,
    pub block_id: String,
    pub props: Value,
}

#[derive(Deserialize, JsonSchema)]
pub struct AddBlockInput {
    pub page_id: String,
    pub version: i64,
    pub after: Option<String>,
    pub block: Block,
}

struct Edit {
    store: EntityStore,
    def: Arc<EntityDef>,
}

impl Edit {
    async fn load(&self, id: &str) -> Result<Page, CommandError> {
        let row = self
            .store
            .get(&self.def, id)
            .await?
            .ok_or(CommandError::EntityNotFound)?;
        serde_json::from_value(row["data"].clone())
            .map_err(|e| CommandError::Other(anyhow::anyhow!("stored page corrupt: {e}")))
    }

    async fn save(
        &self,
        ctx: &Ctx,
        id: &str,
        page: Page,
        version: i64,
    ) -> Result<Value, CommandError> {
        let data = serde_json::to_value(page).map_err(|e| anyhow::anyhow!(e))?;
        let version = self.store.update(ctx, &self.def, id, data, version).await?;
        Ok(json!({"id": id, "version": version}))
    }
}

struct SetBlock(Edit);
struct AddBlock(Edit);

#[async_trait]
impl Command for SetBlock {
    const NAME: &'static str = "page.set_block";
    const DESCRIPTION: &'static str = "Change props of one block on a page (shallow merge, null removes a key); optimistic lock by version.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = SetBlockInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SetBlockInput) -> Result<Value, CommandError> {
        let page = self.0.load(&i.page_id).await?;
        let page = set_block(&page, &i.block_id, &i.props).map_err(CommandError::Invalid)?;
        self.0.save(ctx, &i.page_id, page, i.version).await
    }
}

#[async_trait]
impl Command for AddBlock {
    const NAME: &'static str = "page.add_block";
    const DESCRIPTION: &'static str = "Add a block as a new section after the section holding `after` (or last); optimistic lock by version.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = AddBlockInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: AddBlockInput) -> Result<Value, CommandError> {
        let page = self.0.load(&i.page_id).await?;
        let page = add_block(&page, i.after.as_deref(), &i.block).map_err(CommandError::Invalid)?;
        self.0.save(ctx, &i.page_id, page, i.version).await
    }
}

/// Builds the two commands; `defs` must contain the `page` entity.
pub fn commands(store: &EntityStore, defs: &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>> {
    let def = defs
        .iter()
        .find(|d| d.type_ == Page::TYPE)
        .expect("page entity registered")
        .clone();
    vec![
        Box::new(SetBlock(Edit {
            store: store.clone(),
            def: def.clone(),
        })),
        Box::new(AddBlock(Edit {
            store: store.clone(),
            def,
        })),
    ]
}
