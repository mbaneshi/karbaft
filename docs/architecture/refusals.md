# A refusal that answered 500

Through the generic commands (`<type>.create`, `<type>.update`, over
`/v1/commands/…` and `/v1/entities/…`), some refusals answered
`500 internal server error`. Found by creating every record type twice with the
same data, by moving a second row onto the first, and by reading the record
hooks. The modules' own commands and public addresses were not swept.

## Mended: 422, with a code the dashboard has a sentence for

| Type | What a person does | Code |
|---|---|---|
| `seo_meta` | a second row for the same address | `slug.taken` |
| `seo_site` | a second organization row | `seo.one_site` |
| `redirects_rule` | a redirect that leads back to itself | `redirect.loop` |
| `composition` | saves a version twice, or skips one | `composition.taken`, `composition.next` |
| `composition` | edits a saved version | `composition.immutable` |
| `composition` | deletes a version that a page uses; saves with the page builder off | `composition.used`, `layout.off` |
| `booking` | books or moves a booking onto a taken time | `slot.taken` |
| `fleet_site_request` | changes what a request with a job is for | `fleet.purpose_fixed` |

`crates/server/tests/refusals.rs` holds them, but for the two of the fifth row.

## Left: still 500

| Type | What a person does | Why it is not one line |
|---|---|---|
| `alias` | a second alias for the same path | the unique index fires before the hook; its name must become `…_path_uq` |
| `booking_settings` | a second settings row | the same, for its index |
| `booking` | creates with another booking's tracking code | the same; a person does not normally type the code |
| `channels_thread`, `channels_message` | any generic write | their guard is rewritten on `claude/channels-command`; after it |
| `shop_order` | a write the order's trigger refuses as `shop_order.guard` | read in the code, not tried |

Left on purpose: a saved piece version refused as `composition.immutable` still answers 500. Its sentence can't ride the code without a line in `core/src/site/library.rs`, which is kept as dev has it; this comes when that file leaves the kernel with the page builder.
