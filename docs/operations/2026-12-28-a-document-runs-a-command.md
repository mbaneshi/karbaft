# A document opens a screen, and later runs a command (design, no code)

F has read it (28 December); this is the page with F's answers in. Nothing is built. Two separate things, the smaller one first.

## 1. `open` (first)

```json
{ "label": "text:open", "open": "shop-category", "with": { "id": "{{item.id}}" } }
```

- The target is a **screen's name**, never an address. Hand-written pages get names too, or `open` would wait until every page is changed.
- The keys of `with` are the target's declared inputs. They become one with the final form of `arguments`; provisional until then.
- "Create new" is a screen of its own with its own right, not `/new` added to another name.
- The right belongs to the target. Without it, or on a read-only site, the button is not drawn.
- It is a real link: a new tab and the back button work as today.
- A name that does not exist, or an input missing or one too many, turns the build red.

The entry rule applies to reading these, as to every document.

### `/shop/requests` and `/shop/categories` need only this

Read from `shop/Records.svelte`, which draws both:

| What the page does | In a document |
|---|---|
| Row button "open" (pencil, or a chevron on a read-only site) | a row action: `open` the record's screen with the row's `id` |
| Header button "new category" (none on requests), shown with `shop_category:write` | a header action: `open` the create screen |
| The same button inside the empty state | the empty state takes the same action |
| "The shop is off" in place of the page | "nothing here", from the read's answer |

The pages themselves still wait for the Shop row to leave (the founder).

## 2. `command` (the shape is right; not built)

```json
{ "label": "text:…", "command": "<name>", "input": { "id": "{{item.id}}", "version": "{{item.version}}" }, "form": [] }
```

- The name of a registered command. Each input field is filled from exactly one place: the row or record, the form (field names; types and labels come from the command's input schema), or a constant. No expressions.
- The document says nothing about rights, confirmation or approval.

| Question | Answer |
|---|---|
| No right | Not drawn: the kernel says what this person may run (`Commands::list_for`). The gate still refuses on run |
| Can't be undone | **The command declares** the confirmation, its words from the module's words. Built with the first document that needs it |
| Sends something out | It also shows its `dry_run`, and `version` is the one the person saw |
| A person must approve | The gate's third answer (piece 4): "waits for approval", with a link to the inbox |
| Refusal | A document does not learn `{"refused": …}`. **Until piece 4, commands that answer so are not run from a document** |
| Pressed twice | The button is off while running. The guard is the command: a `version` or a state check. **A command that creates or sends has no version**, so it needs a guard of its own |
| Field errors | `CommandError::Invalid` carries them by field; each beside its field, the rest above the buttons |
| Which read is refreshed | All of the screen's reads, after every answer |
| No answer (broken connection) | Only **"read the page again"**, never "try again": it may have run |

- The first example is therefore a simple, inner, reversible command, not `crm.outreach.approve`.
- A change from a row needs a narrow command per job (`*.update` takes the whole record, which a row does not hold). No general patch, and only when that page's turn has come.

### Kernel check at start

The command exists; every required input field is filled and no unknown one; each `{{item.x}}` is a field of the block's named read; each `form` name is in the input schema. `text:` keys are checked by the test. The right is the command's own.

## 3. The first button: `tickets.resolve` (read on dev `e5219b721`)

`tickets.resolve` has no code yet: `claude/ticket` holds the design page only.

| Question | Proposed |
|---|---|
| Named | `"command": "tickets.resolve", "input": { "id": "{{item.id}}", "version": "{{item.version}}" }` |
| Seen | Drawn only if the served command list has it. `list_for` checks available, right and agent `Never`, **not `CALLERS`**: a jobs-only command is listed to a person and then refused. The button must also need `Person` |
| Pressed | The gate decides again (right, then who may call). Hiding is never the guard |
| Refused | Error shown, reads repeated. A command that answers `{"refused": …}` stays unpressable from a document |
| Twice, stale | Button off while running. The design's record has no version, so an old screen can resolve a ticket the customer has just reopened: resolve takes the version the person saw and refuses another |
| Second yes | Outward, money, delete: never on one press. Slice 1 has **no confirmation**, so a reviewed list in the screen test names the pressable commands, `tickets.resolve` alone. The generated `ticket.delete` and `erase` are not on it |
| Kernel | Slice 1: none. With the first command that needs a second yes: `crates/core/src/command.rs`, a declared `confirm` (default none), in the served list, about 25 lines. The second yes is the dashboard's: the gate asks approval of agents only |

**Shared files:** `command.rs` is touched by neither mcp's merge 2 (`try/mcp-piece1`: `address.rs`, `module.rs`, `sdk.rs`) nor the named read (`claude/named-reads`: `view.rs`, `named_read.rs`, `module.rs`, `records.rs`, `sdk.rs`, `lib.rs`). All of them may move the number in `architecture.rs`.
