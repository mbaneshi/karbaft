# The kernel's closed list

The founder said yes to this list, in this order, on 31 December 2026 at 07:18 (Tehran), as 5 reports it.
From that day a new public name for modules needs a place here or the founder's yes. Mending a fault is always
open. A number of lines is no limit (the founder's word to F, the same morning). Names are proposals until built.
Added later with the founder's yes, typed to F the same morning: `published`, `site().version`, `actor.customer()`, `NamedRead.of::<T>()` and, later that day, `db.caller(ctx)`.

## 1. When it is closed

1. A new module is added without touching a file outside its folder, but for one line in the build's list. A test
   holds this.
2. A module is given no connection that writes. The compiler holds this, by a crate `karb-sdk`.
3. The SDK has a version. A new name comes only when, without it, one of four guarantees is lost (transaction,
   ledger, rights, complete export and deletion), and with the founder's yes.

## 2. The order

No row is promised until somebody has read its code whole.

| | What | State |
|---|---|---|
| under way | Tasks, Search engines | their cuts are written |
| 1 | MCP and keys, after train B | code read by F; its maker checks the six needs below first |
| beside 1 | Change of shape, a maker of its own | the founder sees the design before it is built |
| 2 | Control room | to be read whole first |
| 3 | Booking | with the public side: its block is drawn inside a page |
| then | the other rows | each after such a reading |

## 3. The doors

| Door | For | When |
|---|---|---|
| `Who::Key` (the module knows the key, the kernel brings the person with today's rights), `req.header(name)`, and the bytes as they came: `Takes::Bytes(limit)`, `req.bytes()` | MCP, Control room, Agent | 1 |
| The agent's door, on an address and in a command (`db.agent()`): `offered`, `submit`, `state`, `waiting`, with the cap on what waits and its lock inside | MCP, Agent, Tasks | 1 |
| `req.write(operation)`, on a `Who::Key` address that is no GET: a transaction whose commit passes only when every change in it is in the module's `.unlogged` tables. The `Db` that `key()` is handed writes under the same rule | MCP | 1 |
| `req.now()`; `req.agent()`'s `digest` and `state` (a proposal of this key, no other); `KeyHolder`'s `commands`, `also`, `share` | MCP | 1 |
| `Refuse::Said { status, code, text }` | MCP, Sign-in, Files, Dashboard | 1 |
| Side table: `set_rows`, `Find::empty`, and `.unlogged("why")` for a table whose writes need no event | MCP | 1 |
| `db.agent().published(type)`: has this type a public rule; so a key is refused, as it is made, for a read it could never make | MCP | 1 |
| `ctx.actor.customer()`: the signed-in customer who acts, by opaque id | Tickets, every module a customer writes to | "who", step 1 |
| `db.caller(ctx)`: the same `Db`, knowing who asks. For a type with `CUSTOMER`: a signed-in customer reads and writes only their own rows, and a plain `Db` is refused | Tickets, every module with a customer's records | "who", step 3 |
| `site().version`: the build's version, which MCP says when an agent connects | MCP | 1 |
| No new name: a POST runs to its end though the caller hangs up; `Answer::Data` with 202 and nothing in it has no body; a module that is off still says `module.disabled` on MCP's addresses | MCP | 1 |
| `db.sms().send_now(phone, text, code)`, never stored; `code` is optional | Control room, Booking, Sign-in, Members | 2 |
| `Answer::Page { status, .. }`, `Answer::Go("/path")` | Booking, Members, Files, Wallet | 3 |
| A page's form runs a named command: `runs()` (a visitor with a right, private, no intake; a send only where the page answers 200), and the page is drawn again with what was typed | Booking, Members | 3 |
| `site()`: `name`, `address`, `sample`, `languages` | eight rows | with the first that needs it |
| `req.lang()`, `req.t(key)` | five rows | 3 |
| `req.may(right)`, `Who::Staff` | Notices, Dashboard, Files, Members | with its row |
| `Answer::Text` with a tag and how long it may be kept | Search engines, Page builder, Dashboard | with its row |
| `req.member()` on a page for everybody; `Answer::SignedIn`, `Answer::SignedOut` | Members, Files, Sign-in | with its row |
| `req.after(work)`, in memory only | Sign-in, Files, Agent | with its row |
| Named reads owned by the kernel, in one file, a closed list; each says whether a module may ask it or a screen may show it, never both by default; `modules.ask(name, ..)` for the host | Dashboard, Sign-in, Agent, Notices, Wallet, Members | with its row |
| `m.step(name, run)` with `tx.run(ctx, name, input)`: a piece of another module's work inside this transaction, which its owner opened for it as a step and this module's manifest names under `runs`; the owner's code writes the owner's tables, nobody else does; it runs though the owner is switched off, unless the step says otherwise, and `None` means the owner is not in this build | Booking, Channels, Leads (all ask CRM) | after CRM's own writes |
| `read.inbox(..)`, by the address's request or a command's ctx | Notices, Agent | with its row |
| `Who::Staff`: anyone of the staff who is signed in, where each part's right is checked by the kernel further in; its addresses are named in a test | Notices | with its row |
| `NamedRead.mine(label, right)`: a screen that shows a person their own rows only; no module may ask it. Its load says whose by `read.me()` (the person's id and the time), and one that never asked is an error | MCP, a person's own account | with MCP's page |
| `NamedRead.of::<T>()`: a part's fields and how each is shown, taken from a Rust type | dashboard pages that show sums and counts | with the first page |
| `m.view(ViewDecl)` | Dashboard, Visitor numbers | with its row |
| `db.files()`: `keep`, `read` with a cap, `take_back`; the site's own files, the right to files checked by the kernel | Studio, Packs, Agent | now: Studio's turn |
| `Who::MaybeMember(right)`: anyone may call; a customer who is signed in is known and acts with the right, anyone else is known as nobody and runs no command; its answers are never kept | Members and plans, Booking, Shop | with its row |
| `PROGRAM_FIELDS` on a record type: fields the program fills; the kernel's own create, update and intake refuse another value. `Entity::fill(hook, ctx, data)`, with `hook.before()`: fills them before the row is written, so the row's version and event hold them | Shop, Charges, Control room, CRM | with those rows |
| `hook.set::<T>(id, fields)`: some fields of another record of the same module, only those checked, with a version and an event; it runs no hook, and its callers are named in a test | CRM, Shop | with those rows |
| `CommandError::row_fault() -> Option<String>`: the reason, safe for a log, when the error is about what one row holds; `None` for every other, which stops the pass | every module with a timed job that walks rows | with Booking's pass |
| `req.person()`: the member of staff who calls, or the one behind the key, as a command's ctx already names them; an error for a visitor and a customer. Under a key its callers are named in a test | Agent | with its row |
| `tx.settings::<G>()`: the module's own settings group, inside its write; `db.check_settings::<G>(value)`: a draft of it, checked as the settings API would | Page builder | with its row |
| `Answer::Picture { kind, bytes, tag }` (png, jpeg, webp), `req.holds(tag)` and `Answer::Held(tag)`: a tag known before the picture is made | Studio | with its row |

Decided before and still to land where they have not: GET, POST, PUT and DELETE addresses, limits, `m.settings`,
side tables, named reads and `.screen(..)`, files, the signed-in customer, `fill` and `then` of a form, `put_row`,
`Customer`, other types in a hook, `Entity::deleted` with a `RecordHook`, `at` and `cancel_key` on a `RecordHook`
(the module's name from the kernel), `tx.hook(ctx, type)`: the same handle inside a `Tx`, `add_rows` on a `RecordHook` (many side rows in one statement, answered by their number), `hook.before()` (the record before an update; nothing for a creation or a deletion), `hook.command()`, `append` (a side table whose key the database counts) on a `Tx` and a `RecordHook`, `read.proposed(command)`, `EFFECT` and `OnceBy`, `tx.run` and `Tx::ask`.

Big parts, not doors, each with a design of its own: change of shape, then "who", then authority; claim.

## 4. Refused, and the way without

| Wish | Instead |
|---|---|
| One limit that several rows count on | the kernel counts codes beside the codes |
| `m.config` | the host hands it over when it builds the module |
| `m.tool` | a command line belongs to the host's program, which may see `karb-core`; so may Packs |
| `m.paid` | with the payment package, not now |
| `tx.note` | `tx.audit` is there |
| A refusal with members of its own (`unfinished`, `charged_rial`); a `Who::Key` address that answers `/errors/<code>` or runs a whole turn | the assistant's outer door stays with the server: `api/agent.rs`, `api/bot.rs`. No guarantee is lost by that, and nobody else asks. Looked at again when a second program asks for the same |
| What one row alone wishes | the replacements in kernel-closing-list-1.md and -2.md |

## 5. What stays in the kernel

Sign-in, staff and codes, and the customer's account with its sessions: part 1, "who", without any web code. Their
pages and addresses leave. `admin.rs` and `daftar.rs` stay with the server, by name. So do the assistant's three outer
doors, `POST /agent/chat`, `/bot/chat` and `/bot/links/redeem`.

The versions of a document (`core/document`) and the declared public reads (`site/source.rs`, `site/action.rs`) stay too: the
first is written in the save of any record or settings group that keeps versions, the second is what modules declare.
Neither is the page builder's; F's reading, for the founder's list.

## 6. Two rules

- **Tables a kernel migration made.** A table goes with its meaning; the migration is history and is not touched.
  `users`, `sessions`, `end_user*` stay. `visit_*`, `plan*`, `storage_*`, `translation` go with their shared
  programs, which write those named tables with their own SQL, in one folder, counted. Only shared programs, only
  these old tables. No stored byte changes.
- **A journal, the third kind.** The engine's own tables (`engine_*`, `bot_turn`) are neither records nor side tables:
  their rows hold what people typed. One program writes them, with its own SQL in one folder, counted, by name; every
  table with words says how long they stay; nobody else reads them by SQL; what a person can undo or must see later goes
  through a command and has its event. No module gets this kind. `agent_message` and `proposal` are the kernel's.
- **One program and another.** No function is called across. Data by named read, work by command, pure reckoning in
  a library under the kernel; a finished page never: give `Answer::Page`, the frame draws itself.

- **A row whose work is to say no.** One odd row does not stop the others, except where the row may forbid the act itself (a contact's "do not contact"): there "cannot be read" means no, and everything it could reach waits. The owner is told once, with the row's id and date, and can remove it.
- **`const GOES_WITH: &[&str]`** on a record type: reference fields whose target takes this record along when it is deleted, erased or swept, each by `delete_in` with its own event, in the same transaction, a switched-off module's too. A circle stops the start. At most 80 lines.
- **A stored text nobody can read** (no JSON, or no object) may be deleted, and written over by a person's FULL update with its version: checked as a new record is, the event is `updated` with an empty `before`, and `hook.before()` gives `{}`, never "nothing", so nothing takes it for a creation. No partial change, no agent, no job.
- **A clean-up of personal data that leaves a row out** tells the owner so in the morning message, by number and link, until it is put right. It never writes unchecked.
- **Settled by the founder, 31 December 2026:** the versions of a document and the inbox with its notices stay in the kernel; `m.step` is the twenty-first way to register, and the list of ways is closed again after it.
- **`Address::begun()`**: this page is a step of something its visitor has begun. It opens while the module is off when its data says so, is no visit, and does not wait for the owner to fill the module. By default a page that `runs` a command. Never told from a word in the address. **`site.block`** (is this block on that published page: its id alone) and **`req.lang()`** (the second language asked for, else `None`): yes.
- **Files and pictures:** `db.files()` (`keep`, `take_back`, `picture`, of the site's `media` only, never inside a `Tx`), `Request::picture`, `Site::logo` (its id), `kernel.packs`. K1 for a command that keeps files, by name: after a failure no new file is `ready`, the only row left is marked `deleted`, no other table has changed.
- **`Reads::ask_as_host(read, name, narrow)`**, and `ModuleRegistry::ask` over it (one function, not two): a named read asked by the host's own tools (the export of a home), of a module that is built, switched on or off. Where the module is not built, what another build wrote stands as it is.
- **Indexes of a record's table** are made at the start: `updated_at`, `(created_at, id)`, each reference. A list with another condition does not go by creation.
- **Numbers of lines in this list are no limits** (the founder, 31 December 2026): they were guesses of size. What holds is the shape, the names and the closed lists.
- **The dashboard shell's doors:** `req.screen(name, where)` and `req.screens()` (a module's dashboard read: the name, the module on or open to read, the person's right and the filters are judged in the kernel). The kernel itself puts the modules' screens into the views' registry. **The owner's first steps** need no new way to register: `Readiness::owner_steps(ctx)`; `OwnerStep` gains a text `href`, `places` and an order. What a trade asks of its owner is the pack's data.
- **The `site`, `chrome` and `phone` settings are the pages' own** (stored names unchanged). The kernel keeps one field of them, the site's name (`site_facts`); `translation.rs`, until it goes with the pages, asks the settings registry for a group's default and schema by name. **`pages.frame`**, asked by `karb-public` alone: the name, tagline, pictures, chrome, menu, privacy link and, only while it is on, the phone bar with its number.
- **`Commands::may_apply(ctx, name)`**, for the server alone, never in the sdk: whether this caller may apply a command's effect on its own transaction. It hands out no command and refuses one that asks a person.
- **`Customer::WithParent { gives }`**, with the tickets: a record under a customer's own record. The kernel narrows it by its parent, in reads and writes. A child of a customer's record that does not say it is nothing to a customer, and is never exported.
- **`Who::Machine`**, with the control room's check-in: a machine that signs its call. The module checks the signature on the headers and the bytes; it runs no command and writes only its own unlogged tables. Every refusal is the kernel's bare 401, a store's failure a bare 503; the reason goes to the log alone.
- **What only the host knows** (a config section, a transport, a signer) is handed to a module when it is built (`Fleet::new(Option<Room>)`), never by a global. A module keeps no task of its own: a job, a subscription, a job once.
- **`[roles]` in a module's manifest**: what the ready roles (`secretary`, `writer`, `orders`, no other name) may do with this module. Only rights of the module's own commands and records; anything else stops the start. The three roles of the full build stand in a list a test holds.
- **The booking page's shapes:** a limit's use taken before the command and given back unless the code was wrong (`Request::limit`, no name of its own); a page may be a POST with a form for a visitor with a right, private and begun; `Request::switched_off()`; `NamedRead::for_the_program()` (a module that names it in `asks` stops the start); `Refuse::InPage`; the kernel's own limit `kernel.codes_by_phone`. **A catalogue block may name a module's named read** (`BlockData::asks`: the read, the words of the page's address and the props it is narrowed by); no way to register is added, and such a page is never kept. A one-time code never leaves the command that made it: it sends it itself, after its commit.
- **`ModuleRegistry::ask`** is the host's question to a module by name. A read that gives a person's number is the host's alone: a module that names it in `asks` stops the start.
- **A sentence is a text, one shape everywhere** (dashboard, server words, screen documents, a site's own replacements): places as `{name}`; a count as an object `none / one / two / few / many / other`, chosen by `n` alone; an address that never changes. **`x-month`**: a text field that holds a Jalali month, `YYYY-MM`.
- **`read.source` is taken back:** `/v1/sources` stays in the server until it goes with the page builder. No line enters the kernel to empty the server.
- **`site.menu`** (beside `site.addresses`, for `karb-public` alone, until the pages leave the kernel): the published pages' slug and title, oldest first, without the home page and the privacy notice, in one language; and whether the privacy notice and any post are published. `pages.frame` gives the owner's own menu, not this one.
- **`chat_history::append`** (the one writer of `agent_message`, inside the caller's write transaction; it leaves with the table) and **`Proposals::forget_decided`** (never a pending one). For the engine; not in the sdk.
- **`core/ready_roles.rs`** stays: the check of `[roles]` at the start (one of three names, a module's own rights only). **`server/sample_site.rs`** stays with the server: the gate before every route is handed to no module.
- **`m.follow_ups` is taken back** (it would be a twenty-second way to register). Each module gives a named read `for_the_program` of its cases that wait for an answer; the filer keeps a table of the rules: the read, the command, an optional `claim` of the same module.
- **Files, no new name:** a signed address is `Answer::Leave` (with `keep`, and never a referrer); staff and customers have an address each, and the host leads a call to the right one; `POST /small` stays with the host. `karb-files` names the wallet as the one exception, until the day of the first real payment.
- **`req.screen` reads from the request's own read-only pool, and `karb-views` alone calls it** (named in a test). **The data dashboard takes no new door:** `req.person()` and `Actor::can` say who; the host hands `karb-daftar` the modules and the pool when the part is built.
- **Old addresses, one rule:** a public GET or HEAD outside `/v1` (`Who::Anyone`) that ends in 404 asks the owner's list of old addresses first, the module on or off; never an address of a customer, staff, a key, a visitor with a right or a token. The host does it in one place.
- **A step of something begun takes no name from the owner's pages**, unless it stands at that very word (`Declared::takes`). **Who may read is asked in `Reads::screen` itself**, `people_only` like `mine`, never in each door.
- **"Send again" asks each module by a named read `<module>.ask_again`** (`for_the_program`, on or off; an error refuses), under the write lock; no static in the kernel and no new way to register. A module that queues messages has one or stands in a list with its reason.
- **More messaging services, when their turn comes:** no new way to register and no sdk name. The channels module receives by a command of its own (`channels.receive`, jobs only) that the host's handler runs; the outbox picks a messenger by the channel's word, never by failover to another service. On a site of the Iran lane such a service is an extra and goes only through our own relay: switched on when its settings name our address, refused otherwise.
- **`Tx::forget`**, beside `update`: the write that empties a person's fields in a row that has to stay. It keeps nothing this version does not know and drops the row's earlier versions; its callers are named in a test.
- **Whom a card's command would message:** each module of such a card has one named read, `<module>.addressee` (`leads`, `appointments`, `crm`): one row by its id, the mobile and the date, for the program alone. `Proposals::had` and `Proposals::last_decided` answer yes/no and the last decision, outside the sdk.
- **`karb-site`** (`crates/site`): what the site has stored, its pages, posts, pieces, translations and the proposed changes to them. A library beside `karb-plans`, not a shared program: it may name a short list of kernel functions outside the sdk, held by a test, and the list only gets shorter. The module id and the tables stay `site`.
- **`asks` of a `view-action` is a closed list of two: `upload` and `new`.** The head's button asks the piece below it, and the piece opens its own window; it answers `busy` or `not now` with a sentence. It carries no command and no right of its own: the button wears `may`. A third word is asked for here first.
- **`view-head` has `lessons`: the ids of the lessons that explain this page.** The dashboard already knows a lesson's address and words and draws the links (`LessonLinks`); the document names only what helps here. No `framed` look on `view-action`: a look says how loud a button is, not what it is for.
- **`asked::Asked` is `karb-files`' tenth counted name of the kernel**, for its eight addresses that write: who calls, and the site's clock and ids. For that crate alone, held by name in `sdk_boundary.rs`; never in the sdk. No commands in their place: a file's start, part and end are no thing an assistant may run.
- **`CHANGES` on a record type, with `Change`, and `<type>.settle`** for a row that holds both shapes. `settle` is a person's alone (`Caller::Person`), asks the type's `read` beside its `write`, and never picks a side by itself. The first real type with `CHANGES` is asked for here, and by the founder.
