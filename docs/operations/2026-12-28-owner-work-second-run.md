# Second run: what waits for the owner, one door (`3126bbc06`)

Session 13, 28 December, 07:17 Tehran. Commit `3126bbc06`, tree `79563dce2`, branch `refactor/owner-work-train`. I wrote none of it. Cloud container, one run each, default modules.

**Green. Both mistakes asked for are caught by name. One gap: no test watches the refusal of a module that gives its counts twice.**

| Asked | Result |
|---|---|
| `cargo test -p karb-core` | 1,269 passed, 0 failed, 2 ignored |
| all 21 module crates | 925 passed, 0 failed, 2 ignored |
| `inbox_api` 6, `morning_brief` 29, `entitlement` 30, `toy_module` 4, `owner_work_same_words` 2 | passed (1 ignored) |
| besides: `module_words`, `every_word_asked`, `wording_same_words`, `booking_absent` 1 each, `boundary_ratchet` 8 | passed |
| `scripts/boundary-rises` | exit 0; every rise made here has its reason |

## Which planted fault turned which check red

| Planted | Result |
|---|---|
| leads gives its counts twice | red: "module leads says its counts twice", the program does not start; `module_words`, `owner_work_same_words` and `morning_brief` fail |
| `leads.owner.unanswered` without its Portuguese | `module_words` red: `no Portuguese for (write it, or list it): ["leads.owner.unanswered"]` |
| the refusal itself taken out of `module.rs` | **green everywhere I ran**: core's lib, `module` and `inbox`; the server's lib, `toy_module`, `entitlement`, `morning_brief`, `owner_work_same_words`, `inbox_api` |

So the refusal works today, and nothing would say so if it were lost: the second answer would then quietly replace the first. One test in `crates/core/tests/module.rs` closes it: a toy module that calls `waiting` with counts twice, and the text of the refusal. I do not hold it for a reason to wait with F's reading.

## Not covered

- Green, not proven (no fault planted by me): `every_word_asked`, `wording_same_words`, `booking_absent`, `boundary_ratchet`.
- `module_words` lets the keys listed in `module_words_no_portuguese.txt` (shop's cart, checkout and order pages) stay without Portuguese; a Portuguese page shows English there.
- The other server suites, clippy, other module selections, a browser. The whole check comes with the version.
