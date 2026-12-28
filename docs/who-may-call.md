# Who may call a command (proposed shape; session 6 builds the kernel part)
A command names a set of kinds of caller. The permission is still checked first, and an agent's autonomy still applies.
- `Person`: signed in. Needs it alone today: `mcp.key.create`.
- `Agent`: an assistant. Needs it today: `crm.outreach.draft` (with `Person`).
- `Visitor`: anonymous, public. Needs it today: `appointment.hold` (with `Person`).
- `Job`: the site's own jobs. Needs it alone today: `mcp.api.sweep`.
Left out until a command needs it: a signed-in member, another home.
The names should be those a command is told about its caller; these follow today's `ActorKind` (`System` is `Job`).
The set is said per command, never inferred from the permission's name, and the kernel's gate reads it in one place.
Then five `job_only(ctx)` calls become `{Job}` and both helpers go: `content.publication.record`, `.claim`, `.finish`, `mcp.key.revoke_for_user`, `mcp.api.sweep`.
