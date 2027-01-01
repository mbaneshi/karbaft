//! Who opens which table. The host says who asks and what it knows of the
//! site; the rules are here.

use crate::{DaftarError, TableSpec, catalogue, types::Table};
use karb_core::entity::EntityDef;
use sqlx::SqlitePool;
use std::sync::Arc;

/// Who asks, as the host knows them.
pub struct Asker<'a> {
    /// Whether they hold a right.
    pub may: &'a (dyn Fn(&str) -> bool + Send + Sync),
    /// The right that pays from the wallet, by the host's name for it.
    pub buys: &'a str,
    /// Every record type, its module on or not.
    pub records: Vec<Arc<EntityDef>>,
}

/// Opens the tables that belong to no record type.
const PERM_TABLES: &str = "data:read";

/// Who may open a table, the one rule of it. A record type's table follows
/// the type (`record` is its name) and needs `<type>:read`. The price list is
/// for someone who may see the wallet and holds `buys`, the right that pays
/// from it; the ledger for someone who may see the wallet; every other table
/// asks for `data:read`. The query box (`data:query`) has its own permission.
pub fn opens(table: &str, record: Option<&str>, may: &dyn Fn(&str) -> bool, buys: &str) -> bool {
    if record.is_some_and(|r| !may(&format!("{r}:read"))) {
        return false;
    }
    match table {
        "wallet_price_list" => may("wallet:read") && may(buys),
        "ledger_entry" => may("wallet:read"),
        _ => record.is_some() || may(PERM_TABLES),
    }
}

fn may_open(asker: &Asker, spec: &TableSpec) -> bool {
    let record = spec.entity.as_ref().map(|d| d.type_.as_str());
    opens(&spec.name, record, &asker.may, asker.buys)
}

/// The table, or not found; an entity table also needs `<type>:read`. A table
/// whose name starts with one of `withheld` is a locked module's.
pub async fn spec_for(
    pool: &SqlitePool,
    asker: &Asker<'_>,
    withheld: &[String],
    table: &str,
) -> Result<TableSpec, DaftarError> {
    let spec = catalogue::table(pool, &asker.records, table)
        .await?
        .ok_or(DaftarError::TableNotFound)?;
    if !may_open(asker, &spec) {
        return Err(DaftarError::NoRight);
    }
    if withheld.iter().any(|p| spec.name.starts_with(p)) {
        let why = "این بخش هنوز برای این سایت فعال نشده است.";
        return Err(DaftarError::Forbidden(why.into()));
    }
    Ok(spec)
}

/// The tables the asker may open, as `GET /v1/daftar/tables` lists them.
/// `on` says whether a module is on: only then is its record editable.
pub async fn readable_tables(
    pool: &SqlitePool,
    asker: &Asker<'_>,
    on: &(dyn Fn(&str) -> bool + Send + Sync),
) -> Result<Vec<Table>, DaftarError> {
    let specs = crate::catalogue(pool, &asker.records).await?;
    let tables = specs
        .iter()
        .filter(|s| may_open(asker, s))
        .map(|s| {
            let editable = s
                .entity
                .as_ref()
                .is_some_and(|d| on(&d.module) && (asker.may)(&format!("{}:write", d.type_)));
            s.to_table(editable)
        })
        .collect();
    Ok(tables)
}

#[cfg(test)]
mod tests {
    use super::opens;

    #[test]
    fn a_table_opens_by_its_rule() {
        let holding = |held: &'static [&'static str]| move |r: &str| held.contains(&r);
        let buys = "wallet:spend";
        let open = |table, record, held| opens(table, record, &holding(held), buys);
        assert!(open("lead", Some("lead"), &["lead:read"]));
        assert!(!open("lead", Some("lead"), &["data:read"]));
        assert!(open("outbox", None, &["data:read"]));
        assert!(!open("outbox", None, &["lead:read"]));
        assert!(open("ledger_entry", None, &["wallet:read"]));
        assert!(!open("ledger_entry", None, &["data:read"]));
        assert!(open(
            "wallet_price_list",
            None,
            &["wallet:read", "wallet:spend"]
        ));
        assert!(!open("wallet_price_list", None, &["wallet:read"]));
        assert!(!open("wallet_price_list", None, &["wallet:spend"]));
    }
}
