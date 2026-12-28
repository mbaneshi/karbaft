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

The server names the parts in one place, `build_parts` in `app.rs`. Older callers and about a hundred test files still give `site` among the
modules; it is taken once. When they no longer do, the three lines that take it out go too.

## Gone: `inbound_work.rs`

One command, `inbound.process`: no money, no sign-in, no records. It is a built-in part named `inbound`, the name its job already had. The
list of commands is the same to the byte before and after in the four builds (163, 281, 292 and 354 commands).

## The others

| Row | Way | What stands in front |
|---|---|---|
| `content_plan` | whole into the `content` module | whether the site has a bot: the sdk has no way to ask. The site's time zone: the same |
| `hooks`, `plans`, `translations_view`, `supervise`, `colleagues`, `pay` | built-in part | nothing. `colleagues` and `pay` do more at start than register |
| `live`, `entitlements` | the kernel registers its own four commands | see below |
| `brief`, `proactive`, `work_rules` | wait | setting values come with piece 3, running another command with piece 5b, the inbox and proposals with the row Agent and brief |

`work_rules` is not the case of `content_plan`: it reads the records of `leads` and the bookings, which the `work` module may not (ADR 0022).
Its settings and its tie to the finished commands are the smaller part; that reading is what keeps it in the server.

**`live` and `entitlements`, looked at before the code.** `Purchase`, `Grant` and `Expire` need the concrete `Gate`: its pool, its clock, its
offers. `build_gated` sees only the trait, which has none of the three, and `SettingsStore` is made after it from the registry `build_gated`
fills. Registering them inside `build_gated` would change its shape twice. The kernel has another habit for this: `Staff`, `Changesets` and
`Proposals` each have a `register_commands` of their own. The budget sentence: *one such method on `Gate` and one on `SettingsStore`, both
outside the sdk; `build_gated` stays as it is.* The two files of the server lose theirs.
