//! The shape a record's data is in, kept beside the record. The database drops
//! a record's stamp on any write of its data, so a program that knows nothing
//! of stamps cannot leave a wrong one behind. No row means 0: not known.
//! Nothing writes a stamp yet: a release reads it before one does. Whoever
//! writes one does it in the transaction of the data write and AFTER it:
//! written before, the trigger removes it again.

use crate::entity::EntityDef;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::collections::HashSet;
use std::sync::Arc;

/// The database keeps the text it was made with, spaces too: this one and the
/// triggers' stay byte for byte those of v0.18.52, so all sites are alike.
const TABLE: &str = "CREATE TABLE IF NOT EXISTS record_shape (
            kind TEXT NOT NULL, id TEXT NOT NULL, shape INTEGER NOT NULL,
            PRIMARY KEY (kind, id))";

/// The stamps' table, and the triggers that keep `kind`'s records in `table`
/// from holding a stale one. `INSERT OR REPLACE` removes a row without running
/// a delete trigger, and `UPDATE OR REPLACE` can move a row onto another's id:
/// so there is a trigger after insert, and the one after update watches `id`.
///
/// A site keeps a trigger for ever once made. To change one, give it the next
/// number and drop the old name here (`DROP TRIGGER IF EXISTS`).
///
/// One transaction for the whole site: each write of its own waits for the
/// disk, and a site coming from an older version makes about 150. Cut short,
/// none is there and the next start makes them. It holds the write lock from its
/// beginning, so another program's write is waited for, up to five seconds; when
/// nothing is missing it asks for no lock.
///
/// `table` and `kind` go into the text: `EntityDef::of`, which alone makes a
/// record type's names, asserts both are `^[a-z][a-z0-9_]*$`.
pub(crate) async fn ensure(
    pool: &SqlitePool,
    records: impl Iterator<Item = &Arc<EntityDef>>,
) -> anyhow::Result<()> {
    let made: HashSet<String> = sqlx::query_scalar("SELECT name FROM sqlite_master")
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();
    let mut missing = Vec::new();
    if !made.contains("record_shape") {
        missing.push(TABLE.to_owned());
    }
    for def in records {
        let (table, kind) = (&def.table, &def.type_);
        for (name, after, ids) in [
            ("insert", "INSERT", "NEW.id"),
            ("update", "UPDATE OF data, id", "OLD.id, NEW.id"),
            ("delete", "DELETE", "OLD.id"),
        ] {
            let trigger = format!("{table}_shape_{name}_1");
            if !made.contains(&trigger) {
                missing.push(format!(
                    "CREATE TRIGGER IF NOT EXISTS {trigger} AFTER {after} ON {table}\n             \
                     BEGIN DELETE FROM record_shape WHERE kind = '{kind}' AND id IN ({ids}); END"
                ));
            }
        }
    }
    if missing.is_empty() {
        return Ok(());
    }
    let mut tx = crate::db::begin_write_in(pool).await?;
    for sql in missing {
        sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The shape of the record, or 0 when it is not known.
pub async fn shape_of(pool: &SqlitePool, kind: &str, id: &str) -> anyhow::Result<u32> {
    let shape: Option<u32> =
        sqlx::query_scalar("SELECT shape FROM record_shape WHERE kind = ? AND id = ?")
            .bind(kind)
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(shape.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
    struct Made {}
    impl crate::entity::Entity for Made {
        const TYPE: &'static str = "up";
        const LABEL: &'static str = "";
        const LABEL_PLURAL: &'static str = "";
        const TITLE_FIELD: &'static str = "";
    }

    fn records() -> [Arc<EntityDef>; 2] {
        ["m_a", "m_b"].map(|t| {
            let mut def = EntityDef::of::<Made>("made");
            def.table = t.to_owned();
            Arc::new(def)
        })
    }
    async fn table(pool: &SqlitePool, name: &str) {
        let sql = format!("CREATE TABLE {name} (id TEXT PRIMARY KEY, data TEXT)");
        sqlx::query(AssertSqlSafe(sql)).execute(pool).await.unwrap();
    }
    async fn made(pool: &SqlitePool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE sql LIKE '%record_shape%'")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// Cut short at the last table, nothing is there; the next call makes all.
    #[tokio::test]
    async fn all_triggers_or_none() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        table(&pool, "m_a").await;
        assert!(ensure(&pool, records().iter()).await.is_err());
        assert_eq!(made(&pool).await, 0);
        table(&pool, "m_b").await;
        for _ in 0..2 {
            ensure(&pool, records().iter()).await.unwrap();
            assert_eq!(
                made(&pool).await,
                7,
                "the table and three triggers per type"
            );
        }
        let text = async |name: &str| -> String {
            sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE name = ?")
                .bind(name.to_owned())
                .fetch_one(&pool)
                .await
                .unwrap()
        };
        let gap = " ".repeat(12);
        assert_eq!(
            text("record_shape").await,
            format!(
                "CREATE TABLE record_shape (\n{gap}kind TEXT NOT NULL, id TEXT NOT NULL, \
                 shape INTEGER NOT NULL,\n{gap}PRIMARY KEY (kind, id))"
            )
        );
        assert_eq!(
            text("m_a_shape_insert_1").await,
            format!(
                "CREATE TRIGGER m_a_shape_insert_1 AFTER INSERT ON m_a\n{gap} BEGIN DELETE FROM \
                 record_shape WHERE kind = 'up' AND id IN (NEW.id); END"
            )
        );
    }

    /// Another program writes at that moment: with something to make, its write
    /// is waited for; with nothing to make, nobody waits.
    #[tokio::test]
    async fn another_writer_is_waited_for_only_when_something_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        table(&pool, "m_a").await;
        ensure(&pool, records()[..1].iter()).await.unwrap();
        table(&pool, "m_b").await;
        let mut other = pool.begin().await.unwrap();
        sqlx::query("INSERT INTO m_a (id) VALUES ('x')")
            .execute(&mut *other)
            .await
            .unwrap();

        let (all, a) = (records(), std::time::Instant::now());
        ensure(&pool, all[..1].iter()).await.unwrap();
        assert!(a.elapsed().as_secs() < 2, "nothing to make, so no lock");

        let waits = ensure(&pool, all.iter());
        let writes = async {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            other.commit().await.unwrap();
        };
        let (done, ()) = tokio::join!(waits, writes);
        done.unwrap();
        assert_eq!(made(&pool).await, 7);
    }

    /// It stands in the program's own line of writers and takes the lock with
    /// its turn, not at its first statement: the line's limit is what ends it.
    #[tokio::test]
    async fn it_takes_its_turn_among_the_programs_own_writes() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        table(&pool, "m_a").await;
        let holder = crate::db::begin_write_in(&pool).await.unwrap();
        crate::db::tune_write_queue(&pool, std::time::Duration::from_millis(100), false);
        let a = std::time::Instant::now();
        assert!(ensure(&pool, records()[..1].iter()).await.is_err());
        assert!(a.elapsed().as_secs() < 3, "not the database's five seconds");
        drop(holder);
        ensure(&pool, records()[..1].iter()).await.unwrap();
        assert_eq!(made(&pool).await, 4);
    }
}
