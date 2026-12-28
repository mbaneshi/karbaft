# The server's rows register through a module's builder

Kernel piece 5, the registering half. Thirteen files of the server put their commands into the program with `&mut Commands`. The aim is
that none does. This page holds the way F chose, the first row that went, and what stands in front of the others. Read on v0.18.50.

## The way

The host gives the kernel two lists: its **built-in parts** and the **modules**. Both get the same `ModuleBuilder`. The place in the list says
which is which. A manifest cannot say it: one that writes `built_in` stops the start.

A built-in part is switched off by no key, no entitlement and no missing capability.

| | module | built-in part |
|---|---|---|
| `modules.set_enabled` | yes | refused, both ways: there is no such module |
| price, trial, `locked` | yes | never |
| a pack may name it | yes | no |
| row in `site_modules` | read and written | not read, not written; one from an older release stays as it was |
| list behind the modules page | always | only when it has records (`site`: pages and posts), because the data pages read them there |
| an event at the first start | yes | no |

`ModuleRegistry::is_built_in` answers the question that four places asked by comparing with `"site"`. It is a method of the registry and
stands outside the sdk.

A built-in part may also map a record onto a table the kernel's migrations made, as `site` does for pages and posts. Only the host's list
decides who may. The list stands in one place, `build_parts` in `app.rs`, and a test holds it word for word: a new part is written in the test
too, by somebody who means it.

110 files of the server's crate still hand `site` in among the modules, nearly all of them tests. It is taken once, without a word. The number
is held in `tests/command_list.rs` and only goes down; at none the lines that take it out go, and a module named twice stops the start.

A site's file (providers, wallet, control room, lane) adds no command and takes none away. Two tests hold that, one for each lane, so the
comparison of the four builds counts for every site.

## Before a site is upgraded, and the way back

**Condition for installing (F).** Before each site, read only:

```sql
SELECT enabled FROM site_modules WHERE module = 'site';
```

If it says `0`, that site is not upgraded and the founder is told: somebody switched `site` off there, and this build would switch it on.

The way back was tried with the two programs on one database, v0.18.49 and this branch, a published page on it:

| Start | `site` row after it | the page | event chain |
|---|---|---|---|
| new site, this branch | none | – | whole |
| v0.18.49 | made, `enabled = 1`, one event | 200 | whole |
| this branch | as it was, no event | 200 | whole |
| the row set to `0` by hand, then v0.18.49, this branch, v0.18.49 | stays `0` through all three | 200 | whole |

## Gone: `inbound_work.rs`

One command, `inbound.process`: no money, no sign-in, no records. It is a built-in part named `inbound`, the name its job already had. The
list of commands is the same to the byte before and after in the four builds (163, 281, 292 and 354 commands).

## Gone: the parts that are their commands alone

They need the database and nothing else. `app.rs` lists each with `part!(name, its register function)`, sorted by path; the file itself keeps one
function, `register(builder, pool)`.

| Row | Its commands |
|---|---|
| `hooks` | `notify.link_code` |
| `plans` | `plans.save`, `plans.refund` |
| `translations_view` | `translation.set`, `translation.delete` |
| `supervise` | `job.pause`, `job.list`, `job.stop` |
| `colleagues` | `colleagues.end_turns`; the roles are still made at start, as before, by a call of its own |

## The others

| Row | Way | What stands in front |
|---|---|---|
| `content_plan` | whole into the `content` module | whether the site has a bot: the sdk has no way to ask. The site's time zone: the same |
| `pay` | built-in part | by itself and last; it does more at start than register |
| `live`, `entitlements` | the kernel registers its own four commands | F: yes, see below |
| `brief`, `proactive`, `work_rules` | wait | setting values come with piece 3, running another command with piece 5b, the inbox and proposals with the row Agent and brief |

`work_rules` is not the case of `content_plan`: it reads the records of `leads` and the bookings, which the `work` module may not (ADR 0022).
F: no code now. It leaves with the row Tasks, after pieces 3 and 5b and the row Booking: `leads` and `appointments` say "this waits for a
person", the kernel gathers, `work` makes the task. The settings key stays `task_rules`.

`pay` goes by itself and last, because it is money.

**`live` and `entitlements`, looked at before the code.** `Purchase`, `Grant` and `Expire` need the concrete `Gate`: its pool, its clock, its
offers. `build_gated` sees only the trait, which has none of the three, and `SettingsStore` is made after it from the registry `build_gated`
fills. Registering them inside `build_gated` would change its shape twice. The kernel has another habit for this: `Staff`, `Changesets` and
`Proposals` each have a `register_commands` of their own. The budget sentence: *one such method on `Gate` and one on `SettingsStore`, both
outside the sdk; `build_gated` stays as it is.* The two files of the server lose theirs.
