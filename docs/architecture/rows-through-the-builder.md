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
| `translations` (`karb_site::translation_view::register`) | `translation.set`, `translation.delete` |
| `supervise` | `job.pause`, `job.list`, `job.stop` |
| `colleagues` | `colleagues.end_turns`; the roles are still made at start, as before, by a call of its own |
| `pay` | `wallet.topup_request`, `payment.reconcile`, `wallet.hold.expire`, `wallet.hold.sweep`; by itself and last, because it is money. The payments are made before the modules now, from the same settings |

## Gone: what was the kernel's all along

`live.rs` and `entitlements.rs` registered four commands of the kernel, not their own: `settings.update`, and `entitlement.purchase`, `.grant`
and `.expire`. `SettingsStore` and `Gate` each register theirs now, with a `register_commands` as `Staff` and `Proposals` have, outside the
sdk. `build_gated` keeps its shape: it sees only the trait of the gate, and the settings store is made after it. `entitlements.rs` is gone.

## The others

Three files of the server still take `&mut Commands`:

| Row | Way | What stands in front |
|---|---|---|
| `content_plan` | whole into the `content` module | whether the site has a bot: the sdk has no way to ask. The site's time zone: the same |
| `brief`, `proactive` | wait | setting values come with piece 3, running another command with piece 5b, the inbox and proposals with the row Agent and brief |

## Gone: the task rules, `work_rules.rs`

They are the `work` module's now (`pass.rs`, the job `work.rules`). The plan written here before, that `leads` and `appointments` say "this waits
for a person" and the kernel gathers, is withdrawn. `work` asks by name (`leads.new_since`, `leads.one`, `appointments.unconfirmed`; see
[`named-read.md`](named-read.md)), and each answer is its owner's: whether a drafted follow-up waits is said by `leads`, which asks
`Read::proposed` about its own command. The pass takes one `Read`; each task is written on its own, under `work.ensure` or `work.close`. The
settings key stays `task_rules`.

With `work` off the job is refused and ends `skipped`, which counts as no failure.
