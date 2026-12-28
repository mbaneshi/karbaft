# Page builder and look: which doors are only there because a name sits in the wrong place
Counted on `train/v0.18.47` (`8cd97d6ab`): 87 doors. `LEAVES_ROW="Page builder and look"` lists them.

## Closed here: 2
| Door | Why it was there | Now |
|---|---|---|
| `server/plans.rs: toman` | a pass-through to `money::toman`, in the members file | `render.rs` calls the open one |
| `server/plans.rs: fa_digits` | a second copy of `jalali::persian_digits` | the same; `render.rs`'s own third copy is gone |

Row: 18,840 -> 18,832 lines, 87 -> 85 doors. Members and plans: calls 18 -> 16. No row, counter or list rises.

## Open already, counted because of how the row spells them: 7
`Lang`, `PageError`, `PageFuture`, `Read`, `SourceDecl`, `SourceQuery`, `Value`, each named as `core::sdk::…`. The sdk
re-exports them, so a module may use them; the counter compares the path the row wrote with the place of origin.
Respelling them would lower the number without moving anything, and changing the counter changes a definition.
Neither is done: F's call.

## Used by this row only, yet standing elsewhere (each would move lines INTO the row, so not in this step)
- `server/language.rs`: `claims`, `for_base_of`, `nav_pages`, `plain_slug`, `translated_newest_on`,
  `translated_page`, `translated_posts_of`, `has_translated_post`
- `server/booking.rs`: `BookingQuery`, `block_view` · `server/dates.rs`: `full_text`
- `server/readiness.rs`: `closed_addresses`, `leads_to` · `server/fleet/mod.rs`: `demo_routes`
- `core/proposal.rs`: `canonical_hash` (a hash helper in the proposals file)
- `core/definition.rs`: `SlotDecl`, `Translatable`, `check_schema` (the definition's own; may be rightly there)
- `core/stored_shapes.rs`: `PLACE_REFUSED`, `PLACE_STYLE`, `WRITES_PLACE_KEYS`, `written_help` (most used by
  `node.rs`, which is not touched; they go when the field is written)
