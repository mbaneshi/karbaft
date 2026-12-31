# How a module reads another one's data

A page for F, no code. Asked for by 5 as the first of the shared contracts between modules. Read on dev 52a085423. Lines marked *est.* are
estimates; the others are counted.

**In one paragraph.** The form exists: `NamedRead`, tried in #1474 for the dashboard's lists. It needs three things to serve modules too: an
answer made by a function when one table is not enough, a list of the fields it gives out, and a second door with another question at it. A
person at the dashboard is asked for *their right*. A module is asked whether *it said it would read this*. One form, two doors.

## What is there today

Ten lines of the server read a module's data past its owner:

| Where | What it reads | How |
|---|---|---|
| `server/proactive.rs:511`, `server/api/brief.rs:252`, `server/work_rules.rs:105`, `:125` | `leads_lead` | own SQL |
| `server/work_rules.rs:104`, `:129`, `:171` | `work_work_task` | own SQL, twice joined with `leads_lead` |
| `server/home_links.rs:113`, `:114` | `shop_shop_product`, `shop_shop_category` | own SQL, a join |
| `server/readiness.rs:123` | `licenses_license` | own SQL |

Beside them are the ties by crate: `leads`, `appointments` and `channels` depend on the crate `crm`, `journeys` on `licenses`. No SQL
crosses there, but the build cannot leave the other one out. Two details differ from what we said in the messages:

- `journeys` does say it: `reads = ["licenses"]`. The others do not.
- That line cannot simply be added to them. `reads` means "my *public pages* show its rows", and `shows()` then hides those pages while the
  other module is locked. With `reads = ["crm"]` in `leads`, a lapsed `crm` would take the lead form off the site.

And one thing nobody declared: the job `proactive.scan` holds `lead:write` and `lead:system`, not `lead:read`, and reads every open lead with
its phone number. The SQL goes round the right.

## What already carries a part of it

| Piece | Carries | Lacks for this |
|---|---|---|
| `NamedRead` (#1474, draft) | name, label, record, conditions, what may narrow it; boot checks; answers under the person's right | a join; chosen fields; a caller that is a module |
| `SourceDecl` (public pages) | name, **fields**, filters, `read: fn(&mut Read, …)` | anybody but a visitor |
| `ReadDecl` (`view.rs`) | a name for a route, for the dashboard | it reads nothing itself, and gives its right "in words" |
| `Records`, `Find` | one table without SQL | only the module's own, on purpose |
| `WaitingCounts`, `Readiness` | "how many wait", "what is missing": the owner answers, the kernel gathers | rows; a question with an argument |
| a `Command` with `reads()` | name, right, callers, input, refusal while off | see below |

Three of these are already one namespace: a public source, a dashboard read and a named read may not share a name.

`WaitingCounts` and `Readiness` stay the better answer wherever the question is really "what waits" or "what is missing". Of the ten lines,
`readiness.rs:123` belongs to `Readiness`, and the five in `work_rules.rs` leave with the row Tasks, as F decided. **So
three places (four lines) need a read. The form is for those three and for the crates' ties, not for ten.**

**Why not a command.** It costs no kernel line, so it has to lose for a reason. A command asks for the right of whoever started it: a
visitor opens a page of `journeys`, the page shows licences, and a visitor has no right on `licenses`. A command also opens its own
connection, so it does not see what the caller's open transaction has just written. A read that a person or the assistant wants stays a command.

## The form

The shape is `mcp`'s, `named-read-shape.md` on its branch; my answer to it is [`named-read.md`](named-read.md). A read has **parts**, each a
value or rows; `gives` lists the fields of one part of rows that another module gets; a function, `load`, makes the answer.

- **Name.** `<module>.<name>`, checked at start. Permanent, as every stored name (ADR 0022): a screen's document holds it.
- **What leaves the module** is what `gives` lists, nothing else.
- **Version: none** (F: yes). All modules of a program are built together, so a number could only ever be compared with itself. A field may be
  added. One that goes, or means something else, is a new name. The start refuses an asker that needs a field that is not given.

### Two doors

| | A person's door | A module's door |
|---|---|---|
| Who | the dashboard, `GET /v1/reads/{name}` | `db.ask(…)`, and the same on an open `Read` or `Tx` |
| Asked at the door | the person's `<record>:read` | the module's own line `asks = ["leads.unanswered"]` in its manifest |
| Checked | at each request | at start: every asked name is known or its module is absent |
| A visitor | never | does not come into it: the module asks, and answers for what it shows |

5's rule "the asker's own rights" holds at the first door only. At the second it would refuse the licences to the visitor's page. What
replaces it is a line anybody can read in the manifest, and the list of fields.

For a job I would keep both: it has a list of rights already, so `proactive.scan` gets `lead:read`. **That adds a right to a job. It says
what is true today.**

A row of the server that is a built-in part gets its `Db` from the same `ModuleBuilder`, so it asks through the same door and says `asks` in
its manifest. The server needs no way of its own.

### When the other module is not there

`ask` answers `Option`: `None` is "nobody to ask", `Some([])` is "asked, and there is none". An asker must not take one for the other.

| | Person's door | Module's door |
|---|---|---|
| not in this build | unknown name | `None` |
| switched off by the owner | as `/v1/entities` | `None` |
| period ended, rows still the owner's | open to read | `None` |
| name misspelt, or a field not given | unknown name | the start stops, when the owner is in the build |

The last line has a hole: with the owner absent, a misspelt name looks like an absent module. The full build has every module, so its start
catches it, and that build is tested on every change.

## Two of the cases

### 1. The unanswered requests (`proactive.rs`): fits

Before: SQL on `leads_lead`, `status` read out of JSON, every row's whole `data` parsed for one phone number, and `is_enabled("leads")` asked
by hand 100 lines further down.

After:

```rust
let Some(answer) = self.db.ask("leads.unanswered").await? else {
    return Ok(());                      // nobody to ask: `leads` is off or not in this build
};
for r in answer.rows("leads") { let (id, phone, created) = (&r["id"], &r["phone"], &r["created_at"]); … }
```

`leads` owns what "unanswered" means. Today it is written three times: here, and twice in `work_rules.rs`. **One difference to settle:** the
SQL counts a lead without a `status` as new, `eq` does not. Either `leads` answers by a function, or old rows without the field are looked
for first. `api/brief.rs:252` uses the same read, narrowed to one `id`, unless a lead that was answered meanwhile must still be found; then it
needs a name of its own.

### 2. The product addresses (`home_links.rs`): shows the limit

Before: a join of two tables of the shop, and the rule "shown when it is published and its category is". The public page has that rule too.

After: `shop.addresses`, and the rule stands once, in the shop. But the file says on purpose:

> Read from the tables themselves: a build without the shop still knows which product addresses another build left unpublished.

With a named read that knowledge is lost: no shop in the build, no answer. The export would then no longer know that `/products/x` is hidden,
and an SEO row or a redirect to it could leave with the home files. With `None` told apart from an empty list the export can do the safe
thing: **a `/products/…` address is judged hidden while there is nobody to ask.** That changes behaviour in that one build, to the cautious
side. If F does not want it, this place keeps its SQL and stays counted.

## Two cases from the outside review (#1513)

**The owner renames a table or a field: who has to change?** With the form, nobody but the owner: the read keeps its name and its fields, and
the owner fills the old field from the new one, in a function (`load`). The name carries no version, for the reason above; a field that goes, or means something else, is a new read beside
the old one, and the start stops an asker that still needs a field no longer given. Today every reader with SQL of its own has to change, and
nothing says so at build time. A renamed *table* at least fails when the query runs. A renamed *field* does not: `json_extract` answers
`NULL`. If `leads` renamed `status`, both readers would take
`COALESCE(NULL, 'new')` and see every lead as new. In `proactive.rs` that costs only work: `leads` looks again itself when a follow-up is
claimed, and refuses an answered one. In `work_rules.rs:126` nobody looks again: the staff would get a "call them" task for requests answered
long ago. *(Measured since: `docs/architecture/borrowed-names.md`. An earlier version of this page said the follow-up itself would go wrong; it
would not.)* This is the strongest single reason for the form. Two things it does not take off the owner: rows already stored keep the old
key and must be rewritten or read both ways, and a rename still changes the record's own public shape (`/v1/entities`, its commands, a
pack's seed rows), which `shapes.txt` guards.

**Somebody links an invoice to a ticket without the right to see its total.** Linking asks for no right on the invoice today: `x-ref` checks
on saving that the row exists, nothing more, and the list shows its title only to who holds `<type>:read`; others see that there is a link,
not to what. That is right and stays. The right on *content* is checked in three places. *A screen*: at the route, as the signed-in person,
`invoice:read` (`ReadDecl` only repeats that in words; the route does it). *A module*: at start, by its line in `asks`, and the owner's
`gives` is the limit: billing offers `billing.invoice_label` with number and state, the total is not among them, so tickets cannot show it to
anybody, by mistake or otherwise. *The agent*: at each call, with the person's rights less what an agent never gets, and then only fields
marked `x-agent`; a named read gives it nothing beyond that until somebody decides so. **Nobody needs a broader role:** who works on the
ticket sees number and state because the ticket's screen shows them under `ticket:read`; asking for `billing.invoice_label` directly at the
person's door still needs `invoice:read`. The price has to be said: by listing number and state, the owner of the invoices agrees that
*every* asking module may show them to its own readers. That is a decision of the owner in code, seen in review, not one a site can take back
in a role. Where that is too much, the field must not be listed.

One limit found here: a link by `x-ref` ties the two modules in the build. The start refuses a reference to a record type nobody declares.
One such link crosses today, `fleet` to `crm_business`, and `fleet` does not start without `crm`; its manifest does not say so. "Invoice on a
ticket" in a build that may lack either needs an answer to that before any read. It is not in this page's budget.

## What it costs

| | Kernel lines | In the circle |
|---|---|---|
| `Records` and `Find` | in dev already | |
| #1474 as it stands (form, start checks, pages with search, person's door) | +224 | +17 |
| a function as answer, `gives` | +30 *est.* | 0 *est.* |
| `asks` in the manifest, `ask` on `Db`, `Read`, `Tx`, the check at start | +60 *est.* | +20 *est.* |
| **together** | **about +315** | **about +37** |

No number may rise without a reason written beside it, so this is a budget to agree on, not a detail. It can be halved: the module's door does
not need the pages and the search of #1474 (about 100 lines). New names in the sdk: `NamedRead`. New ways to declare: `m.read`, and `asks` in
the manifest.

What goes: three places of SQL in the server, and later the three reads `channels` makes of `crm` (`contact_name`, `contact_flags`,
`contact_stopped`). The rest of the ties to `crm` is **not** reading: `send_sms` and `send_bale` queue a message on the caller's transaction. So this page
does not free `leads` or `appointments` from the crate `crm`. Whoever expects that will be disappointed.

## Not in it

- **Many at once.** `narrow_by` takes one value. A list of 50 messages with their contacts' names would ask 50 times. SQLite makes that cheap,
  but nobody has measured it here. First measure with `channels`, then decide on "several ids".
- **Joins between two owners.** They become two questions. `work_rules.rs` is the only one, and it leaves anyway.
- **Counts for somebody without the right.** #1513 asks for it. At the person's door a count needs the same right as the rows.
- **Merging `SourceDecl` and `ReadDecl` into it.** Both could become this form with another door ("visitor"). Worth it only once the form has
  held for a while.

Two ways I looked at and leave: a database view for each read (its name would be storage, and a switched-off module would still answer), and
a copy kept by events (a second place with phone numbers, and late).

## Order

1. F reads this page. The founder sees the names.
2. `leads.unanswered` with the module's door only, used by `proactive.rs`: the smallest thing that shows whether it holds.
3. `shop.addresses`: the function as an answer, and `None`.
4. The person's door and the lists of #1474, on the same form.
5. `crm`: the three reads, with the measurement for lists.

## F's answers (30 December)

1. Two doors, `asks` at the second: **yes**, if one test lists every `asks` line and its fields, personal ones apart.
2. No version, a new name instead: **yes**.
3. The product addresses in a build without the shop: **hidden**, and the export writes a line saying what it left out for this reason.
4. The budget: **the module's door first**, at most 150 kernel lines, circle 20, one sdk name (`NamedRead`). First user `proactive.rs`. After
   `mcp`'s second merge.
5. `lead:read` for `proactive.scan`: **yes**.
6. Undeclared ties: a test with a short list, not `reads` in the manifests. Built: `claude/undeclared-ties`.
