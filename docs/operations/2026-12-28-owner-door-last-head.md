# Second run: the owner's door, last head (`0b0d47dac`)

Session 13, 28 December, 18:05 Tehran. Commit `0b0d47dac`, branch `claude/owner-work-names`, against v0.18.44 (`8a78d4726`). I wrote none of it. Cloud container. It is a question for the founder and enters no version.

**Passes. People see what they saw in v0.18.44; the start asks a module only which rights it names; going back leaves nothing behind.**

## The whole check, on exactly this commit

| Command | Result |
|---|---|
| `cargo test --locked --no-fail-fast --workspace --features mcp,karb-server/charges,karb-server/content,karb-server/channels` | 4,861 passed, 0 failed, 13 ignored |
| `cargo clippy --workspace --all-targets`, the same features, warnings are errors | no warning |
| `cargo fmt --check`, `scripts/boundary-check` | clean |

## 1. The same lines, counts, order and links

One program was built from each commit, and both were asked the same 2,376 questions on the same data. The answers are the same to the letter; only the version number inside `/v1/overview` differs.

- **Asked:** the morning brief, the inbox, the modules with their setup steps, the overview, the commands and the assistant's tools; and the visitor's pages of shop, licences and journeys with the sitemap.
- **Who:** an owner; people who may read only requests, or only drafts; one with no right; the assistant, once with an owner's rights and once with few.
- **When:** an empty site and a full one; then requests, shop, booking, tasks, licences, journeys and CRM switched off, one after the other; each once on a site whose price list sells the modules and once on one without prices.
- **Language:** asked in fa, en and pt. The server gives these lists in Persian in all three, as before.
- Besides: all 16 on and off choices of the four modules that count; three tables that cannot be read; the setup list in five states, with the answer to buying each module.
- The author's recorded brief (`owner_work_brief.txt`) also passes when it is run on v0.18.44's own code.

## 2. One module's mistake

Tried with modules written for this run, beside a healthy one:

| The module | What happens |
|---|---|
| declares a right that does not exist (`laed:read`, `lead:*` or an empty one) | the program does not start: `module two: no command or record has the right "laed:read" of a waiting count`. Also when the module is switched off |
| counts a line under a right it did not declare | that line alone is left out, and the log names module and right |
| cannot be read | the healthy line stays, and the brief says once that a part could not be read |

## 3. The start

- A module whose counting and whose setup answer both stop the program when called: the site starts, and each was called 0 times. The start calls only `rights()`.
- A folder made by v0.18.44, with requests, bookings, tasks and a module switched off, starts under this head and gives the same brief.

## 4. Going back

The same folder: v0.18.44, then this head, then v0.18.44 again. The tables are the same, and so is every row in them. New are only the sign-in of each visit and the time of the last heartbeat, as after a restart of v0.18.44 alone. There is no migration.

## Which planted fault turned which test red

| Planted | Red |
|---|---|
| a line under an undeclared right is kept | `one_wrong_line_takes_away_only_itself` |
| the server no longer checks the rights at start | `the_server_does_not_start_with_a_right_that_does_not_exist` |
| a switched-off module is asked too | `a_switched_off_module_is_not_asked`, `a_module_that_is_off_is_left_out`, the recorded brief |
| everyone with any right is told every line | `no_right_to_the_source_shows_neither_count_nor_card` |
| the lines stand in module order | the recorded brief |
| licences say they lack nothing | four tests of `entitlement` |
| requests declare another right than their line's | `every_built_in_count_uses_only_the_rights_it_declares` and four more |
