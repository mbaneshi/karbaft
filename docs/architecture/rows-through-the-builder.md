# The server's rows register through a module's builder

Kernel piece 5, the registering half. Thirteen files of the server put their commands into the program with `&mut Commands`. The aim is
that none does. This page says what the first one showed and what the others need. Read at d0d7891c7.

## What is there today

- A `ModuleBuilder` is made in one place, `ModuleRegistry::build_gated`, one for each `Module`. Nobody else can make one.
- Every `Module` gets a stored row in `site_modules`, an entry in the list the modules page and the packs read, and a switch.
- So a row cannot be a module of its own without showing. It can stand in a module that exists: a `Module` that hands on the manifest and
  the declarations of the real one and adds commands. That needs no new name.

## Done: the week plan (`content_plan.rs`)

It stands in the `content` module. The list of commands (name, description, permission, autonomy, visitor, input) is the same to the byte
before and after in four builds: without features 163, karbaft.ir's list 281, default 292, full 354.

| | before | after |
|---|---|---|
| lines of the row | 221 | 221 |
| doors | 9 | 7 (`Commands` and `ModuleRegistry` went) |
| lines of `app.rs` | | one fewer |
| the server naming a module by its id | 57 | 56 |

Three answers change, only while `content` is off, and each becomes what every other command of that module says:

1. The four commands are no longer offered in the lists a person, a key or the assistant gets. Before they were offered and refused.
2. When the module's subscription has ended, a person hears "the subscription has ended", not "the module is off".
3. The refusal comes before the input is read, so a wrong input to a module that is off is told "off".

## The twelve others

| Row | Its commands belong to | Exists only after the modules are built |
|---|---|---|
| `work_rules` | the `work` module | settings, module list, the finished commands |
| `hooks`, `plans`, `translations_view`, `supervise` | no module | nothing, only the database |
| `colleagues`, `pay` | no module | nothing, but each does more at start (roles; payments) |
| `inbound_work` | no module | the intake |
| `live` | no module | settings |
| `entitlements` | no module | module list (sales) |
| `brief`, `proactive` | no module | settings, module list, inbox sources, proposals |

**Two questions for F, before the second commit:**

1. **Eleven rows belong to no module.** The only module every site has is the kernel's own, `site` (pages and posts). Standing in it adds no
   entry and no stored row. But `site` has a switch: the page hides it, the command `modules.set_enabled` takes it. Whoever turned it off
   would then also stop the outbox, the brief, payments and the pausing of jobs, which run on today. Either that is accepted, or `site` can
   no longer be switched off (one refusal in the kernel, no new name, but a changed answer), or these rows need another way.
2. **Five of the twelve need things that do not exist when a module declares itself.** They can take an empty cell that is filled later, as
   `work_rules` and `proactive` already do for the commands. It works without a new name, but a cell that is never filled is found only
   when the command runs. `work_rules` has one thing more: with `work` off its hourly job answers "nothing changed" today; behind the
   module's switch it would be refused, and the job would show as failed, unless the module declares the job as well.
