# Join and second run: `next-small` (`0cb82a161`), the next v0.18.42

Session 13, 28 December, 10:46 Tehran. I wrote none of the five pieces; the join and one count are mine. Cloud container, one run each, default modules.

- **Head `0cb82a161eb1e0bb0b9ab334542397631b6e34b9`, tree `67a9dd3a0de8bcae43a25d686d2a2c5702c7348b`.** It is on the server as a parent of `claude/upbeat-rubin-1wsjvo`. Take that commit, not my branch.
- **Red on the machines, and my miss: `l3_module_source_names_sqlx` in `boundary_ratchet.rs`.** `module-db-1` left `licenses/src/sector_pages.rs` with 12 lines naming `sqlx::`, 10 allowed. My second run did not include that file; it is part of every second run from now on. **Repair: `2c332c879d85423cc8af3ab583809ca0a04d19af`, tree `98df8bdea69411d4701d60fec7020274a6fe84d2`**, on `8bb4b108f` with `8da852cb9`. The helpers return the page's own error; ten smaller numbers written down as the test printed them, none higher (454 in dev -> 441). Run: boundary_ratchet 8, core guards 22, licences 87, shop, crm, channels and redirects 411, licence and journey pages 11; one more `sqlx::` line planted in `sectors.rs`: red. I wrote it: 15 reads it.
- **Corrected, 28 December, later: take `8bb4b108fe65899386932dc67d6b2fe8dd4d451e`, tree `233f159427b97ae1afcdbd1627b244794dd27a97`, instead.** One line differs: `WHOLE_FILES` in `moduleTextsInShared.test.ts` is again as in dev (session 5's decision: no counter redefined). Run on it: that file 5 passed; planted `lib/messages/charges.ts` with one text: red, "wholeFiles: 327 now, at most 326"; whole vitest 1,987 passed; svelte-check 0 errors. The Rust sources are the same, so the Rust runs below stand.
- Holds `module-db-1` 2a990a399 and `module-texts-2` to `-5` (2b3aa49cc, 8879acba3, 8561c4299, f1ab355a0), with dev `67052936f` (v0.18.41) joined last. That join did not change the tree, so every run below is on this tree.

**The head is good. The whole 22 parts can start.**

## Counters: none higher than dev

| Counter | dev `67052936f` | here |
|---|---:|---:|
| MODULE_RAW_QUERIES | 387 | **375** |
| MODULE_SQLITE_ONLY_QUERIES | 495 | **493** |
| shared module texts: about / features / guides / wholeFiles | 11 / 15 / 10 / 462 | **8 / 11 / 8 / 326**, counted on the joined tree |
| SDK_NAMES 93, MODULES_USING_CRM 3, language lines 69, WAYS_TO_REGISTER 16, SERVER_TO_MODULE_LINES 150, MODULE_SQLITE_TYPES 304, closed languages 45, closed currencies 17 | | unchanged |

No test, reference picture or golden file is removed or loosened. **One line for session 5 to judge:** charges' piece takes `lib/messages/charges.ts` off the list of files that `moduleTextsInShared.test.ts` counts, because the file has moved into the module's folder. I ran the old list on the new tree: it gives the same 326. So the count does not depend on that edit.

## Runs

| Ran | Result |
|---|---|
| `debt_guard` | 12 passed |
| crates channels, crm, licenses, redirects, shop | all passed, 0 failed |
| server: channels, crm, shop, licences, payment and redirect suites, 9 files | all passed, 0 failed |
| dashboard `vitest` | 1,987 passed in 152 files. **Node 22 here, so it does not count for the release** |
| `svelte-check` | 0 errors, 145 warnings |
| clippy for the workspace with `-D warnings`, `cargo fmt --check`, `boundary-check`, `boundary-rises`, style lint | clean |

## What was asked

1. **Are the twelve calls really gone?** Yes. Counted a second way: 12 `sqlx::query*` fewer and 12 fetches fewer, no new wrapper and no new macro. Nine used a read that another place had already or now shares, one is a double query made one (redirects), two are plain Rust now (day, form key).
2. **The order form's key:** 24 random bytes as 48 lowercase hex signs, as before, and `is_token` accepts it. It comes from `rand::random`, whose generator is meant for secrets and is seeded by the system. Read, not measured: no test can prove that a key is unguessable.
3. **The returned-money day:** the old SQL and the new Rust gave the same answer in 20,000 cases, with times around midnight in UTC and in Tehran, leap days and broken input. **Neither uses the site's own time zone:** both read UTC and leave one day on each side. That covers Tehran and Lisbon, and it also lets "tomorrow" through, as before.
4. **The texts:** I compared every text of the shared files, the inbox and charges' screens with v0.18.41 in the running dashboard code: 1,522 names in English and in Portuguese, 665 texts in each of the three languages. Byte for byte the same. Charges' screens have no Portuguese, as before.

## Which planted fault turned which test red

| Piece | Planted | Red |
|---|---|---|
| db, shop | the last allowed day lost | `a_return_day_runs_from_...` |
| db, shop | form key of 8 bytes; always the same key | `a_form_key_is_a_token_and_no_two_are_alike` |
| db, crm | follow-ups, then referrals, counted by the wrong tag | two tests of `pulse` each |
| db, licenses | wrong sector name; other order | two tests of `pages` each |
| db, redirects | rules read but not used | five tests of the server's `redirects` |
| db, channels | wrong row version in mark-read; in a sent answer | `mark_read_clears_...`; at least eight tests of sending |
| db | one raw call more | `raw_queries_in_modules_may_only_fall` |
| texts-2 | one Portuguese word of charges | `moduleTexts` names charges, pt |
| texts-3 | the last English name of licenses | `moduleTexts` names licenses |
| texts-4 | one Persian word of knowledge | `moduleTexts` names knowledge, fa |
| texts-5 | the last Portuguese name of seo; seo's word back in the shared file | `moduleTexts`; `moduleTextsInShared` |
| texts-2 | one Persian, one English word of charges' **own screens** | **green, both** |

The last row is a gap, not a fault: no test holds the wording of charges' screens, before or after. The comparison in point 4 covers it for this move.

## Not covered

- crm's three reads of a deal and one of a payment go through the shared reader now; no fault of its own planted there, their suites are green.
- One small difference, read only: if a conversation is gone while an answer is being sent, the answer is "not found" now, not an internal error.
- The other server suites, other module selections, a browser, Node 26: the 22 parts.

## The join

`moduleTextsInShared.json`, the two `server-names.json` and `pt/modules.ts` conflicted. Every piece only takes lines out there, so I kept the lines both sides still have, and checked it by key: 1,183 names minus the 74 moved ones gives exactly the 1,109 left.
