//! What a module says of a side table: the plain declaration. It names
//! nothing of the kernel, so a record type and its hooks may hold one.

use anyhow::ensure;
use serde_json::Value;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

/// What a column may hold. The kernel checks every value written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// A record's id, or a key of its kind: no spaces, at most 100 bytes.
    Id,
    /// A moment, RFC 3339.
    Moment,
    /// A day, `2026-12-31`.
    Day,
    /// A whole number.
    Number,
    /// `0` or `1`.
    Flag,
    /// One of these words.
    Word(&'static [&'static str]),
    /// A digest: no spaces, at most 128 bytes.
    Hash,
    /// Text a program made, never a person, or from a published source:
    /// `made_by` says which.
    Machine { max: usize, made_by: &'static str },
}

impl Column {
    pub(crate) fn check(self, column: &str, value: &Value) -> anyhow::Result<()> {
        let token = |max| {
            let bad = |c: char| c.is_whitespace() || c.is_control();
            value
                .as_str()
                .is_some_and(|v| !v.is_empty() && v.len() <= max && !v.contains(bad))
        };
        let text = |good: fn(&str) -> bool| value.as_str().is_some_and(good);
        let ok = match self {
            Column::Id => token(100),
            Column::Moment => text(|v| chrono::DateTime::parse_from_rfc3339(v).is_ok()),
            Column::Day => text(|v| v.len() == 10 && v.parse::<chrono::NaiveDate>().is_ok()),
            Column::Number => value.is_i64(),
            Column::Flag => value.is_boolean(),
            Column::Word(words) => value.as_str().is_some_and(|v| words.contains(&v)),
            Column::Hash => token(128),
            Column::Machine { max, .. } => value.as_str().is_some_and(|v| v.len() <= max),
        };
        // The value may be anything: the error names the column alone.
        ensure!(ok, "side table: {column}: not of its kind");
        Ok(())
    }

    pub(crate) fn sql(self) -> &'static str {
        match self {
            Column::Number | Column::Flag => "INTEGER",
            _ => "TEXT",
        }
    }

    pub(crate) fn read(self, row: &SqliteRow, at: usize) -> Result<Value, sqlx::Error> {
        Ok(match self {
            Column::Number => row.try_get::<Option<i64>, _>(at)?.into(),
            Column::Flag => row.try_get::<Option<bool>, _>(at)?.into(),
            _ => row.try_get::<Option<String>, _>(at)?.into(),
        })
    }
}

/// How long a table's rows stay.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kept {
    /// As long as the record of this type with the same key.
    With(&'static str),
    /// For ever, and why.
    Ever(&'static str),
}

/// One table: its key, its columns, and how long a row stays.
///
/// `shape` numbers the declaration, in the program only: a later one adds
/// optional columns and keeps every column's meaning.
#[derive(Debug, Clone)]
pub struct SideTable {
    pub(crate) name: &'static str,
    pub(crate) shape: u32,
    pub(crate) key: Vec<(&'static str, Column)>,
    pub(crate) columns: Vec<(&'static str, Column, bool)>,
    pub(crate) unique: Vec<&'static [&'static str]>,
    pub(crate) kept: Kept,
    pub(crate) unlogged: Option<&'static str>,
    pub(crate) counted: bool,
}

impl SideTable {
    pub fn new(name: &'static str) -> SideTable {
        SideTable {
            name,
            shape: 1,
            key: Vec::new(),
            columns: Vec::new(),
            unique: Vec::new(),
            kept: Kept::With(""),
            unlogged: None,
            counted: false,
        }
    }

    pub fn shape(mut self, shape: u32) -> SideTable {
        self.shape = shape;
        self
    }

    /// A column of the table's key; up to three.
    pub fn key(mut self, column: &'static str, kind: Column) -> SideTable {
        self.key.push((column, kind));
        self
    }

    /// The whole key, a number the database counts: rows come by `append`
    /// alone.
    pub fn counted(mut self, column: &'static str) -> SideTable {
        self.key.push((column, Column::Number));
        self.counted = true;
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

    /// No two rows hold the same values in these columns.
    pub fn unique(mut self, columns: &'static [&'static str]) -> SideTable {
        self.unique.push(columns);
        self
    }

    /// The module's record type whose deletion takes the row with the same
    /// key along.
    pub fn goes_with(mut self, record_type: &'static str) -> SideTable {
        self.kept = Kept::With(record_type);
        self
    }

    /// Rows stay; `why` is for whoever reviews the module.
    pub fn kept_for_ever(mut self, why: &'static str) -> SideTable {
        self.kept = Kept::Ever(why);
        self
    }

    /// A write here needs no event: claims, counters, what a poller saw.
    /// `why` is for whoever reviews the module. It lets a transaction commit
    /// without an event only when every row it changed is in such tables.
    pub fn unlogged(mut self, why: &'static str) -> SideTable {
        self.unlogged = Some(why);
        self
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = (&'static str, Column)> {
        let columns = self.columns.iter().map(|c| (c.0, c.1));
        self.key.iter().copied().chain(columns)
    }

    pub(crate) fn has(&self, column: &str) -> bool {
        self.all().any(|c| c.0 == column)
    }

    pub(crate) fn keys(&self) -> Vec<&'static str> {
        self.key.iter().map(|k| k.0).collect()
    }
}
