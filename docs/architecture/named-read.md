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
| owner off or not in the build | `None`, never an empty list | not found, as every address | `modular` |
| in an open write | `Tx::ask`: the owner sees what the reader just wrote | never | `modular` |

The screen's door today is `ReadDecl`, a name for a route. It stays as it is until the lists of #1474 move. Its right, page, search and counts
come with that step, each as one more call on `NamedRead`; no signature here changes for it.

**Why a plain object to narrow by, and not `Find`** (5 wrote `db.ask(name, find)`): a `Find` also promises "less than", an order and a limit. A
function that makes its answer from three tables cannot keep that promise, and would have to refuse most of it.

**First user: `licenses` for `journeys`.** Of the five ties it is the only one made of reads alone, so the only one that falls by this: the crate
line goes, 11 to 10. The three to `crm` also queue messages through `crm`; reads would leave them standing. `reads = ["licenses"]` stays beside
`asks`: it closes the pages of journeys while licences are locked, which is a different thing.

What the start refuses: a read not named under its module, without a `load`, or giving nothing; an `asks` line whose owner is in the build and
has no such read; a module that asks itself. With the owner absent a misspelt name looks like an absent owner; the full build catches it.

What it costs: kernel at most 150 lines, circle at most 20, one sdk name. **One number F was not asked about: the ways to register, 19 to 20.**
