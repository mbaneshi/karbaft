//! A module's side table, declared, not written as SQL. No person's words and
//! no personal data: those belong in a record. A write here logs no event, so
//! [`crate::module_db::Tx::commit`] still asks for one.

use crate::command::CommandError;
use crate::entity::EntityDef;
use crate::records::{Find, bind};
use crate::side_declaration::Kept;
pub use crate::side_declaration::{Column, SideTable};
use anyhow::{anyhow, ensure};
use serde_json::{Map, Value};
use sqlx::sqlite::SqliteRow;
use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};

impl SideTable {
    /// Checks the declaration at boot and ties the table to its record.
    pub(crate) fn attach(&self, entities: &mut [EntityDef]) -> anyhow::Result<()> {
        let plain = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        };
        ensure!(
            plain(self.name)
                && self.all().all(|c| plain(c.0))
                && (1..=3).contains(&self.key.len())
                && self.unique.iter().all(|u| u.iter().all(|c| self.has(c)))
                && self.shape == 1,
            "side table {:?}: a name, a key of one to three, plain column names and shape 1 \
             (the kernel cannot add a later column yet)",
            self.name
        );
        for (column, kind) in self.all() {
            let said = !matches!(kind, Column::Machine { made_by: "", .. });
            ensure!(said, "side table {}: who makes {column}?", self.name);
        }
        ensure!(
            !entities.iter().any(|d| d.table == self.name),
            "side table {} is the table of a record",
            self.name
        );
        ensure!(
            self.unlogged != Some(""),
            "side table {}: says why its writes need no event",
            self.name
        );
        let held = match self.kept {
            Kept::With(type_) => {
                let def = entities.iter_mut().find(|d| d.type_ == type_);
                let one = def.filter(|_| self.key.len() == 1);
                one.map(|d| d.side.push((self.name, self.key[0].0)))
                    .is_some()
            }
            Kept::Ever(why) => !why.is_empty(),
        };
        ensure!(
            held,
            "side table {}: says neither a record its rows go with (one key), \
             nor why for ever",
            self.name
        );
        Ok(())
    }

    /// The statement that makes the table on a new site.
    pub(crate) fn ddl(&self) -> String {
        let one = self.key.len() == 1;
        let keyed = if one { "PRIMARY KEY" } else { "NOT NULL" };
        let mut lines: Vec<String> = Vec::new();
        for (column, kind) in &self.key {
            lines.push(format!("{column} {} {keyed}", kind.sql()));
        }
        for (column, kind, required) in &self.columns {
            let null = if *required { " NOT NULL" } else { "" };
            lines.push(format!("{column} {}{null}", kind.sql()));
        }
        if !one {
            lines.push(format!("PRIMARY KEY ({})", self.keys().join(", ")));
        }
        for columns in &self.unique {
            lines.push(format!("UNIQUE ({})", columns.join(", ")));
        }
        let lines = lines.join(",\n        ");
        format!(
            "CREATE TABLE IF NOT EXISTS {} (\n        {lines}\n    );",
            self.name
        )
    }

    /// The table the site has means what is declared: columns, their types,
    /// which may be empty, the key and what is unique. How it was written
    /// does not count.
    async fn agrees(&self, pool: &SqlitePool) -> anyhow::Result<()> {
        type Found = (String, String, bool, i64, bool);
        let columns: Vec<Found> = sqlx::query_as(
            "SELECT name, upper(type), \"notnull\", pk, dflt_value IS NOT NULL \
             FROM pragma_table_info(?)",
        )
        .bind(self.name)
        .fetch_all(pool)
        .await?;
        let keys = self.key.iter().zip(1..).map(|(k, at)| (k.0, k.1, true, at));
        let rest = self.columns.iter().map(|c| (c.0, c.1, c.2, 0));
        let declared: Vec<_> = keys.chain(rest).collect();
        for (name, kind, required, at) in &declared {
            // A key column holds a value; SQLite does not always say so.
            let same = columns.iter().any(|c| {
                c.0 == *name && c.1 == kind.sql() && c.3 == *at && (*at > 0 || c.2 == *required)
            });
            ensure!(same, "{}: column {name} differs", self.name);
        }
        // A column not declared here: a newer version's. It stays in the way
        // only if a row cannot be written without it.
        for (name, _, required, key, filled) in columns.iter().filter(|c| !self.has(&c.0)) {
            let skippable = *key == 0 && (!required || *filled);
            ensure!(skippable, "{}: column {name} is unknown", self.name);
            tracing::warn!(table = self.name, %name, "a column not declared here");
        }
        let unique: Vec<String> = sqlx::query_scalar(
            "SELECT (SELECT group_concat(name) FROM pragma_index_info(il.name)) \
             FROM pragma_index_list(?) il WHERE \"unique\" AND origin != 'pk' AND NOT partial",
        )
        .bind(self.name)
        .fetch_all(pool)
        .await?;
        let declared: Vec<String> = self.unique.iter().map(|u| u.join(",")).collect();
        for columns in declared.iter().chain(&unique) {
            let both = declared.contains(columns) && unique.contains(columns);
            ensure!(both, "{}: unique ({columns}) differs", self.name);
        }
        Ok(())
    }

    /// The declaration of this name the module made at start. A side call is
    /// checked against it; the value given only names the table.
    fn declared<'o>(&self, own: &'o [SideTable]) -> Result<&'o SideTable, CommandError> {
        let found = own.iter().find(|t| t.name == self.name);
        found.ok_or_else(|| anyhow!("{} is not a declared table of this module", self.name).into())
    }

    /// Whether a write in the table `self` names needs no event.
    pub(crate) fn quiet(&self, own: &[SideTable]) -> bool {
        self.declared(own).is_ok_and(|t| t.unlogged.is_some())
    }

    /// Each value under a column, of its kind, or `null`: the column holds
    /// nothing. A key column after the first is given as a value too.
    fn checked<'v>(
        &self,
        values: &'v [(&str, Value)],
    ) -> anyhow::Result<Vec<(&'static str, &'v Value)>> {
        values
            .iter()
            .map(|(column, value)| {
                let rest = self.key.iter().skip(1).map(|k| (k.0, k.1, true));
                let mut known = self.columns.iter().copied().chain(rest);
                let found = known.find(|c| c.0 == *column);
                let (name, kind, required) = found
                    .ok_or_else(|| anyhow!("side table {}: no column {column:?}", self.name))?;
                if required || !value.is_null() {
                    kind.check(name, value)?;
                }
                Ok((name, value))
            })
            .collect()
    }

    fn condition(&self, find: &Find) -> anyhow::Result<String> {
        find.condition(|field| {
            ensure!(self.has(field), "{} has no column {field:?}", self.name);
            Ok(field.to_owned())
        })
    }

    /// The one row under `key`, in a table with one key column.
    pub(crate) fn keyed(&self, own: &[SideTable], key: &str) -> Result<Find, CommandError> {
        let t = self.declared(own)?;
        if t.key.len() != 1 {
            return Err(anyhow!("{}: a key of several", t.name).into());
        }
        Ok(Find::all().eq(t.key[0].0, key.to_owned()))
    }

    pub(crate) async fn row(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        key: &str,
    ) -> Result<Option<Value>, CommandError> {
        let t = self.declared(own)?;
        let mut rows = t.rows(conn, own, &t.keyed(own, key)?).await?;
        Ok(rows.pop().map(|mut row| {
            row.as_object_mut().map(|o| o.remove(t.key[0].0));
            row
        }))
    }

    /// Every column of the rows `find` names; equal ones come by the key.
    pub(crate) async fn rows(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        find: &Find,
    ) -> Result<Vec<Value>, CommandError> {
        let t = self.declared(own)?;
        let columns: Vec<(&str, Column)> = t.all().collect();
        let names: Vec<&str> = columns.iter().map(|c| c.0).collect();
        let sql = format!(
            "SELECT {} FROM {} WHERE {} {}",
            names.join(", "),
            t.name,
            t.condition(find)?,
            find.tail(&t.keys(), |c| t.has(c))?
        );
        let query = bind!(sqlx::query(AssertSqlSafe(sql)), find.values());
        let rows = query.fetch_all(conn).await.map_err(anyhow::Error::from)?;
        let row = |row: &SqliteRow| -> Result<Value, sqlx::Error> {
            let mut out = Map::new();
            for (at, (name, kind)) in columns.iter().enumerate() {
                out.insert((*name).to_owned(), kind.read(row, at)?);
            }
            Ok(out.into())
        };
        let rows: Result<_, _> = rows.iter().map(row).collect();
        Ok(rows.map_err(anyhow::Error::from)?)
    }

    /// `false`: the key or a uniqueness is taken, and that row stays.
    pub(crate) async fn add(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        key: &str,
        values: &[(&str, Value)],
    ) -> Result<bool, CommandError> {
        let t = self.declared(own)?;
        let (column, kind) = t.key[0];
        kind.check(column, &Value::from(key))?;
        let values = t.checked(values)?;
        let required = t.columns.iter().filter(|c| c.2).map(|c| c.0);
        for needed in required.chain(t.key.iter().skip(1).map(|k| k.0)) {
            if !values.iter().any(|v| v.0 == needed) {
                return Err(anyhow!("side table {}: {needed} is required", t.name).into());
            }
        }
        let columns: String = values.iter().map(|v| format!(", {}", v.0)).collect();
        let sql = format!(
            "INSERT INTO {} ({column}{columns}) VALUES (?{}) ON CONFLICT DO NOTHING",
            t.name,
            ", ?".repeat(values.len())
        );
        let query = sqlx::query(AssertSqlSafe(sql)).bind(key);
        let query = bind!(query, values.iter().map(|v| v.1));
        let done = query.execute(conn).await.map_err(anyhow::Error::from)?;
        Ok(done.rows_affected() == 1)
    }

    /// Adds many rows with the same columns, in one statement; how many were
    /// added. One that is taken is left out and the others are added: whoever
    /// wants all or none compares the number.
    pub(crate) async fn add_all(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        rows: &[(&str, Vec<(&str, Value)>)],
    ) -> Result<u64, CommandError> {
        let t = self.declared(own)?;
        let Some((_, first)) = rows.first() else {
            return Ok(0);
        };
        let (key_column, kind) = t.key[0];
        let names: Vec<&str> = t.checked(first)?.iter().map(|v| v.0).collect();
        let required = t.columns.iter().filter(|c| c.2).map(|c| c.0);
        for needed in required.chain(t.key.iter().skip(1).map(|k| k.0)) {
            if !names.contains(&needed) {
                return Err(anyhow!("side table {}: {needed} is required", t.name).into());
            }
        }
        let mut all = Vec::with_capacity(rows.len());
        for (key, values) in rows {
            kind.check(key_column, &Value::from(*key))?;
            let values = t.checked(values)?;
            if !values.iter().map(|v| v.0).eq(names.iter().copied()) {
                return Err(anyhow!("side table {}: rows of other columns", t.name).into());
            }
            let mut row = vec![Value::from(*key)];
            row.extend(values.iter().map(|v| v.1.clone()));
            all.push(Value::from(row));
        }
        let columns: String = names.iter().map(|n| format!(", {n}")).collect();
        let head = format!("INSERT INTO {} ({key_column}{columns})", t.name);
        // One text for any number of rows, so it is prepared once.
        let cells: Vec<String> = (0..=names.len())
            .map(|n| format!("value ->> {n}"))
            .collect();
        let sql = format!(
            "{head} SELECT {} FROM json_each(?1) WHERE true ON CONFLICT DO NOTHING",
            cells.join(", ")
        );
        let query = sqlx::query(AssertSqlSafe(sql)).bind(Value::from(all).to_string());
        let done = query.execute(conn).await.map_err(anyhow::Error::from)?;
        Ok(done.rows_affected())
    }

    /// Sets columns of the rows `find` names, and says how many there were.
    pub(crate) async fn set(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        find: &Find,
        values: &[(&str, Value)],
    ) -> Result<u64, CommandError> {
        let t = self.declared(own)?;
        let values = t.checked(values)?;
        let moves_key = values.iter().any(|v| t.keys().contains(&v.0));
        if !find.narrows() || moves_key {
            return Err(anyhow!("side table {}: not a set", t.name).into());
        }
        let set: Vec<String> = values.iter().map(|v| format!("{} = ?", v.0)).collect();
        let sql = format!(
            "UPDATE {} SET {} WHERE {}",
            t.name,
            set.join(", "),
            t.condition(find)?
        );
        let query = sqlx::query(AssertSqlSafe(sql));
        let query = bind!(query, values.iter().map(|v| v.1));
        let query = bind!(query, find.values());
        let done = query.execute(conn).await.map_err(anyhow::Error::from)?;
        Ok(done.rows_affected())
    }

    /// Takes away the rows `find` names, and says how many.
    pub(crate) async fn drop_rows(
        &self,
        conn: &mut SqliteConnection,
        own: &[SideTable],
        find: &Find,
    ) -> Result<u64, CommandError> {
        let t = self.declared(own)?;
        if !find.narrows() {
            return Err(anyhow!("side table {}: not a drop", t.name).into());
        }
        let sql = format!("DELETE FROM {} WHERE {}", t.name, t.condition(find)?);
        let query = bind!(sqlx::query(AssertSqlSafe(sql)), find.values());
        let done = query.execute(conn).await.map_err(anyhow::Error::from)?;
        Ok(done.rows_affected())
    }
}

/// A table is declared once: a call finds its declaration by name. Each
/// record type of the module gets the list, for its hooks.
pub(crate) fn hand_out<'a>(
    setup: &'a [Setup],
    types: &mut [EntityDef],
) -> anyhow::Result<&'a [Setup]> {
    let all = tables(setup);
    let mut names: Vec<&str> = all.iter().map(|t| t.name).collect();
    names.sort_unstable();
    let twice = names.windows(2).find(|n| n[0] == n[1]);
    ensure!(twice.is_none(), "side table {:?} is declared twice", twice);
    for def in types {
        def.tables = all.clone();
    }
    Ok(setup)
}

/// The side tables `setup` declares.
pub(crate) fn tables(setup: &[Setup]) -> Vec<SideTable> {
    let table = |s: &Setup| match s {
        Setup::Sql(_) => None,
        Setup::Table(table) => Some(table.clone()),
    };
    setup.iter().filter_map(table).collect()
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
    /// Makes what is not there yet, and compares a declared table with it.
    pub(crate) async fn apply(&self, pool: &SqlitePool) -> anyhow::Result<()> {
        sqlx::raw_sql(AssertSqlSafe(self.sql().into_owned()))
            .execute(pool)
            .await?;
        match self {
            Setup::Sql(_) => Ok(()),
            Setup::Table(table) => table.agrees(pool).await,
        }
    }

    pub(crate) fn sql(&self) -> std::borrow::Cow<'static, str> {
        match self {
            Setup::Sql(sql) => (*sql).into(),
            Setup::Table(table) => table.ddl().into(),
        }
    }
}
