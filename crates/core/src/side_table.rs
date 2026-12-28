//! A module's own side table, declared instead of written as SQL: the kernel
//! makes it, reads and writes its rows, and drops a row with the record it
//! goes with. No free text and no personal data: those belong in a record.
//! A write here logs no event, so [`crate::module_db::Tx::commit`] still asks
//! for one.

use crate::command::CommandError;
use crate::entity::EntityDef;
use anyhow::{anyhow, ensure};
use serde_json::{Map, Value};
use sqlx::{AssertSqlSafe, Row, SqliteConnection};
use std::sync::Arc;

/// What a column may hold. The bytes are `TEXT`; the kernel checks the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// A record's id, or a key of its kind: no spaces, at most 100 bytes.
    Id,
    /// A moment, RFC 3339.
    Moment,
}

impl Column {
    fn check(self, column: &str, value: &str) -> anyhow::Result<()> {
        let ok = match self {
            Column::Id => {
                !value.is_empty()
                    && value.len() <= 100
                    && !value.contains(|c: char| c.is_whitespace() || c.is_control())
            }
            Column::Moment => chrono::DateTime::parse_from_rfc3339(value).is_ok(),
        };
        ensure!(ok, "side table: {column}: not a {self:?}");
        Ok(())
    }
}

/// One table: a key, its columns, and the record type its rows go with.
///
/// `shape` is the number of the declaration's form, kept in the program only.
/// A later shape adds optional columns and keeps the meaning of every column.
#[derive(Debug, Clone)]
pub struct SideTable {
    name: &'static str,
    shape: u32,
    key: (&'static str, Column),
    columns: Vec<(&'static str, Column, bool)>,
    goes_with: &'static str,
}

impl SideTable {
    pub fn new(name: &'static str) -> SideTable {
        SideTable {
            name,
            shape: 1,
            key: ("", Column::Id),
            columns: Vec::new(),
            goes_with: "",
        }
    }

    pub fn shape(mut self, shape: u32) -> SideTable {
        self.shape = shape;
        self
    }

    /// The column that is the table's key.
    pub fn key(mut self, column: &'static str, kind: Column) -> SideTable {
        self.key = (column, kind);
        self
    }

    pub fn required(mut self, column: &'static str, kind: Column) -> SideTable {
        self.columns.push((column, kind, true));
        self
    }

    pub fn optional(mut self, column: &'static str, kind: Column) -> SideTable {
        self.columns.push((column, kind, false));
        self
    }

    /// The module's record type whose deletion takes the row with the same
    /// key along. Every table names one.
    pub fn goes_with(mut self, record_type: &'static str) -> SideTable {
        self.goes_with = record_type;
        self
    }

    /// Checks the declaration at boot and ties the table to its record.
    pub(crate) fn attach(&self, entities: &mut [EntityDef]) -> anyhow::Result<()> {
        let plain = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        };
        let names = std::iter::once(self.key.0).chain(self.columns.iter().map(|c| c.0));
        ensure!(
            plain(self.name) && names.into_iter().all(plain) && self.shape == 1,
            "side table {:?}: a name, a key, plain column names and shape 1 \
             (the kernel cannot add a later column yet)",
            self.name
        );
        ensure!(
            !entities.iter().any(|d| d.table == self.name),
            "side table {} is the table of a record",
            self.name
        );
        let def = entities.iter_mut().find(|d| d.type_ == self.goes_with);
        let def = def.ok_or_else(|| {
            anyhow!(
                "side table {}: the module has no record {:?} for its rows to go with",
                self.name,
                self.goes_with
            )
        })?;
        def.side.push((self.name, self.key.0));
        Ok(())
    }

    /// The statement that makes the table. Its spaces are kept: the database
    /// stores the text as written.
    pub(crate) fn ddl(&self) -> String {
        let mut sql = format!(
            "CREATE TABLE IF NOT EXISTS {} (\n        {} TEXT PRIMARY KEY",
            self.name, self.key.0
        );
        for (column, _, required) in &self.columns {
            let null = if *required { " NOT NULL" } else { "" };
            sql += &format!(",\n        {column} TEXT{null}");
        }
        sql + "\n    );"
    }

    /// A module reaches only a table it declared at boot.
    fn own(&self, own: &[Arc<EntityDef>]) -> Result<(), CommandError> {
        if !own.iter().any(|d| d.side.iter().any(|s| s.0 == self.name)) {
            return Err(anyhow!("{} is not a declared table of this module", self.name).into());
        }
        Ok(())
    }

    /// Each value under a declared column, of its kind.
    fn checked<'v>(
        &self,
        values: &[(&str, &'v str)],
    ) -> anyhow::Result<Vec<(&'static str, &'v str)>> {
        values
            .iter()
            .map(|(column, value)| {
                let found = self.columns.iter().find(|c| c.0 == *column);
                let (name, kind, _) = found
                    .ok_or_else(|| anyhow!("side table {}: no column {column:?}", self.name))?;
                kind.check(name, value)?;
                Ok((*name, *value))
            })
            .collect()
    }

    pub(crate) async fn row(
        &self,
        conn: &mut SqliteConnection,
        own: &[Arc<EntityDef>],
        key: &str,
    ) -> Result<Option<Value>, CommandError> {
        self.own(own)?;
        let columns: Vec<&str> = self.columns.iter().map(|c| c.0).collect();
        let sql = format!(
            "SELECT {} FROM {} WHERE {} = ?",
            columns.join(", "),
            self.name,
            self.key.0
        );
        let row = sqlx::query(AssertSqlSafe(sql))
            .bind(key)
            .fetch_optional(conn)
            .await
            .map_err(anyhow::Error::from)?;
        let Some(row) = row else { return Ok(None) };
        let mut out = Map::new();
        for (i, column) in columns.iter().enumerate() {
            let value: Option<String> = row.try_get(i).map_err(anyhow::Error::from)?;
            out.insert((*column).to_owned(), value.into());
        }
        Ok(Some(out.into()))
    }

    /// `false`: a row of this key is there, and stays as it is.
    pub(crate) async fn add(
        &self,
        conn: &mut SqliteConnection,
        own: &[Arc<EntityDef>],
        key: &str,
        values: &[(&str, &str)],
    ) -> Result<bool, CommandError> {
        self.own(own)?;
        self.key.1.check(self.key.0, key)?;
        let values = self.checked(values)?;
        let missing = self
            .columns
            .iter()
            .find(|c| c.2 && !values.iter().any(|v| v.0 == c.0));
        if let Some((column, ..)) = missing {
            return Err(anyhow!("side table {}: {column} is required", self.name).into());
        }
        let columns: String = values.iter().map(|v| format!(", {}", v.0)).collect();
        let sql = format!(
            "INSERT OR IGNORE INTO {} ({}{columns}) VALUES (?{})",
            self.name,
            self.key.0,
            ", ?".repeat(values.len())
        );
        let query = sqlx::query(AssertSqlSafe(sql)).bind(key);
        let query = values.iter().fold(query, |q, v| q.bind(v.1));
        let done = query.execute(conn).await.map_err(anyhow::Error::from)?;
        Ok(done.rows_affected() == 1)
    }

    /// `false`: no row of this key.
    pub(crate) async fn set(
        &self,
        conn: &mut SqliteConnection,
        own: &[Arc<EntityDef>],
        key: &str,
        values: &[(&str, &str)],
    ) -> Result<bool, CommandError> {
        self.own(own)?;
        let values = self.checked(values)?;
        if values.is_empty() {
            return Err(anyhow!("side table {}: nothing to set", self.name).into());
        }
        let set: Vec<String> = values.iter().map(|v| format!("{} = ?", v.0)).collect();
        let sql = format!(
            "UPDATE {} SET {} WHERE {} = ?",
            self.name,
            set.join(", "),
            self.key.0
        );
        let query = values
            .iter()
            .fold(sqlx::query(AssertSqlSafe(sql)), |q, v| q.bind(v.1));
        let done = query
            .bind(key)
            .execute(conn)
            .await
            .map_err(anyhow::Error::from)?;
        Ok(done.rows_affected() == 1)
    }
}

/// What `ModuleBuilder::setup` takes: a module's own DDL, or a declaration.
pub enum Setup {
    Sql(&'static str),
    Table(SideTable),
}

impl From<&'static str> for Setup {
    fn from(sql: &'static str) -> Setup {
        Setup::Sql(sql)
    }
}

impl From<SideTable> for Setup {
    fn from(table: SideTable) -> Setup {
        Setup::Table(table)
    }
}

impl Setup {
    pub(crate) fn sql(&self) -> std::borrow::Cow<'static, str> {
        match self {
            Setup::Sql(sql) => (*sql).into(),
            Setup::Table(table) => table.ddl().into(),
        }
    }
}
