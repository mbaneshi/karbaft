# A block reads any declared read that has its fields (half a page for F; no code)

Today a view Definition names **one** read, and `bind_check` (`crates/core/src/view.rs`, about lines 559–571) refuses any other `bind.from`. So `stat-card` and `report-panel`, which name `bazdid.overview`, cannot show `live`, `paths`, `devices` or `sources`.

## Change (view.rs only, about 15 lines and a test)

| Where | Change |
|---|---|
| `ViewDecl` (~line 66) | new `needs: Option<Vec<String>>`, absent for every view but the generic ones; `reads` stays |
| `register` (~line 211) | `needs` only with `reads`; its names are fields of that read |
| `definition()` (line 99) | served `reads` gains `needs` when present |
| `bind_check` (~565) | takes the writer. With `needs`, for a **person's** document: `bind.from` is any declared scalar read that has those fields. Otherwise as today |

Served, `stat-card` and `report-panel`: before `"reads": {"source": "bazdid.overview"}`; after `{"source": "bazdid.overview", "needs": []}`. They need no field by name: each `{{item.x}}` the node writes is already checked against the bound read (`repeat.field`).

**The assistant keeps one read.** Its offer lists field names, and another read may have a field of the same name (`visitors`), so `needs` does not apply to what the assistant writes.

**The operator home's blocks** (`inbox-list`, `host-list`, `request-list`, `wallet-figures`) get no `needs` and do not change.

**What stays:** filters and limit come from the bound read; a generic block binds only a one-item read; fixtures hold literals and are checked as today. The kernel checks no right at bind, before or after: the route that serves the read does.

**Test:** a read without a field the node names is refused (`repeat.field`); a block with `needs: ["x"]` refuses a read without `x` (`bind.source`); the assistant is refused another read.

## The weight estimate was wrong

My samples stubbed pages and were never checked by the server. The live page as really written (unfinished, ab115542c, over 15 names) is **+496** over the frame's first piece; the sample had it freeing about 1,300.

| So far, against the reviewed pair | Bytes |
|---|---|
| tabs and footnote (built) | +1,253 |
| live page (built, does not pass yet; the kernel change adds no dashboard bytes) | +496 |
| date range (sample) | +587 |
| **to be freed by `paths`, `devices`, `sources` for zero** | **about 2,340** |

Removed outright, those three free about 2,500 (weighed together under one name), before their documents and the code that turns each answer into parts. **So the step does not reach zero with these pages.** Nothing is taken off a page and the ceiling does not rise (F), so this stops here unless the step changes.
