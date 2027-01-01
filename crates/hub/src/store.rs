//! The hub's SQLite store (WAL, file mode 0600).
//!
//! Every write here is direct: the hub is a program of its own with a database
//! of its own and no module, and the kernel declares and reaches tables only
//! through a module.

use anyhow::Context;
use chrono::{DateTime, SecondsFormat, Utc};
use karb_core::capability::Update;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::fmt;
use std::path::Path;
use std::time::Duration;

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fresh {
    Yes,
    No,
}

/// Lifecycle of a logged update; maps to the `update_log.state` CHECK values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Received,
    Processing,
    Done,
    Unknown,
    Ignored,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Received => "received",
            State::Processing => "processing",
            State::Done => "done",
            State::Unknown => "unknown",
            State::Ignored => "ignored",
        }
    }
    fn parse(s: &str) -> State {
        match s {
            "processing" => State::Processing,
            "done" => State::Done,
            "unknown" => State::Unknown,
            "ignored" => State::Ignored,
            _ => State::Received,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRow {
    pub update_id: i64,
    pub from_id: String,
    pub chat_id: String,
    pub message_id: String,
    pub state: State,
    pub site_id: Option<String>,
    pub turn_ref: Option<String>,
}

/// A Bale user's link to a site. `id` is hub-side (uuid v7); `token` is the
/// site-issued bearer token and is redacted from `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Link {
    pub id: String,
    pub bale_user_id: String,
    pub site_id: String,
    pub token: String,
    pub expires_at: String,
}

impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Link")
            .field("id", &self.id)
            .field("bale_user_id", &self.bale_user_id)
            .field("site_id", &self.site_id)
            .field("token", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

fn ts(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn now() -> String {
    ts(Utc::now())
}

fn link_from(r: &sqlx::sqlite::SqliteRow) -> Link {
    Link {
        id: r.get("id"),
        bale_user_id: r.get("bale_user_id"),
        site_id: r.get("site_id"),
        token: r.get("token"),
        expires_at: r.get("expires_at"),
    }
}

impl Store {
    /// Opens (creating, mode 0600) and migrates the hub database.
    pub async fn open(path: &Path) -> anyhow::Result<Store> {
        secure_file(path).context("preparing the database file")?;
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5))
            .foreign_keys(true)
            .pragma("temp_store", "MEMORY")
            .pragma("secure_delete", "ON");
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await
            .context("opening the hub database")?;
        MIGRATOR
            .run(&pool)
            .await
            .context("running hub migrations")?;
        Ok(Store { pool })
    }

    /// The next `getUpdates` offset (0 on a fresh database).
    pub async fn offset(&self) -> anyhow::Result<i64> {
        let v: Option<String> = sqlx::query_scalar("SELECT v FROM meta WHERE k = 'offset'")
            .fetch_optional(&self.pool)
            .await?;
        Ok(v.and_then(|v| v.parse().ok()).unwrap_or(0))
    }

    /// Records each update (state `received`, insert-or-ignore on the primary
    /// key) and advances the offset to `max(update_id) + 1` when that is
    /// greater, in one `BEGIN IMMEDIATE` transaction. Returns each update with
    /// whether it was seen for the first time.
    pub async fn set_offset_and_record(
        &self,
        updates: &[Update],
    ) -> anyhow::Result<Vec<(Update, Fresh)>> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let at = now();
        let mut out = Vec::with_capacity(updates.len());
        for u in updates {
            // Why direct (`update_log`): the hub's database (top of this file); one statement also
            // says whether the update is fresh.
            let n = sqlx::query(
                "INSERT OR IGNORE INTO update_log (update_id, from_id, chat_id, message_id, state, at) \
                 VALUES (?, ?, ?, ?, 'received', ?)",
            )
            .bind(u.update_id)
            .bind(&u.from_id)
            .bind(&u.chat_id)
            .bind(&u.message_id)
            .bind(&at)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            out.push((u.clone(), if n == 1 { Fresh::Yes } else { Fresh::No }));
        }
        let next = updates.iter().map(|u| u.update_id).max().unwrap_or(0) + 1;
        let current: Option<String> = sqlx::query_scalar("SELECT v FROM meta WHERE k = 'offset'")
            .fetch_optional(&mut *tx)
            .await?;
        let current: i64 = current.and_then(|v| v.parse().ok()).unwrap_or(0);
        if next > current {
            // Why direct (`meta`): the hub's database; the update offset.
            sqlx::query(
                "INSERT INTO meta (k, v) VALUES ('offset', ?) \
                 ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            )
            .bind(next.to_string())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(out)
    }

    pub async fn set_state(&self, update_id: i64, state: State) -> anyhow::Result<()> {
        // Why direct (`update_log.state`): the hub's database.
        sqlx::query("UPDATE update_log SET state = ? WHERE update_id = ?")
            .bind(state.as_str())
            .bind(update_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The logged state of an update, if it was recorded.
    pub async fn state(&self, update_id: i64) -> anyhow::Result<Option<State>> {
        let s: Option<String> =
            sqlx::query_scalar("SELECT state FROM update_log WHERE update_id = ?")
                .bind(update_id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(s.as_deref().map(State::parse))
    }

    /// Marks the update `processing` and records which site and turn it went to.
    pub async fn set_processing(
        &self,
        update_id: i64,
        site_id: &str,
        turn_ref: &str,
    ) -> anyhow::Result<()> {
        // Why direct (`update_log`, one turn begun): the hub's database.
        sqlx::query(
            "UPDATE update_log SET state = 'processing', site_id = ?, turn_ref = ? WHERE update_id = ?",
        )
        .bind(site_id)
        .bind(turn_ref)
        .bind(update_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Startup recovery, one statement (so one transaction). Every `processing`
    /// row becomes `unknown`, and so does every stale `received` row that
    /// looks like a private chat (`from_id` non-empty and equal to `chat_id`):
    /// it provably made no site call. Other stale `received` rows (groups,
    /// anything else) become `ignored`. Nothing is ever retried. Returns only
    /// the rows that became `unknown`, in update order, so the user can be
    /// told to resend.
    pub async fn recover_interrupted(&self) -> anyhow::Result<Vec<UpdateRow>> {
        // Why direct (`update_log`, after a restart): the hub's database; and each row's new state
        // is computed from the row, in one statement that returns it.
        let rows = sqlx::query(
            "UPDATE update_log SET state = CASE \
               WHEN state = 'processing' OR (from_id <> '' AND from_id = chat_id) THEN 'unknown' \
               ELSE 'ignored' END \
             WHERE state IN ('processing', 'received') \
             RETURNING update_id, from_id, chat_id, message_id, state, site_id, turn_ref",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut out: Vec<UpdateRow> = rows
            .iter()
            .map(|r| UpdateRow {
                update_id: r.get("update_id"),
                from_id: r.get("from_id"),
                chat_id: r.get("chat_id"),
                message_id: r.get("message_id"),
                state: State::parse(r.get("state")),
                site_id: r.get("site_id"),
                turn_ref: r.get("turn_ref"),
            })
            .filter(|r| r.state == State::Unknown)
            .collect();
        out.sort_by_key(|r| r.update_id);
        Ok(out)
    }

    /// Active = not revoked. The stored `expires_at` is the expiry at redeem
    /// time and is not enforced: the site slides it on use and is the
    /// authority. A link the site rejects (401) is marked revoked here.
    pub async fn link_for(&self, user: &str, site: &str) -> anyhow::Result<Option<Link>> {
        let r = sqlx::query(
            "SELECT id, bale_user_id, site_id, token, expires_at FROM link WHERE bale_user_id = ? AND site_id = ? \
             AND revoked_at IS NULL",
        )
        .bind(user)
        .bind(site)
        .fetch_optional(&self.pool)
        .await?;
        Ok(r.as_ref().map(link_from))
    }

    /// Active links of a user ordered by `site_id` then `id` (stable for `/use N`).
    pub async fn links_of(&self, user: &str) -> anyhow::Result<Vec<Link>> {
        let rows = sqlx::query(
            "SELECT id, bale_user_id, site_id, token, expires_at FROM link WHERE bale_user_id = ? \
             AND revoked_at IS NULL ORDER BY site_id, id",
        )
        .bind(user)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(link_from).collect())
    }

    /// Stores a fresh link, replacing any existing link of (user, site): the
    /// old row, its conversation and any selection pointing at it are removed.
    /// `expires_at` must be RFC 3339; it is normalised to UTC.
    pub async fn upsert_link(
        &self,
        bale_user_id: &str,
        site_id: &str,
        token: &str,
        expires_at: &str,
    ) -> anyhow::Result<Link> {
        let expires_at = ts(DateTime::parse_from_rfc3339(expires_at)
            .map_err(|_| anyhow::anyhow!("expires_at is not RFC 3339"))?
            .with_timezone(&Utc));
        let id = uuid::Uuid::now_v7().to_string();
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let old: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM link WHERE bale_user_id = ? AND site_id = ? AND revoked_at IS NULL",
        )
        .bind(bale_user_id)
        .bind(site_id)
        .fetch_all(&mut *tx)
        .await?;
        for o in &old {
            clear_pointers(&mut tx, o).await?;
            // Why direct (`link`, the replaced one): the hub's database.
            sqlx::query("DELETE FROM link WHERE id = ?")
                .bind(o)
                .execute(&mut *tx)
                .await?;
        }
        // Why direct (`link`): the hub's database; the row holds a site's token.
        sqlx::query(
            "INSERT INTO link (id, bale_user_id, site_id, token, expires_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(bale_user_id)
        .bind(site_id)
        .bind(token)
        .bind(&expires_at)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Link {
            id,
            bale_user_id: bale_user_id.into(),
            site_id: site_id.into(),
            token: token.into(),
            expires_at,
        })
    }

    /// The user's own choice (`/unlink`): revokes a link and clears its
    /// conversation and any selection of it.
    pub async fn revoke_link(&self, link_id: &str) -> anyhow::Result<()> {
        self.revoke(link_id, true).await
    }

    /// The site rejected the link's token (401): revokes it and clears its
    /// conversation but KEEPS a selection pointing at it, so the user is asked
    /// to choose again instead of being routed to another link.
    pub async fn mark_revoked(&self, link_id: &str) -> anyhow::Result<()> {
        self.revoke(link_id, false).await
    }

    async fn revoke(&self, link_id: &str, clear_selection: bool) -> anyhow::Result<()> {
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        // Why direct (`link.revoked_at`): the hub's database.
        sqlx::query("UPDATE link SET revoked_at = ? WHERE id = ? AND revoked_at IS NULL")
            .bind(now())
            .bind(link_id)
            .execute(&mut *tx)
            .await?;
        if clear_selection {
            clear_pointers(&mut tx, link_id).await?;
        } else {
            clear_conversation_in(&mut tx, link_id).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn select(&self, user: &str, link_id: &str) -> anyhow::Result<()> {
        // Why direct (`selection`): the hub's database.
        sqlx::query(
            "INSERT INTO selection (bale_user_id, link_id) VALUES (?, ?) \
             ON CONFLICT(bale_user_id) DO UPDATE SET link_id = excluded.link_id",
        )
        .bind(user)
        .bind(link_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The raw selection row: the link id the user last chose, whether or not
    /// that link is still active.
    pub async fn selection_of(&self, user: &str) -> anyhow::Result<Option<String>> {
        Ok(
            sqlx::query_scalar("SELECT link_id FROM selection WHERE bale_user_id = ?")
                .bind(user)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    /// The user's selected link, if it is still active (not revoked).
    pub async fn selected(&self, user: &str) -> anyhow::Result<Option<Link>> {
        let r = sqlx::query(
            "SELECT l.id, l.bale_user_id, l.site_id, l.token, l.expires_at FROM selection s \
             JOIN link l ON l.id = s.link_id \
             WHERE s.bale_user_id = ? AND l.revoked_at IS NULL",
        )
        .bind(user)
        .fetch_optional(&self.pool)
        .await?;
        Ok(r.as_ref().map(link_from))
    }

    pub async fn conversation(&self, link_id: &str) -> anyhow::Result<Option<String>> {
        Ok(
            sqlx::query_scalar("SELECT conversation_id FROM conversation WHERE link_id = ?")
                .bind(link_id)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    pub async fn set_conversation(
        &self,
        link_id: &str,
        conversation_id: &str,
    ) -> anyhow::Result<()> {
        // Why direct (`conversation`): the hub's database.
        sqlx::query(
            "INSERT INTO conversation (link_id, conversation_id) VALUES (?, ?) \
             ON CONFLICT(link_id) DO UPDATE SET conversation_id = excluded.conversation_id",
        )
        .bind(link_id)
        .bind(conversation_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Forgets the stored conversation (e.g. the site no longer has it).
    pub async fn clear_conversation(&self, link_id: &str) -> anyhow::Result<()> {
        // Why direct (`conversation`, forgotten): the hub's database.
        sqlx::query("DELETE FROM conversation WHERE link_id = ?")
            .bind(link_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

async fn clear_conversation_in(
    tx: &mut sqlx::SqliteConnection,
    link_id: &str,
) -> anyhow::Result<()> {
    // Why direct (`conversation`, with its link): the hub's database.
    sqlx::query("DELETE FROM conversation WHERE link_id = ?")
        .bind(link_id)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn clear_pointers(tx: &mut sqlx::SqliteConnection, link_id: &str) -> anyhow::Result<()> {
    clear_conversation_in(&mut *tx, link_id).await?;
    // Why direct (`selection`, with its link): the hub's database.
    sqlx::query("DELETE FROM selection WHERE link_id = ?")
        .bind(link_id)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

/// Creates the file with mode 0600 if missing, tightens it if looser.
#[cfg(unix)]
fn secure_file(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    let mode = std::fs::metadata(path)?.permissions().mode() & 0o777;
    if mode != 0o600 {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn secure_file(_path: &Path) -> std::io::Result<()> {
    Ok(())
}
