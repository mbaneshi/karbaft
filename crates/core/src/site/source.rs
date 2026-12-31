//! Sources: what each declares is `karb_tree::source`; the function that
//! reads it, and registering the two together, are the kernel's.

use crate::entity::EntityDef;
use crate::module_db::Read;
use crate::public_page::{PageError, PageFuture};
use crate::text::Lang;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::sync::RwLock;

pub use karb_tree::source::{
    Bind, BindSpec, BlockRead, Declared, Each, MAX_BOUND, MAX_ITEMS, REPEATS, SourceQuery,
    TAKEN_KEYS, bind_errors, binding_of, check_binds, declared, may_bind, repeat_errors,
    repeat_source, source, sources_json,
};
use karb_tree::source::{filters, literal};

/// The reading function of each declared source, by name.
static READS: RwLock<BTreeMap<&'static str, SourceRead>> = RwLock::new(BTreeMap::new());

/// Returns a JSON array of objects (records).
pub type SourceRead = for<'a> fn(&'a mut Read, &'a SourceQuery) -> PageFuture<'a>;

pub struct SourceDecl {
    /// `<owner>.<name>`, `[a-z0-9_.]`, e.g. `shop.products`, `site.posts`.
    pub name: &'static str,
    /// The entity type it reads; must exist, have no retention rule and not
    /// be an intake record (checked at boot).
    pub record: &'static str,
    /// Persian label for the editor.
    pub label: &'static str,
    /// The name the items take: `block.data.<key>` and the template name `<key>`.
    pub key: &'static str,
    /// The only fields an item keeps.
    pub fields: &'static [&'static str],
    /// The names `where` may use (equality).
    pub filters: &'static [&'static str],
    /// 1..=[`MAX_ITEMS`].
    pub max_limit: u32,
    pub read: SourceRead,
}

/// Adds a checked source for `owner` (a module id, or "site" for the
/// kernel's records): its declaration and its read, in one call. The same
/// declaration again is a no-op; the same name declared differently, or a
/// dashboard read's name, is refused.
pub fn register(owner: &str, d: SourceDecl) -> anyhow::Result<()> {
    let name = d.name;
    anyhow::ensure!(
        crate::view::read(name).is_none(),
        "source {name}: a dashboard read has this name"
    );
    let mut reads = READS.write().expect("read lock");
    karb_tree::source::register(
        owner,
        Declared {
            name: d.name,
            record: d.record,
            label: d.label,
            key: d.key,
            fields: d.fields,
            filters: d.filters,
            max_limit: d.max_limit,
        },
    )?;
    reads.entry(name).or_insert(d.read);
    Ok(())
}

/// Takes every source of `owner` out.
pub fn remove(owner: &str) {
    let mut reads = READS.write().expect("read lock");
    for (of, decl) in declared() {
        if of == owner {
            reads.remove(decl.name);
        }
    }
    karb_tree::source::remove(owner);
}

/// Boot: every source owned by one of `owners` names a record in `defs`
/// that is not an intake record and has no retention rule (the kernel's
/// marks of personal data). The error names the source and the record.
pub(crate) fn check_records(owners: &[&str], defs: &[&EntityDef]) -> anyhow::Result<()> {
    for (owner, decl) in declared() {
        if !owners.contains(&owner.as_str()) {
            continue;
        }
        let (name, record) = (decl.name, decl.record);
        anyhow::ensure!(
            READS.read().expect("read lock").contains_key(name),
            "source {name}: declared with no read"
        );
        let Some(def) = defs.iter().find(|d| d.type_ == record) else {
            anyhow::bail!("source {name}: record {record} does not exist");
        };
        anyhow::ensure!(
            !def.is_intake(),
            "source {name}: record {record} is an intake record (personal data); a page may not read it"
        );
        anyhow::ensure!(
            def.retention_days.is_none(),
            "source {name}: record {record} has a retention rule (personal data); a page may not read it"
        );
    }
    Ok(())
}

/// Runs a binding: the source's read with the clamped limit and the
/// declared filters, then every item reduced to the declared fields (an
/// item that is not an object is dropped) and the list cut to the limit.
/// Returns `{ <key>: [items] }`. An unknown source, or a declared filter
/// whose value is not a literal, is `NotFound`; a read that returns
/// anything but a list is `Failed`.
pub async fn read(r: &mut Read, bind: &Bind, lang: Option<Lang>) -> Result<Value, PageError> {
    let (_, decl) = source(&bind.from).ok_or(PageError::NotFound)?;
    let reading = READS.read().expect("read lock").get(decl.name).copied();
    let reading = reading.ok_or(PageError::NotFound)?;
    let limit = bind
        .limit
        .unwrap_or(decl.max_limit)
        .clamp(1, decl.max_limit);
    let declared = |k: &String| decl.filters.contains(&k.as_str());
    if bind.where_.iter().any(|(k, v)| declared(k) && !literal(v)) {
        return Err(PageError::NotFound);
    }
    let filters = bind
        .where_
        .iter()
        .filter(|(k, v)| declared(k) && filters(v))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let query = SourceQuery {
        filters,
        limit,
        lang,
    };
    let Value::Array(items) = reading(r, &query).await? else {
        return Err(PageError::Failed(anyhow::anyhow!(
            "source {} did not return a list",
            decl.name
        )));
    };
    let items: Vec<Value> = items
        .into_iter()
        .filter_map(|item| match item {
            Value::Object(o) => Some(Value::Object(
                o.into_iter()
                    .filter(|(k, _)| decl.fields.contains(&k.as_str()))
                    .collect::<Map<String, Value>>(),
            )),
            _ => None,
        })
        .take(limit as usize)
        .collect();
    Ok(json!({ decl.key: items }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_declared_source_has_a_function() {
        fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
            Box::pin(async { Ok(json!([])) })
        }
        let d = SourceDecl {
            name: "treetest.things",
            record: "treetest_thing",
            label: "x",
            key: "things",
            fields: &["a"],
            filters: &[],
            max_limit: 1,
            read: nothing,
        };
        register("treetest", d).unwrap();
        let reads = READS.read().expect("read lock");
        for (_, decl) in declared() {
            assert!(reads.contains_key(decl.name), "{}", decl.name);
        }
        drop(reads);
        remove("treetest");
    }
}
