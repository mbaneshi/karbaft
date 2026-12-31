# A record's page from a document: what is there, what is missing

31 December 2026, by cell-design, on `claude/view-writing` `d9a75c8ec`. Read from the code; nothing was drawn or run for this note.

The shop's four record pages (`/shop/categories/[id]`, `/shop/delivery/[id]`, `/shop/requests/[id]`, `/shop/products/[id]`) are one component, `routes/shop/Editor.svelte`. One `record-view` serves all four, or none is finished.

## There

| what | where |
|---|---|
| the row and its type's schema | read `entities.row`, `where: {type, key}` |
| the key from the address | the document's `arguments` (`where: "key"`), as `daftar-table` does; a new record leaves it unset |
| the form: fields, field errors, save, delete with its question | view `entity-form` (create, update, delete) |
| "the shop is off" | the read's `module.disabled`, shown as a state (`d9a75c8ec`) |
| the title line and a button | `view-head`, `view-action` |

## Missing

| # | what today's page does | why a document cannot |
|---|---|---|
| 1 | version history beside the form; "restore" puts an old version in the form, unsaved | the source has `loadHistory`; no view shows it, and nothing passes a version back to the form |
| 2 | read-only: the values as text (`RecordView`), no form | no view; `entity-form` is drawn either way (its behaviour there: not checked) |
| 3 | title is the record's name, with a published/draft badge and a "back" link | `view-head` takes words from the document, not from the row |
| 4 | after a new record: back to the list; after delete too; a toast | `entity-form`'s adapter passes no `onsaved` or `ondeleted` |
| 5 | field hints, the address field folded, address and code made when left empty | page code (`worded`, `prepare`) |
| 6 | "a buyer will (not) see this", with a button that publishes | page code; reads categories too. A shop rule, not a word of the language |

## Smallest way, in order

1. One view over `entities.row`, holding what the pattern already is: form, history with restore, read-only text. It takes 1, 2 and 4 without a word for any of them in the document: they follow from being a record.
2. Then 3: the head may name a field of the row it stands over. This is a new word; F and G first.
3. 5 and 6 stay code. A page that needs them is not drawn from a document yet: `products/[id]` last, `requests/[id]` first (no new record, no address field, no buyer's line).
