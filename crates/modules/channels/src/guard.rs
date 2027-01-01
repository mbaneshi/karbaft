//! Threads and messages are written only by this module's own commands: each
//! hook of the two types asks which command the write belongs to. The generic
//! `<type>.create/update/delete` commands, still registered, are refused.

use karb_core::sdk::{ActorKind, Command, Ctx, RecordHook, anyhow};

use crate::{reply, send, testing, views};

/// The commands that write a thread or a message; the last two exist only in
/// a test's site.
const WRITERS: [&str; 5] = [
    send::Send::NAME,
    reply::Reply::NAME,
    views::MarkRead::NAME,
    testing::SEALED_WRITE,
    testing::SEED_THREAD,
];

/// Refuses a write that is not one of [`WRITERS`]'.
pub(crate) fn own_command(hook: &RecordHook<'_>) -> anyhow::Result<()> {
    if !WRITERS.contains(&hook.command()) {
        anyhow::bail!("channels: written only by its own commands");
    }
    Ok(())
}

/// True for the kernel's retention sweep (system actor, cause `retention`),
/// the only other delete let through: it purges rows past their days.
pub(crate) fn retention_sweep(ctx: &Ctx) -> bool {
    ctx.actor.kind == ActorKind::System && ctx.cause.as_deref() == Some("retention")
}

/// The delete hooks' side: the retention sweep passes, anything else is one of
/// the module's commands.
pub(crate) fn own_delete(hook: &RecordHook<'_>, ctx: &Ctx) -> anyhow::Result<()> {
    if retention_sweep(ctx) {
        return Ok(());
    }
    own_command(hook)
}
