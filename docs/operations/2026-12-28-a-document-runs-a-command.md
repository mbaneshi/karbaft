# A document runs a command (design, no code)

For F. One thing behind five blocks of the page list: `row-actions`, `header-actions`, `command-button`, `dialog-form`, `notice` (with a button). Nothing here is built or decided.

## The action

```json
{ "label": "text:approve", "command": "crm.outreach.approve",
  "input": { "id": "{{item.id}}", "version": "{{item.version}}" },
  "form": [] }
```

- `command`: the name of a registered command. No address, no method.
- `input`: each of the command's input fields is filled from exactly one place: the row or record (`{{item.x}}`, whole), the form (its name listed in `form`), or a constant. No expression.
- `form`: field names only. The fields, their types and labels come from the command's input schema. Non-empty means a small dialog.
- The document says nothing about rights, confirmation or approval.

## The eight questions

| Question | Answer | Needs |
|---|---|---|
| No right | The button is not drawn. The kernel says which commands this person may run (`Commands::list_for`, `GET /v1/commands`, exists). The gate still refuses on run | piece 1 for reads and addresses; nothing new for commands |
| Where input comes from | Row, form or constant, as above. The row must come from a named read that lists those fields | named read (piece 1) |
| Can't be undone | **The command declares it** (new: a `confirm` mark with the module's words). The frame asks before running. Nothing declares this today, so each page words its own dialog | kernel: one declaration |
| A person must approve | The gate's third answer. The screen says "waits for approval" with a link to the inbox; it is not shown as done or as failed | piece 4's three answers |
| Pressed twice | The button is off while running. That is not the guard: the command is, by `version` or state (`approve` answers `wrong_state`) | commands that change state take a version or check the state |
| Field errors | `CommandError::Invalid` carries messages by field; each is shown beside its field, others above the buttons | nothing new |
| Refusal | A refusal with a reason is shown as words. Today `crm` returns it as a success, `{"refused": code}`, and the page maps codes to words. Under piece 4 it should be the gate's "refused with the reason" | piece 4; until then these commands cannot be run from a document |
| Which read is refreshed | All of the screen's reads, after every answer (done, refused or conflict). Nothing is declared | nothing new |

Failure without an answer (network): the error and "try again"; the screen rereads first, so a command that did run is seen.

## Kernel check at start

The command exists; every required input field is filled, no unknown field; each `{{item.x}}` is a field of the block's named read; each `form` name is in the input schema; `text:` keys are checked by the test, not the kernel. The right is the command's own and is not restated.

## Two examples

**`/shop/requests`, one row action "seen".** The page has no row action today: a row opens the record. The obvious command, `shop_request.update`, takes the **whole record** (`{id, data, version}`), and a list row does not hold it (the phone is not in the list). A document must not rebuild a record from a row, so this needs a narrow command such as `shop_request.set_status {id, version, status}`, which does not exist.

**`/crm/queue`, "approve" (it sends a message).** `crm.outreach.approve {id, version}` exists, with `Autonomy::Never`: only a person runs it. Before it, the page runs `crm.outreach.check` and shows the exact text and recipient. A yes must be to that text, so `confirm` needs a preview: the command's `dry_run` (exists in the trait; `approve` does not offer it). The `version` in the input is the one the preview showed.

## For F to decide

1. The `confirm` mark and its preview by `dry_run`: kernel declaration, or words in the module?
2. May a document run commands that return `{"refused": …}` as success before piece 4?
3. A row action on a record type: narrow commands per change, or a patch form of `*.update` in the kernel?
