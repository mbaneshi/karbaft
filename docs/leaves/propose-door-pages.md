# The propose door and pages: engine-spec's answer to mcp (`eede01c6`)

**Answer: a change of a page does not fit "id, version seen, fields". It needs operations.**
"Fields" stays the default for a type that says nothing. Lines below are on `8cd97d6ab`.

## One example of each kind the assistant can propose today
The six are `SIMULATED_COMMANDS` (`core/src/changeset.rs:40`); the model calls them as tools (`core/src/agent/turn.rs:413`).

| Kind | What is sent | Example | Fits "fields"? |
|---|---|---|---|
| `page.change`, move and remove | page_id, version, ops | `core/tests/agent_turn.rs:1368` | no |
| `page.change`, wrap blocks | the same | `core/tests/agent_turn.rs:1602` | no |
| `page.change`, place a piece | the same | `core/tests/agent_turn.rs:1707` | no |
| `page.set_block` | page_id, version, block_id, part of its props | `core/tests/agent_turn.rs:173`, called at 213 | no |
| `page.add_block` | page_id, version, after, block | `core/tests/changeset.rs:337` (a replay, not a model call) | no |
| `page.update` | id, version, data | none by a model; a filed proposal at `core/tests/inbox.rs:661` | yes |
| `page.create` | data | none by a model; a synthetic step at `engine/src/assistant/turn.rs:1444` | fields, but no id or version |
| `composition.save` | piece, base_version | `core/tests/agent_turn.rs:1723` | a new record version, not a page |

`page.change` can also carry the page's title, slug and published flag beside the operations.

## Why operations, not the whole `doc` as one field
- The operations are kept with the page's new version (`core/src/changeset.rs`, `ops = Some(…)` on approval).
- With the builder off, a wrap or a new piece is refused at the operation (`core/src/site/change.rs:93`).
- The model would have to send the whole document back to move one block.

## What the one door must carry
1. **The command and its input**, not only fields. `Changes::propose(command, sent, why)` already takes exactly that,
   so no second shape is needed: the type says which commands change it.
2. **Preview is a step, not one call:** `preview(drafts so far, command, input) -> drafts | field errors`, writing
   nothing. One proposal holds several operations on one page, each on the version the one before made.
3. **Drafts are shared across types:** a piece saved earlier in the same proposal must be visible to the page's preview,
   and two drafts must not take one slug.
4. **The version seen is set by the caller's loop**, not by the model (`PAGE_OPS`, `core/src/agent/turn.rs:114`).
5. **Apply runs inside the approver's one transaction**, for every step, under the checks of a normal save.

## Name
`Proposable { preview, apply }`, as on your page; the door stays `Changes`. F decides if it should be another.

## Open
- "Only fields the caller may read are sent" has no meaning yet for operations. I have not checked whether any part of a
  page is restricted to some readers.
- Nothing is written in code.
