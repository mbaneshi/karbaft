# The named read: what each word means at both doors

Written by `modular`, who builds it now (F's order, step 4). It joins `mcp`'s shape (8a2778aaf) and the page on reads between modules
(`claude/reads-between-modules`). **`mcp` has not answered yet**; where we differed, the last column says what was taken.

| Word | At the module's door (now) | At the screen's door (later, on the same declaration) | Taken from |
|---|---|---|---|
| read | `licenses.one`, a name for good; a changed meaning is a new name | the same | both |
| part | one section of the answer, a **value** or **rows** | the same; a document names it | `mcp` |
| `gives` | the fields of the part before it that leave the module | not used: a person with the right sees what the part shows | `mcp`: apart from what a person sees |
| `narrow_by` | names a reader may narrow by, each to one plain value | the same | both |
| `load` | a function gets a `Read` with the **owner's** records and what was asked | the same function | `mcp`; the owner's records: `modular` |
| who may | the reader's manifest says `asks = ["licenses.one"]`; no person's right | a person's right, asked before `load` | F |
| owner off or not in the build | `None`; off by hand and named under `reads` too: it still answers, unless locked | not found, as every address | F |
| nothing found, no rows | the value is `null`; the rows are `[]` | the same | F |
| a given field `load` left out | an error; an optional one comes as `null`; one too many is cut | the same | F |
| `ask` inside a `load` | an error: two modules could ask each other for ever | the same | F |
| in an open write | not yet; `Tx::ask` comes with crm's `check_sms` | never | F |

The screen's door today is `ReadDecl`, a name for a route. It stays as it is until the lists of #1474 move. Its right, page, search and counts
come with that step, each as one more call on `NamedRead`; no signature here changes for it.

**Why a plain object to narrow by, and not `Find`** (5 wrote `db.ask(name, find)`): a `Find` also promises "less than", an order and a limit. A
function that makes its answer from three tables cannot keep that promise, and would have to refuse most of it.

**First user: `licenses` for `journeys`.** Of the five ties it is the only one made of reads alone, so the only one that falls by this: the crate
line goes, 11 to 10. The three to `crm` also queue messages through `crm`; reads would leave them standing. `reads = ["licenses"]` stays beside
`asks`: it closes the pages of journeys while licences are locked, which is a different thing.

What the start refuses: a read not named under its module, without a `load`, or giving nothing; an `asks` line whose owner is in the build and
has no such read; a module that asks itself. With the owner absent a misspelt name looks like an absent owner; the full build catches it.

## As built

- **Pages first.** `ModuleRegistry::read` hands a module's page a read that can ask; so does `Db::read` to its commands.
- **`journeys` stands alone.** Its crate line is gone (10 to 9), and a build can now have it without `licenses`: its pages then answer not
  found. It asks three reads: `licenses.one`, `licenses.finder` and `licenses.catalogue`.
- **Its own check "are the licences loaded" is gone too.** The words were those of `licenses`, letter for letter. The kernel now says it once:
  pages that show another module's rows (`reads`) lack what that module lacks. A sale is refused as before, and with the same sentence. It is
  asked while modules are off, so a named read could not have answered it.
- **What is given is listed** in `crates/core/tests/debt_guard.rs` (`NAMED_READS`), read from the source. A field about a person needs a second
  line there.
- **Lines:** 298 more in the kernel; F allowed 170 and accepted 265 before the three repairs. Circle +18 of 20.

**The owner switches `licenses` off by hand** (F and F2, 31 December): `journeys` stays open, as before, because its manifest says `reads`.
Once `licenses` is locked it gets no answer. For an asker without `reads`, off is `None` always.

**What a part gives is plain:** a text, a number, yes/no or nothing. An object inside a field would carry out what no list shows.

**Not done, small:** in a build with `journeys` and without `licenses`, `journeys` says nothing is missing, so with a price it could be sold and
show nothing. No such build exists. Blocks, sources and sitemaps begin a read that cannot ask; they get an error, not an empty answer.

## The second user: the task rules

`work` asks `leads.new_since`, `leads.one` and `appointments.unconfirmed`. Its rules still run in the server, which asks **as** `work`
(`ModuleRegistry::read("work", pool)`), so the lines move with the row unchanged. Given: ids, yes/no and one number; nothing of a person.
Whether a drafted message waits comes from `leads` too (`drafted`): the command is its own, so it may ask `Read::proposed`.
`work` does not `read` the two in its manifest: while one is off, its rule rests, neither making tasks nor closing them.

## The next users (a list, nothing begun)

1. `proactive` asks `leads` for the unanswered requests, once it gets its `Db` from the builder (piece 3): lines of the server naming a module fall.
2. `channels` asks `crm` for a contact's name and its "said stop", with `Tx::ask`: calls that take a connection fall by four. `MODULES_USING_CRM`
   stays 3, because `channels` also sends through `crm`.
3. `appointments`, then `leads`, ask `crm` "may this SMS go" (`check_sms`): 3 falls to 2 and 1 only when there is also a way to **send** that
   does not name `crm`. Reads alone do not do it. Queries on another module's tables in modules are 0 already.
