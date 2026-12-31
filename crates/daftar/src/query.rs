//! The owner's read-only query box (spec Part 4, rulings 2 and 3).
//!
//! Four independent locks keep it from writing or leaking secrets:
//! 1. the text must be a single `SELECT`, `WITH` or `EXPLAIN` statement;
//! 2. it runs on its own read-only connection (`db::open_read_only`);
//! 3. with `PRAGMA query_only = ON`;
//! 4. under a SQLite authorizer that allows reading and functions only,
//!    and reads the catalogue's hidden columns (`password_hash`,
//!    `token_hash`, link codes) as NULL.
//!
//! A progress handler interrupts it after [`QUERY_TIMEOUT_MS`]; at most
//! [`QUERY_ROW_CAP`] rows come back. Every accepted query is recorded as
//! `data.queried` **before** it runs, holding the SQL with every string and
//! number literal replaced by `?` and a SHA-256 of the full text; never
//! its results.

use super::types::{QUERY_ROW_CAP, QUERY_TIMEOUT_MS, QueryResponse};
use super::value::read;
use super::{DaftarError, record};
use futures_util::TryStreamExt;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, Column, Executor, Row, SqlSafeStr, SqlitePool};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::path::Path;
use std::time::{Duration, Instant};

/// Longest accepted query text, in bytes.
pub const MAX_SQL_BYTES: usize = 20_000;

/// One lexical piece of SQL, as far as the checks need.
#[derive(Debug, PartialEq)]
enum Tok<'a> {
    Space,
    Comment,
    /// `'…'` or `X'…'`.
    Str,
    /// `"…"`: an identifier, but SQLite reads an unknown one as a string,
    /// so it is treated as a literal (it may hold a value).
    DqStr,
    /// `` `…` `` or `[…]`: identifiers.
    Quoted(&'a str),
    Number,
    Word(&'a str),
    Semi,
    Other(&'a str),
}

fn tokens(sql: &str) -> Result<Vec<Tok<'_>>, DaftarError> {
    let b = sql.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let unterminated = || DaftarError::QueryRejected("unterminated quote or comment".into());
    // Index just past a quote that started at `i`, with `q` doubled inside.
    let close = |i: usize, q: u8| -> Option<usize> {
        let mut j = i + 1;
        while j < b.len() {
            if b[j] == q {
                if j + 1 < b.len() && b[j + 1] == q {
                    j += 2;
                    continue;
                }
                return Some(j + 1);
            }
            j += 1;
        }
        None
    };
    while i < b.len() {
        let c = b[i];
        let start = i;
        if sql[i..].starts_with('\u{feff}') {
            // SQLite reads a byte order mark at the start of a token as a space.
            i += '\u{feff}'.len_utf8();
            out.push(Tok::Space);
        } else if c.is_ascii_whitespace() {
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            out.push(Tok::Space);
        } else if c == b'-' && b.get(i + 1) == Some(&b'-') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            out.push(Tok::Comment);
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let end = sql[i + 2..].find("*/").ok_or_else(unterminated)?;
            i = i + 2 + end + 2;
            out.push(Tok::Comment);
        } else if c == b'\'' {
            i = close(i, b'\'').ok_or_else(unterminated)?;
            out.push(Tok::Str);
        } else if (c == b'x' || c == b'X') && b.get(i + 1) == Some(&b'\'') {
            i = close(i + 1, b'\'').ok_or_else(unterminated)?;
            out.push(Tok::Str);
        } else if c == b'"' {
            i = close(i, b'"').ok_or_else(unterminated)?;
            out.push(Tok::DqStr);
        } else if c == b'`' {
            i = close(i, b'`').ok_or_else(unterminated)?;
            out.push(Tok::Quoted(&sql[start..i]));
        } else if c == b'[' {
            let end = sql[i..].find(']').ok_or_else(unterminated)?;
            i += end + 1;
            out.push(Tok::Quoted(&sql[start..i]));
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            if c == b'0' && matches!(b.get(i + 1), Some(b'x' | b'X')) {
                i += 2;
                while i < b.len() && b[i].is_ascii_hexdigit() {
                    i += 1;
                }
            } else {
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || b[i] == b'_') {
                    i += 1;
                }
                if i < b.len() && matches!(b[i], b'e' | b'E') {
                    i += 1;
                    if i < b.len() && matches!(b[i], b'+' | b'-') {
                        i += 1;
                    }
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            out.push(Tok::Number);
        } else if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 {
            while i < b.len()
                && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$' || b[i] >= 0x80)
            {
                i += 1;
            }
            out.push(Tok::Word(&sql[start..i]));
        } else if c == b';' {
            i += 1;
            out.push(Tok::Semi);
        } else {
            // One character (keeps UTF-8 boundaries: ASCII here).
            i += 1;
            out.push(Tok::Other(&sql[start..i]));
        }
    }
    Ok(out)
}

/// Accepts exactly one `SELECT`, `WITH` or `EXPLAIN` statement (a
/// trailing `;` is fine).
pub fn check(sql: &str) -> Result<(), DaftarError> {
    if sql.len() > MAX_SQL_BYTES {
        return Err(DaftarError::QueryRejected(format!(
            "longer than {MAX_SQL_BYTES} bytes"
        )));
    }
    let toks = tokens(sql)?;
    let mut meaningful = toks
        .iter()
        .filter(|t| !matches!(t, Tok::Space | Tok::Comment));
    match meaningful.next() {
        Some(Tok::Word(w))
            if ["select", "with", "explain"]
                .iter()
                .any(|k| w.eq_ignore_ascii_case(k)) => {}
        Some(_) => {
            return Err(DaftarError::QueryRejected(
                "only SELECT, WITH and EXPLAIN are allowed".into(),
            ));
        }
        None => return Err(DaftarError::QueryRejected("empty query".into())),
    }
    for t in toks.iter() {
        match t {
            // A join is written with ON.
            Tok::Word(w)
                if w.eq_ignore_ascii_case("using") || w.eq_ignore_ascii_case("natural") =>
            {
                return Err(DaftarError::QueryJoin);
            }
            // The box takes no parameters.
            Tok::Other("$" | "@" | ":" | "#" | "?") => {
                return Err(DaftarError::QueryRejected(
                    "parameters are not allowed".into(),
                ));
            }
            _ => {}
        }
    }
    let mut seen_semi = false;
    for t in meaningful {
        if seen_semi {
            return Err(DaftarError::QueryRejected(
                "only one statement is allowed".into(),
            ));
        }
        if *t == Tok::Semi {
            seen_semi = true;
        }
    }
    Ok(())
}

/// The SQL with every string, blob, number and double-quoted literal
/// replaced by `?` and comments dropped, whitespace collapsed: what the
/// event stores (ruling 3).
pub fn strip_literals(sql: &str) -> String {
    let Ok(toks) = tokens(sql) else {
        return "?".to_owned();
    };
    let mut out = String::new();
    for t in toks {
        match t {
            Tok::Space | Tok::Comment => {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            Tok::Str | Tok::DqStr | Tok::Number => out.push('?'),
            Tok::Quoted(s) | Tok::Word(s) | Tok::Other(s) => out.push_str(s),
            Tok::Semi => out.push(';'),
        }
    }
    out.trim().to_owned()
}

pub fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Read-only pragmas the table-valued functions (`pragma_table_info(…)`)
/// may use.
const READ_PRAGMAS: &[&str] = &[
    "table_info",
    "table_xinfo",
    "table_list",
    "index_list",
    "index_info",
    "index_xinfo",
    "foreign_key_list",
    "database_list",
    "collation_list",
    "function_list",
    "module_list",
    "pragma_list",
    "compile_options",
];

/// # Safety
/// Called by SQLite with NULL or valid NUL-terminated strings.
unsafe fn text<'a>(p: *const c_char) -> &'a str {
    if p.is_null() {
        ""
    } else {
        // SAFETY: SQLite passes NUL-terminated strings that outlive the call.
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }
}

/// The SQLite authorizer: reading and functions only; hidden columns, and
/// every column of a withheld table, read as NULL. Its user data is the
/// withheld table prefixes, only read.
unsafe extern "C" fn authorize(
    user: *mut c_void,
    action: c_int,
    a1: *const c_char,
    a2: *const c_char,
    _db: *const c_char,
    _trigger: *const c_char,
) -> c_int {
    use libsqlite3_sys as ffi;
    // SAFETY (all `text` calls): pointers come straight from SQLite.
    match action {
        ffi::SQLITE_SELECT | ffi::SQLITE_RECURSIVE => ffi::SQLITE_OK,
        ffi::SQLITE_READ => {
            let (table, column) = unsafe { (text(a1), text(a2)) };
            // SAFETY: the `Vec` `run_with_timeout` owns for the connection's life.
            let withheld = unsafe { &*user.cast::<Vec<String>>() };
            let lower = table.to_ascii_lowercase();
            // Of SQLite's own tables, the box reads the schema.
            if lower.starts_with("sqlite_")
                && !matches!(lower.as_str(), "sqlite_schema" | "sqlite_master")
                && !lower.ends_with("temp_master")
            {
                return ffi::SQLITE_DENY;
            }
            if withheld.iter().any(|p| lower.starts_with(p.as_str()))
                || super::catalogue::not_in_query()
                    .any(|(t, c)| t.eq_ignore_ascii_case(table) && c.eq_ignore_ascii_case(column))
            {
                ffi::SQLITE_IGNORE
            } else {
                ffi::SQLITE_OK
            }
        }
        ffi::SQLITE_FUNCTION => {
            let name = unsafe { text(a2) };
            if name.eq_ignore_ascii_case("load_extension") {
                ffi::SQLITE_DENY
            } else {
                ffi::SQLITE_OK
            }
        }
        ffi::SQLITE_PRAGMA => {
            // Statement-level PRAGMA never passes `check`; this is reached by
            // the table-valued functions, whose argument is a table name.
            let name = unsafe { text(a1) };
            if READ_PRAGMAS.iter().any(|p| p.eq_ignore_ascii_case(name)) {
                ffi::SQLITE_OK
            } else {
                ffi::SQLITE_DENY
            }
        }
        _ => ffi::SQLITE_DENY,
    }
}

/// Runs one query for the owner. The caller checks `data:query`;
/// [`super::owner_only`] runs here too. `pool` is the site's normal pool,
/// for the event; the query itself runs on a fresh read-only connection
/// to the database in `data_dir`. Tables whose name starts with one of
/// `withheld` keep their rows' count and read as NULL.
pub async fn run(
    pool: &SqlitePool,
    data_dir: &Path,
    ctx: &Ctx,
    sql: &str,
    withheld: &[String],
) -> Result<QueryResponse, DaftarError> {
    run_with_timeout(
        pool,
        data_dir,
        ctx,
        sql,
        withheld,
        Duration::from_millis(QUERY_TIMEOUT_MS),
    )
    .await
}

/// [`run`] with another limit, for tests.
pub async fn run_with_timeout(
    pool: &SqlitePool,
    data_dir: &Path,
    ctx: &Ctx,
    sql: &str,
    withheld: &[String],
    limit: Duration,
) -> Result<QueryResponse, DaftarError> {
    super::owner_only(&ctx.actor)?;
    check(sql)?;
    let event_seq = record(
        pool,
        ctx,
        "data.query",
        "query",
        "data.queried",
        json!({"sql": strip_literals(sql), "sha256": sha256_hex(sql)}),
    )
    .await?;
    // Outlives the connection that points at it.
    let withheld = Box::new(withheld.to_vec());
    let ro = karb_core::db::open_read_only(data_dir).await?;
    let out = execute(&ro, sql, &withheld, limit).await;
    ro.close().await;
    let (columns, rows, truncated, elapsed_ms) = out?;
    Ok(QueryResponse {
        columns,
        rows,
        truncated,
        elapsed_ms,
        event_seq,
    })
}

type Output = (Vec<String>, Vec<Vec<Value>>, bool, u64);

async fn execute(
    ro: &SqlitePool,
    sql: &str,
    withheld: &Vec<String>,
    limit: Duration,
) -> Result<Output, DaftarError> {
    let mut conn = ro.acquire().await?;
    sqlx::query("PRAGMA query_only = ON")
        .execute(&mut *conn)
        .await?;
    let started = Instant::now();
    let deadline = started + limit;
    {
        let mut handle = conn.lock_handle().await?;
        // SAFETY: the handle is locked (no statement runs concurrently), and
        // `authorize` only reads `withheld`, which outlives the connection.
        unsafe {
            libsqlite3_sys::sqlite3_set_authorizer(
                handle.as_raw_handle().as_ptr(),
                Some(authorize),
                std::ptr::from_ref(withheld).cast_mut().cast(),
            );
        }
        handle.set_progress_handler(1_000, move || Instant::now() < deadline);
    }
    let timed_out = |e: sqlx::Error| {
        if Instant::now() >= deadline {
            DaftarError::QueryTimeout
        } else {
            match e.as_database_error() {
                Some(db) => DaftarError::QueryFailed(db.message().to_owned()),
                None => DaftarError::Other(e.into()),
            }
        }
    };
    let work = async {
        let mut columns: Vec<String> = Vec::new();
        let mut rows = Vec::new();
        let mut truncated = false;
        {
            let mut stream = sqlx::query(AssertSqlSafe(sql.to_owned())).fetch(&mut *conn);
            while let Some(row) = stream.try_next().await.map_err(timed_out)? {
                if columns.is_empty() {
                    columns = row.columns().iter().map(|c| c.name().to_owned()).collect();
                }
                if rows.len() == QUERY_ROW_CAP {
                    truncated = true;
                    break;
                }
                rows.push((0..row.len()).map(|i| read(&row, i)).collect::<Vec<_>>());
            }
        }
        if columns.is_empty() {
            let d = (&mut *conn)
                .describe(AssertSqlSafe(sql.to_owned()).into_sql_str())
                .await
                .map_err(timed_out)?;
            columns = d.columns().iter().map(|c| c.name().to_owned()).collect();
        }
        Ok::<_, DaftarError>((columns, rows, truncated))
    };
    // The progress handler interrupts SQLite; this is the backstop.
    let res = tokio::time::timeout(limit + Duration::from_millis(500), work)
        .await
        .map_err(|_| DaftarError::QueryTimeout)?;
    let (columns, rows, truncated) = res?;
    Ok((
        columns,
        rows,
        truncated,
        started.elapsed().as_millis() as u64,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_one_read_statement() {
        assert!(check("SELECT 1").is_ok());
        assert!(check("  -- hi\n with x as (select 1) select * from x;").is_ok());
        assert!(check("EXPLAIN QUERY PLAN SELECT * FROM users").is_ok());
        assert!(check("select ';' as semi").is_ok());
    }

    #[test]
    fn refuses_everything_else() {
        for sql in [
            "INSERT INTO users VALUES (1)",
            "UPDATE users SET kind = 'x'",
            "DELETE FROM users",
            "ATTACH DATABASE 'x.db' AS x",
            "PRAGMA query_only = OFF",
            "SELECT 1; DELETE FROM users",
            "SELECT 1; SELECT 2",
            "/* x */ DROP TABLE users",
            "",
            "SELECT 'unterminated",
        ] {
            assert!(check(sql).is_err(), "{sql}");
        }
    }

    #[test]
    fn strips_every_literal() {
        assert_eq!(
            strip_literals(
                "SELECT * FROM x -- 09121234567\nWHERE phone = '09121234567' AND n > 3.5e2 \
                 AND h = x'ff' AND name = \"Ali\" AND `t`.id = 0x1F"
            ),
            "SELECT * FROM x WHERE phone = ? AND n > ? AND h = ? AND name = ? AND `t`.id = ?"
        );
        assert_eq!(strip_literals("select a1 from t2"), "select a1 from t2");
    }

    /// Every way SQLite joins two tables.
    #[tokio::test]
    async fn join_forms() {
        let sides = [
            "",
            "INNER",
            "CROSS",
            "LEFT",
            "LEFT OUTER",
            "RIGHT",
            "RIGHT OUTER",
            "FULL",
            "FULL OUTER",
        ];
        let mut forms = vec![
            "SELECT g.code FROM g, shut WHERE g.code = shut.code".to_owned(),
            "SELECT g.code FROM g WHERE g.code IN shut".to_owned(),
            "SELECT g.code FROM g WHERE g.code IN (SELECT * FROM shut)".to_owned(),
            "SELECT g.code FROM g WHERE EXISTS (SELECT 1 FROM shut WHERE code = g.code)".to_owned(),
            "SELECT g.code FROM g INTERSECT SELECT * FROM shut".to_owned(),
        ];
        for side in sides {
            for natural in ["", "NATURAL "] {
                for on in ["", " ON g.code = shut.code", " USING (code)"] {
                    forms.push(format!(
                        "SELECT g.code FROM g {natural}{side} JOIN shut{on}"
                    ));
                }
            }
        }
        let shut = vec!["shut".to_owned()];
        let (mut ran, mut differing) = (0, 0);
        for form in forms {
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            for sql in [
                "CREATE TABLE shut (code TEXT)",
                "INSERT INTO shut VALUES ('123456')",
            ] {
                sqlx::query(sql).execute(&pool).await.unwrap();
            }
            let sql = format!("WITH g(code) AS (VALUES ('123456')) {form}");
            let other = sql.replace("VALUES ('123456')", "VALUES ('000000')");
            let limit = Duration::from_secs(2);
            let hit = execute(&pool, &sql, &shut, limit).await;
            pool.close().await;
            let Ok((_, rows, ..)) = hit else { continue };
            ran += 1;
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            for sql in [
                "CREATE TABLE shut (code TEXT)",
                "INSERT INTO shut VALUES ('123456')",
            ] {
                sqlx::query(sql).execute(&pool).await.unwrap();
            }
            let (_, miss, ..) = execute(&pool, &other, &shut, limit).await.unwrap();
            if rows.len() != miss.len() {
                differing += 1;
                assert!(matches!(check(&sql), Err(DaftarError::QueryJoin)), "{form}");
            }
        }
        assert!(ran > 30, "{ran} forms ran");
        assert!(differing > 0);
    }
}
