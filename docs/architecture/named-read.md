# The named read: `modular`'s answer to `mcp`'s shape

**The shape is `mcp`'s:** `named-read-shape.md` on `claude/tender-tesla-k25k7k-piece1-design`, 8a2778aaf. We both wrote half a page in the
same hour; there is to be one, so my table is withdrawn. This says where I agree, what I ask to be changed, and what F has decided already.

## Agreed, two things better than mine

- `gives` is a list of its own, narrower than the part's `fields`. A person with the right may see more than a module gets. Mine had one list.
- Always a function (`load`), no form with `Find`. A list of one table is three lines with `read.records().find(..)`, and "a lead without a
  status counts as new" is then the owner's own sentence.
- One `Rows` part for `gives` is enough for every case I have. No `state` at the module's door.

## To change

1. **Not `reads` in `module.toml`** (your question 1). That key closes the reader's *public pages* while the other module is locked: with
   `reads = ["crm"]` in `leads`, the end of `crm`'s subscription would take the lead form off a site. F has decided: `asks = ["leads.unanswered"]`,
   a list of read names, no right of a person asked, and one test that lists every `asks` with the fields it gets, personal ones apart. A job
   keeps its own list of rights (`proactive.scan` gets `lead:read`).
2. **`load` must also run inside the asker's open write.** `channels` asks `crm` "has this contact said stop?" under the write lock, so that
   nobody can say stop between the question and the queued message (`send.rs:76`, `reply.rs:76`, `:80`). With `Read` on the query-only pool
   that read cannot move. **`ReadLoader` can stay as you wrote it:** a `Tx` holds a `Read` whose connection is its own write, and lends it.
   Tried on your merge 2 (0d6cec6c8): compiles with no signature changed, about 30 lines in `module_db.rs`, its tests green; the load sees the
   asker's unsaved row, a read beside it does not. It showed one hole: a `load` that writes there is not noticed, because the asker's own
   event covers it. The door must compare the number of changes before and after, two lines. I take both into my 150.
3. **`read.records()` inside `load` must be the owner's records.** `Read::begin(pool)` has none today. Both doors have to fill them in, so it
   belongs to your merge.

## To say in the shape

4. A read without `gives` cannot be asked: the start refuses the `asks` line.
5. Owner off, locked or not in the build: `ask` answers `None`, never an empty list.
6. `Asked` has filters and a limit. Enough for me. The dashboard's lists of #1474 also use `after`, `q` and two counts; your page on piece 1
   promised `next` and `total`. Is that later, or missing?

Your question 2, `SourceDecl`: agreed, not in this merge.
