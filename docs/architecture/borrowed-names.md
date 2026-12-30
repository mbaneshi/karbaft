# Names one owner borrows from another, and what a rename would do

Asked for by 5 beside the page on [reads between modules](reads-between-modules.md): every place that names a table, field, value, command or
answer of another module in plain text, and whether anybody would notice if the owner renamed it. Measured on v0.18.53, not judged by eye.

**104 places. 82 are red when only that place is left behind. 22 are silent**, three of them because no test ever gets there.

## How it was measured

Every place got a switch that turns its name into one that does not exist, as if the owner had renamed it and the reader had not followed. One
program holds all switches and writes down which test programs reach which place. Then each place was broken alone and every test program that
reaches it was run, 203 programs of the server with `mcp`, `charges`, `content` and `channels`. Without a break all are green.

**Two different questions.** The *owner* is stopped today: `names_list` is red when a type, command, right, stored field or input goes, for
every name here except the answers of commands. But it speaks to the owner ("the release a site goes back to cannot read this") and names no
reader. Once the owner has written the new name into the list, the 22 below stay green and wrong.

All 104 are in the server. Of the modules only `fleet` names another one's data in plain text, its link to `crm_business`, and without that
type the server does not start; the others call functions of the other's crate, and there a rename does
not compile.

## The silent ones

| # | Where | Borrowed | What would happen |
|---|---|---|---|
| 1 | `work_rules.rs:126` | `lead.status` | **every request of the last seven days gets a "call them" task, answered ones too** |
| 2 | `proactive.rs:348` | `booking.mobile` | **every booking counts as the same number: only one of tomorrow's bookings gets a card, the others none** |
| 3 | `home_links.rs:112` | `shop_category.published` | **addresses of products in an unpublished category count as shown; SEO rows and redirects to them leave with the home files** |
| 4 | `home_links.rs:114` | `shop_product.category` | the same as 3 |
| 5 | `home_links.rs:111` | `shop_product.published` | every product counts as hidden: rows about shown ones stay home |
| 6–9 | `proactive.rs:481`, `:482`, `:485` twice | command `lead.followup.send`, its input `id` | a request that already had a drafted follow-up may get a second card |
| 10 | `api/brief.rs:264` | input `booking` of `appointment.approve_and_tell` | the card shows no number and no day. **No test gets there** |
| 11, 12 | `api/fleet.rs:146` | table `fleet_fleet_site_request`, `host_id` | the domain check answers with an error, or "not found". **No test gets there** |
| 13, 14 | `work_rules.rs:123`, `:124` | command `lead.followup.send`, its input `id` | the task never says that a drafted message waits |
| 15 | `work_rules.rs:133` | `work_task.title` | the same as 13 |
| 16 | `booking.rs`, the cancel page | answer `day_label` | the page shows no day |
| 17 | `booking.rs`, the cancel page | answer `tracking_code` | the page shows no code |
| 18 | `proactive.rs:512` | `lead.status` | work for nothing: `leads` looks again when a follow-up is claimed, and refuses an answered one |
| 19, 20 | `work_rules.rs:130`, `:132` | `work_task.key`, `.state` | work for nothing: `work.ensure` is asked again at every pass and makes nothing twice |
| 21 | `work_rules.rs:90` | answer `changed` | the job's log says 0 |
| 22 | `booking.rs`, the ticket | `booking.status` | a held booking's ticket says "not found" in place of the code page |

What would happen was read in the code, not tried. One to four are the ones I would not leave open. A rename of `lead.status` as a whole would
still be noticed, by the neighbour `work_rules.rs:108`, which is held; whoever mends that line and does not look 18 lines further leaves 1 behind.

## The ones that are held

| Where | Places | Red in |
|---|---|---|
| `booking.rs`: booking rows and the answers of `find_slots`, `hold`, `cancel_by_link` | 27 | `booking_flow`, `booking_language`, `portuguese`, `page_snapshots` |
| `work_rules.rs`: closing tasks, tomorrow's bookings, tables | 16 | `work_rules` |
| `home_links.rs`: aliases, redirects, SEO, the products' table and `slug` | 13 | `home_export` |
| `home.rs`: the list of types, a redirect's internal `note`, `published` | 3 | `home_export` |
| `proactive.rs`: table, `new`, `phone`, `claimed`, `start_at` | 5 | `proactive`, `brief_api` |
| `api/brief.rs` | 4 | `brief_api` |
| `pack.rs`: types and `provider` in seed rows | 5 | `pack_vars`, `onboarding`, `booking_flow` |
| `action.rs`: order, request, lead | 3 | `shop_order_path`, `module_pages`, `forms` |
| demo link, licences in the setup list, key door, control room's event, ready roles, a deal's payment | 6 | one each |

A list of names was broken at one name, not at each: the ready roles hold some forty rights, the pack and home lists some forty types.

**Not measured:** `api/keyed.rs`, which works on two tables of `mcp` in SQL of its own (eight places); the dashboard, which reads
`data.status` and the like of many records in TypeScript; builds without modules; a value renamed inside a list of values.

## Proposal: one test over one list

`crates/server/tests/borrowed_names.txt`, one line per borrowed name:

```
record  lead.status                              crates/server/src/work_rules.rs
value   lead.status = new                        crates/server/src/proactive.rs
table   work_work_task                           crates/server/src/work_rules.rs
input   lead.followup.send.id                    crates/server/src/proactive.rs
```

The test starts the site once, as `names_list` does, and asks three things:

1. **Does the owner still have it?** Against the running program: the record's schema, its table, the values of a field, the command's input.
   If not, it is red and names the *reader*: "`lead.status` is gone, and `work_rules.rs` still reads it".
2. **Does the reader still say it?** The name stands in that file. If not, the line goes; so the list cannot rot.
3. **Is anything missing from the list?** Every `$.field` in a SQL text of the server that names a module's table must be there. So a new
   borrowed read is red until it is written down, which also counts them for the contract: each one that goes shortens the list.

It would hold **19 of the 22**. The three it cannot hold are 16, 17 and 21, fields of a command's *answer*: the program describes what a command
takes, not what it gives. For 16 and 17 one line each in the existing test of the cancel page does it; 21 I would leave.

Its limit: point 3 sees SQL. A read like `data["mobile"]` in Rust is on the list only if somebody writes it there. Number 2 is one of those.

About 120 lines of test and 45 of list, no line in the kernel or the server, no name. It goes when the contract is there: `asks` and `gives`
say the same, checked at start.

And three tests are missing whatever comes: a booking's card in the brief (10) and the domain check (11, 12) are reached by nothing at all.
