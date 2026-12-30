# The named read: one table for `mcp` and `modular`

Asked for by F: the word "part" meant two things. This holds for both pages, piece 1 (`piece-1-request.md`, branch `claude/tender-tesla-k25k7k-piece1-design`) and
[reads between modules](reads-between-modules.md). `NamedRead` belongs to `mcp`; `modular` builds the module's door on it. Draft by `modular`, **not yet read by `mcp`**.

**A read has a name and one or more parts. A part is one value or rows. `gives` lists the fields of one part.** A simple list is a read with one part.

| | Word | A person's door, `GET /v1/reads/{name}` | A module's door, `ask` |
|---|---|---|---|
| Name | `leads.unanswered` | the same | the same |
| Part of records | `.rows("leads", "lead", find)` | the record's fields, or those of `.gives` | `.gives` **must** stand there, or the read cannot be asked |
| Part made by a function | `.rows("by_day", &[..])`, `.value("totals", &[..])`, `.load(f)` | the listed fields | the same; the list is its `gives` |
| What the caller may add | `.narrow_by(&[..])` for records, `.takes(&[..])` for a function | yes | yes |
| Pages, `next`, `total`, search | with records | yes | no: the rows `find` allows |
| Who | | the right: `<record>:read`, or `.right("..")` with a function | the line `asks = ["leads.unanswered"]` in the asker's manifest, checked at start |
| Answer | the parts by name, and `state` | `data`, `nothing_yet`, `nothing_here` | the same, or `None`: nobody to ask |
| Owner off, locked or not in the build | | as every address: not found | `None`, never an empty list |
| Changed meaning | a new name; no version | | |

```rust
NamedRead::new("leads.unanswered").rows("leads", "lead", unanswered).gives(&["phone"])     // id and created_at come along
NamedRead::new("shop.addresses").rows("products", &["slug", "shown"]).load(addresses)      // two tables, so a function
```

**A test lists every `asks` line with the fields it gets.** Fields a visitor typed in (the record's intake fields: name, phone, message) stand
apart, so a new one is seen in review.

**Three things `mcp` should say yes or no to**

1. `.gives` after a part of records. Your page gives such a part no field list; a person with the right sees the whole record anyway. A module must not.
2. **What `load` gets in its hand.** A module asks inside its own open transaction and must see what it has just written. So `load` cannot open
   a connection itself, and what it gets must exist on a `Read` and on a `Tx` alike. This shapes your form, not only my door.
3. `state` at the module's door too. If it costs a second query, I can do without it.
