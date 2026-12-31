//! Colleagues: the owner adds people to the dashboard, gives each one role,
//! switches them off and on, and makes a one-time sign-in link.
//!
//! - Every command is `Never` for agents: an assistant, inside or outside,
//!   never adds a person, changes a role or makes a link, not even as a
//!   proposal.
//! - Nobody changes their own access, and a site always keeps at least one
//!   owner who is on. Both are decided in the write transaction, so two
//!   owners acting at the same moment cannot leave none.
//! - Switching off ends, in that same transaction, everything that acts in
//!   the person's name: sessions, sign-in links, codes and chat links.
//!   [`crate::auth::user_by_id`] then knows no such user, so a running turn
//!   or an outside assistant stops too. A module that keeps keys subscribes
//!   to `user.switched_off` and `user.link_issued`.
//! - Events name the user's id and roles, never a name or a phone (K6).

use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::settings::country_in;
use crate::types::phone::local_mobile;
use crate::{auth::Actor, auth::ActorKind, auth::AuthError, auth::PasswordGate, hash::Secret};
use anyhow::{Context, anyhow};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// The role that owns the site. Its stored name stays `admin`, so an
/// existing site changes nothing; a screen calls it the owner.
pub const OWNER_ROLE: &str = "admin";
/// Held only through `*:*`: no other role may name it.
pub const PERMISSION: &str = "staff:manage";
/// How long a sign-in link lasts, like the first owner's.
const LINK_HOURS: i64 = 72;
const MAX_USERNAME: usize = 40;

pub struct Staff {
    pool: SqlitePool,
    passwords: PasswordGate,
}

/// Whether a role, by name and its permissions, carries management rights:
/// the owner's, or the right to manage colleagues.
fn manages(name: &str, perms: &str) -> bool {
    let perms = serde_json::from_str(perms).unwrap_or_default();
    let holder = Actor {
        perms,
        ..Actor::system()
    };
    name == OWNER_ROLE || holder.can(PERMISSION)
}

/// Whether the dashboard user `id` has management rights, switched on or off.
pub async fn holds_management(pool: &SqlitePool, id: &str) -> anyhow::Result<bool> {
    let roles: Vec<(String, String)> = sqlx::query_as(
        "SELECT r.name, r.perms FROM user_roles ur
         JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = ?",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(roles.iter().any(|(name, perms)| manages(name, perms)))
}

/// Whether giving `role` gives management rights to someone who has none:
/// a new colleague (`to` is `None`) or the user `to`.
pub async fn gives_management(
    pool: &SqlitePool,
    role: &str,
    to: Option<&str>,
) -> anyhow::Result<bool> {
    let perms: Option<String> = sqlx::query_scalar("SELECT perms FROM roles WHERE name = ?")
        .bind(role)
        .fetch_optional(pool)
        .await?;
    if !perms.is_some_and(|p| manages(role, &p)) {
        return Ok(false);
    }
    match to {
        Some(id) => Ok(!holds_management(pool, id).await?),
        None => Ok(true),
    }
}

/// Creates or updates a ready role. The owner's role is not one of them, and
/// a ready role never holds a wildcard or a grant to decide or manage.
pub async fn ensure_role(pool: &SqlitePool, name: &str, perms: &[String]) -> anyhow::Result<()> {
    anyhow::ensure!(name != OWNER_ROLE, "the owner's role is not a ready role");
    for p in perms {
        let reserved = ["staff:", "changeset:", "proposal:"];
        anyhow::ensure!(
            !p.contains('*') && !reserved.iter().any(|r| p.starts_with(r)),
            "role {name} may not hold {p}"
        );
    }
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES (?, ?, ?)
         ON CONFLICT (name) DO UPDATE SET perms = excluded.perms",
    )
    .bind(crate::ids::new_id())
    .bind(name)
    .bind(serde_json::to_string(perms)?)
    .execute(pool)
    .await?;
    Ok(())
}

fn refused(field: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(format!("/{field}"), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

impl Staff {
    pub fn new(pool: SqlitePool, passwords: PasswordGate) -> Staff {
        Staff { pool, passwords }
    }

    pub fn register_commands(staff: &Arc<Staff>, commands: &mut Commands) {
        commands.register(List(staff.clone()));
        commands.register(Add(staff.clone()));
        commands.register(SetRole(staff.clone()));
        commands.register(SetActive(staff.clone()));
        commands.register(SignInLink(staff.clone()));
    }

    /// The write transaction of an owner's act. The caller is checked again
    /// inside it: someone switched off or demoted a moment ago is refused.
    async fn begin(&self, ctx: &Ctx) -> Result<crate::db::WriteTx, CommandError> {
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(other)?;
        by_an_owner(&mut tx, ctx).await?;
        Ok(tx)
    }
}

async fn by_an_owner(tx: &mut SqliteConnection, ctx: &Ctx) -> Result<(), CommandError> {
    let may = match ctx.actor.kind {
        ActorKind::System => true,
        ActorKind::Human => roles_of(tx, &ctx.actor.sub, true)
            .await?
            .iter()
            .any(|r| r == OWNER_ROLE),
        ActorKind::Agent | ActorKind::Visitor => false,
    };
    if may {
        return Ok(());
    }
    Err(CommandError::Forbidden {
        reason: "only an owner manages colleagues".to_owned(),
    })
}

/// What `users.set_active` does, on the caller's own write transaction, so
/// that it stands or falls with what the caller does beside it. The command's
/// registry checks (`Commands::authorize`) are the caller's to make.
pub async fn set_active_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    input: &SetActiveInput,
) -> Result<(), CommandError> {
    not_self(ctx, &input.id)?;
    by_an_owner(tx, ctx).await?;
    if is_on(tx, &input.id).await? == input.active {
        return Ok(());
    }
    sqlx::query("UPDATE users SET active = ? WHERE id = ?")
        .bind(input.active)
        .bind(&input.id)
        .execute(&mut *tx)
        .await
        .map_err(other)?;
    let name = if input.active {
        "user.switched_on"
    } else {
        keeps_an_owner(tx).await?;
        end_access(tx, &input.id).await?;
        "user.switched_off"
    };
    event(tx, ctx, &input.id, name, None, None).await
}

/// Ends everything signed in as `user_id`.
async fn end_access(tx: &mut SqliteConnection, user_id: &str) -> Result<(), CommandError> {
    for sql in [
        "DELETE FROM sessions WHERE user_id = ?",
        "DELETE FROM setup_link WHERE user_id = ?",
        "DELETE FROM user_code WHERE user_id = ?",
        "DELETE FROM chat_link_code WHERE user_id = ?",
    ] {
        sqlx::query(sql)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(other)?;
    }
    crate::bot_link::revoke_all_in(tx, user_id).await?;
    Ok(())
}

/// The role names of a user, only of one who is on when `active`.
async fn roles_of(
    tx: &mut SqliteConnection,
    user_id: &str,
    active: bool,
) -> Result<Vec<String>, CommandError> {
    sqlx::query_scalar(
        "SELECT r.name FROM users u
         JOIN user_roles ur ON ur.user_id = u.id JOIN roles r ON r.id = ur.role_id
         WHERE u.id = ? AND (u.active = 1 OR ? = 0) ORDER BY r.name",
    )
    .bind(user_id)
    .bind(active)
    .fetch_all(tx)
    .await
    .map_err(other)
}

/// Whether the dashboard user `id` is on; `EntityNotFound` for no such one.
async fn is_on(tx: &mut SqliteConnection, id: &str) -> Result<bool, CommandError> {
    sqlx::query_scalar("SELECT active FROM users WHERE id = ? AND kind = 'human'")
        .bind(id)
        .fetch_optional(tx)
        .await
        .map_err(other)?
        .ok_or(CommandError::EntityNotFound)
}

async fn role_id(tx: &mut SqliteConnection, role: &str) -> Result<String, CommandError> {
    sqlx::query_scalar("SELECT id FROM roles WHERE name = ?")
        .bind(role)
        .fetch_optional(tx)
        .await
        .map_err(other)?
        .ok_or_else(|| refused("role", "unknown_role", "there is no such role"))
}

/// Refuses a change that would leave the site with no owner who is on.
async fn keeps_an_owner(tx: &mut SqliteConnection) -> Result<(), CommandError> {
    let owners: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users u
         JOIN user_roles ur ON ur.user_id = u.id JOIN roles r ON r.id = ur.role_id
         WHERE r.name = ? AND u.active = 1 AND u.kind = 'human'",
    )
    .bind(OWNER_ROLE)
    .fetch_one(tx)
    .await
    .map_err(other)?;
    if owners == 0 {
        return Err(refused("id", "last_owner", "a site keeps one owner"));
    }
    Ok(())
}

fn not_self(ctx: &Ctx, id: &str) -> Result<(), CommandError> {
    if ctx.actor.sub == id {
        return Err(refused("id", "self", "nobody changes their own access"));
    }
    Ok(())
}

/// Replaces the user's sign-in link; the token is returned once.
async fn new_link(
    tx: &mut SqliteConnection,
    user_id: &str,
    now: DateTime<Utc>,
) -> Result<String, CommandError> {
    let secret = Secret::generate();
    sqlx::query("INSERT INTO setup_link (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&secret.hash)
        .bind(user_id)
        .bind(to_db(now + Duration::hours(LINK_HOURS)))
        .execute(tx)
        .await
        .map_err(other)?;
    Ok(secret.text)
}

async fn event(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    user_id: &str,
    name: &str,
    before: Option<Value>,
    after: Option<Value>,
) -> Result<(), CommandError> {
    eventlog::append(
        tx,
        ctx,
        None,
        NewEvent {
            entity_type: "user",
            entity_id: user_id,
            event: name,
            before,
            after,
            changed: None,
        },
    )
    .await?;
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {}

#[derive(Debug, Serialize)]
pub struct Colleague {
    pub id: String,
    pub username: String,
    pub phone: Option<String>,
    pub role: String,
    pub active: bool,
}

struct List(Arc<Staff>);

#[async_trait]
impl Command for List {
    const NAME: &'static str = "users.list";
    const DESCRIPTION: &'static str = "The dashboard's users, each with a role.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Vec<Colleague>;

    async fn execute(&self, _ctx: &Ctx, _input: ListInput) -> Result<Vec<Colleague>, CommandError> {
        let rows: Vec<(String, String, Option<String>, String, bool)> = sqlx::query_as(
            "SELECT u.id, u.username, u.phone,
                    COALESCE((SELECT group_concat(r.name, ',') FROM user_roles ur
                              JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = u.id), ''),
                    u.active
             FROM users u WHERE u.kind = 'human' ORDER BY u.created_at, u.id",
        )
        .fetch_all(&self.0.pool)
        .await
        .map_err(other)?;
        Ok(rows
            .into_iter()
            .map(|(id, username, phone, role, active)| Colleague {
                id,
                username,
                phone,
                role,
                active,
            })
            .collect())
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddInput {
    /// The name the person signs in with.
    pub username: String,
    /// Their mobile. The owner vouches for it: phone-code sign-in uses it.
    pub phone: String,
    pub role: String,
}

/// A new or renewed sign-in link; the token is shown once.
#[derive(Serialize)]
pub struct Link {
    pub id: String,
    pub token: String,
}

struct Add(Arc<Staff>);

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "users.add";
    const DESCRIPTION: &'static str = "Add a dashboard user and make their sign-in link.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Link;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Link, CommandError> {
        let username = input.username.trim();
        if username.is_empty() || username.chars().count() > MAX_USERNAME {
            return Err(refused("username", "length", "1 to 40 characters"));
        }
        // A password nobody knows: the link sets the first one.
        let unusable = self
            .0
            .passwords
            .hash(Secret::generate().text)
            .await
            .map_err(|e| match e {
                AuthError::Busy => CommandError::Busy,
                e => other(anyhow!(e)),
            })?;
        let now = ctx.clock.now();
        let mut tx = self.0.begin(ctx).await?;
        // The site's country, as at sign-in, and its words for a bad number.
        let country = country_in(&mut tx).await.map_err(other)?;
        let phone = local_mobile(&input.phone, country)
            .ok_or_else(|| refused("phone", "phone", &country.refusal()))?;
        let role = role_id(&mut tx, &input.role).await?;
        for (field, sql, value) in [
            (
                "username",
                "SELECT COUNT(*) FROM users WHERE username = ?",
                username,
            ),
            (
                "phone",
                "SELECT COUNT(*) FROM users WHERE phone = ?",
                phone.as_str(),
            ),
        ] {
            let taken: i64 = sqlx::query_scalar(sql)
                .bind(value)
                .fetch_one(&mut *tx)
                .await
                .map_err(other)?;
            if taken > 0 {
                return Err(refused(field, "taken", "another user has it"));
            }
        }
        let id = ctx.ids.new_id();
        sqlx::query(
            "INSERT INTO users (id, username, password_hash, phone, created_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(username)
        .bind(unusable)
        .bind(&phone)
        .bind(to_db(now))
        .execute(&mut *tx)
        .await
        .map_err(other)?;
        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)")
            .bind(&id)
            .bind(role)
            .execute(&mut *tx)
            .await
            .map_err(other)?;
        let token = new_link(&mut tx, &id, now).await?;
        event(
            &mut tx,
            ctx,
            &id,
            "user.created",
            None,
            Some(json!({ "role": input.role })),
        )
        .await?;
        tx.commit().await.context("adding a user").map_err(other)?;
        Ok(Link { id, token })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetRoleInput {
    pub id: String,
    pub role: String,
}

struct SetRole(Arc<Staff>);

#[async_trait]
impl Command for SetRole {
    const NAME: &'static str = "users.set_role";
    const DESCRIPTION: &'static str = "Give a dashboard user another role.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SetRoleInput;
    type Output = ();

    async fn execute(&self, ctx: &Ctx, input: SetRoleInput) -> Result<(), CommandError> {
        not_self(ctx, &input.id)?;
        let mut tx = self.0.begin(ctx).await?;
        is_on(&mut tx, &input.id).await?;
        let role = role_id(&mut tx, &input.role).await?;
        let before = roles_of(&mut tx, &input.id, false).await?.join(",");
        sqlx::query("DELETE FROM user_roles WHERE user_id = ?")
            .bind(&input.id)
            .execute(&mut *tx)
            .await
            .map_err(other)?;
        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)")
            .bind(&input.id)
            .bind(role)
            .execute(&mut *tx)
            .await
            .map_err(other)?;
        keeps_an_owner(&mut tx).await?;
        event(
            &mut tx,
            ctx,
            &input.id,
            "user.role_changed",
            Some(json!({ "role": before })),
            Some(json!({ "role": input.role })),
        )
        .await?;
        tx.commit()
            .await
            .context("changing a role")
            .map_err(other)?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetActiveInput {
    pub id: String,
    pub active: bool,
}

struct SetActive(Arc<Staff>);

#[async_trait]
impl Command for SetActive {
    const NAME: &'static str = "users.set_active";
    const DESCRIPTION: &'static str = "Switch a dashboard user off or on.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SetActiveInput;
    type Output = ();

    async fn execute(&self, ctx: &Ctx, input: SetActiveInput) -> Result<(), CommandError> {
        not_self(ctx, &input.id)?;
        let mut tx = crate::db::begin_write_in(&self.0.pool)
            .await
            .map_err(other)?;
        set_active_in(&mut tx, ctx, &input).await?;
        tx.commit()
            .await
            .context("switching a user")
            .map_err(other)?;
        Ok(())
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SignInLinkInput {
    pub id: String,
}

struct SignInLink(Arc<Staff>);

#[async_trait]
impl Command for SignInLink {
    const NAME: &'static str = "users.sign_in_link";
    const DESCRIPTION: &'static str =
        "Make a user's one-time sign-in link and end everything signed in as them.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SignInLinkInput;
    type Output = Link;

    async fn execute(&self, ctx: &Ctx, input: SignInLinkInput) -> Result<Link, CommandError> {
        not_self(ctx, &input.id)?;
        let now = ctx.clock.now();
        let mut tx = self.0.begin(ctx).await?;
        if !is_on(&mut tx, &input.id).await? {
            return Err(refused("id", "off", "this user is switched off"));
        }
        end_access(&mut tx, &input.id).await?;
        let token = new_link(&mut tx, &input.id, now).await?;
        event(&mut tx, ctx, &input.id, "user.link_issued", None, None).await?;
        tx.commit()
            .await
            .context("making a sign-in link")
            .map_err(other)?;
        Ok(Link {
            id: input.id,
            token,
        })
    }
}
