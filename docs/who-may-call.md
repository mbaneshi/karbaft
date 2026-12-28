# Who may call a command

One list of names, used twice: a command declares the set of callers it accepts (`Command::CALLERS`), and a command is told which one is calling (`ctx.caller()`). The founder's yes of 28 December 07:00 makes F's reading the basis: a set of kinds of caller, not three fixed values. Session 6 builds the kernel part with P1 (`refactor/visitor-form-step`); mcp's page on `claude/job-only-commands` (ea88631b) is the start, and this page replaces it.

## The names

`Caller`, in `core::sdk`:

| Name | Who | Today's `ActorKind` |
|---|---|---|
| `Person` | someone signed in to the dashboard | `Human` |
| `Agent` | an assistant, as its autonomy allows | `Agent` |
| `Visitor` | a member of the public on the site | `Visitor` |
| `Job` | the site's own jobs and the kernel | `System` |

The permission is still checked first, and an agent's autonomy still applies. The set is said per command, never inferred from the permission's name or the autonomy, and the kernel's gate reads it in one place.

**Default**: `Person, Agent, Job`. A visitor is refused unless the command names `Visitor`. Today a visitor also passes any `Auto` command it holds the permission for; that rule goes. The generated intake commands name `Visitor`, and so do the five reviewed ones (`appointment.find_slots`, `.hold`, `.confirm`, `.cancel_by_link`, `crm.demo_link.open`); `VISITOR = true` goes.

## A signed-in member, later

A visitor who has signed in on the site (`/u/sign-in`) is a member. P1 does not add the name, because no command needs it yet; it keeps the place free:

- `Caller` is `#[non_exhaustive]`: a module's `match` on it already has a wildcard arm, so a new name breaks no module.
- A member **is a visitor**: a command that names `Visitor` accepts members too. A later `Member` name would mean "only a visitor who has signed in", so adding it changes no existing declaration.
- What a member carries is its opaque `subject_id` from the sign-in area (provision-fixes), never its phone number, and only as a value in the call: no table, no new stored field, and the event log writes what it writes today.
- Booking's own code step is replaced by this sign-in (the founder, 28 December 07:00); provision-fixes builds that on top of P1, and shows before `dev` that booking once does not make a lasting member and that old bookings are still read.

Another home (a second site calling this one) is left out until a command needs it; it would be one more name.

## Job only

A command that only the site's jobs may run names `Job` alone. mcp's five calls of `job_only(ctx)` in the command bodies (`content.publication.record`, `.claim`, `.finish`, `mcp.key.revoke_for_user`, `mcp.api.sweep`) become that declaration, and a test walks every command declared for jobs alone and expects a person to be refused. The walk cannot see a declaration that was taken away, so `job_only.rs` also names the five money jobs and expects each to be declared for jobs alone.

The operator on the command line (`Actor::operator`) is a `Person`, recorded as `operator:cli`, holding the rights the command lists. What nobody types is a `Job` (`Actor::job`): `karb data import` is one, since scheduled scripts call it.

Open for F: there is no right that names writing a table by hand; today only "is a person" is checked (`karb data put`, which lists `data:read`).
