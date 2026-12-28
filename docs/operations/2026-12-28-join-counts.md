# Joining branches that conflict only in what is counted

Asked by 5 on 2026-12-28, for the one who joins (13), who then wrote down what it does by hand. Scripts: `scripts/join-counts`, its test `scripts/test-join-counts`.

## What it does

In a checkout where `git merge` has stopped, `scripts/join-counts`:

1. reads every conflict; nothing is touched before all of them are known to be its case:
   - `crates/core/tests/architecture.rs`: `LINES_IN_A_CIRCLE`;
   - `crates/core/tests/debt_guard.rs`: any `const NAME: usize = N;`;
   - `docs/architecture/LEAVES.md`: rows of the table, and under "## Files" the list of files of a row.
   Any other file still in conflict, any other line of these files, the page's text when the other side changed it against the base, a row the other side added or removed: it does nothing, names the place, exit 2.
2. counts on the joined tree with the guards as they are. No side's number is taken (two sides that both lowered a number give a third). `UPDATE_LEAVES=1 scripts/boundary-check` writes the table. A constant in conflict is first given a number no guard can count, so the guard's own message about it ("N, 7000001 listed") says what it counts, and N is written.
3. joins the lists of files three ways, row by row, from the three versions git kept: HEAD's list, without what the other side took out, with what it put in, each new file after the one it follows on the side that added it. A file is never put into a row by guessing.
4. is red, and puts every file back as the merge left it, when a guarded number of the joined tree is
   - above both parents' numbers (it prints both and the joined one): 13's rule, a rise needs its own `Raises:` line and the founder; or
   - above HEAD's number plus what the joined branch declared for it since it left HEAD's history: 5's rule. It says by how much and which branch.
5. runs `scripts/boundary-check` once more without `UPDATE_LEAVES`. A red check is a finding about the join: red, files put back. Red too when a guard does not say its count, or when a number both sides have is missing from what was written.
6. prints what it wrote, which files came into which row from the other side, and the `Raises:` lines for numbers above HEAD's. It does not stage, commit, merge or push. `scripts/boundary-rises` and `scripts/test-ci-features` are for the one who joins to run after it.

No counter and no guard is changed; the script only calls them. It needs `rustc`, not cargo, and takes a few seconds.

## Two rules for the ceiling, both kept

5: "at most the parent's number plus what the joined branches declared in crates/core/line-budget". 13: "refuse any number above either parent's". They are not the same, and the script is red when either is broken.

- A claim file counts kernel lines only, and `LINES_IN_A_CIRCLE` and a row's doors rise on a branch with a `Raises:` line, not with a claim. So what a branch declared for a number is read as the larger of its `Raises:` rises and, for a number of lines, its claims. If only claims should count, it is the line `mine = ...` in `main`.
- By 13's rule two branches that each add declared lines to the same count cannot be joined by the script (join 4 of the test): the sum is above both. That is meant: the one who joins writes that rise with its reason.

## The test

`scripts/test-join-counts` makes a throwaway copy of the checkout and five joins, counted by the real guards (about 50 s here), 21 checks:

| Join | Made up | Expected, and so it is |
|---|---|---|
| numbers only | one branch adds 3 lines to the kernel, the other takes 2 out | exit 0; the circle and the row are neither side's number but the base's + 1; the guards are green; nothing staged, the merge not ended |
| numbers and code | the same, and both change one line of code | exit 2; the file of code is named; no file touched |
| a rise nobody declared | the second branch adds 5 lines with no `Raises:` line and no claim | exit 1; "5 too many"; the branch is named; every file as the merge left it |
| above both parents | both add lines, 3 and 5, and declare them | exit 1; both parents' numbers and the joined one are printed; every file as the merge left it |
| the lists of files | each branch adds a new file to the row "Stays: kernel" | exit 0; both files stand in that row and in no other; the guards are green |

Not made up: a conflict in `debt_guard.rs`. It goes through the same code as the circle's constant.

## On real joins (in a throwaway copy, nothing pushed)

- **13's join `7999668f4`** (parents `39a3de54a` and `ca8467003`). The merge also stops in `crates/core/src/sdk.rs`, which is code: the script names it and does nothing. With that file resolved as the real join has it, the script writes `architecture.rs`, `debt_guard.rs` and `LEAVES.md` **byte for byte as 13 did by hand**: the circle 17,947 (the sides had 17,951 and 17,938), `core/actor.rs` in "Stays: kernel".
- **`upbeat-rubin` joined with `shape-stamp-n`** (the pair 5 measured), `upbeat-rubin` as HEAD: written. Circle 17,948 (17,947 and 17,963), `core/came_from.rs` and `core/shape_stamp.rs` into "Stays: kernel", `server/carried.rs` into "Visitor numbers", seven numbers above HEAD's and none above both parents, the guards green.
- The same pair the other way round, `shape-stamp-n` as HEAD: nothing done, because the other side added the row "Stays: look, pure". Join into the side that has the newer page.
- `baf3c25b9`, the second join 13 named, has one parent in this history, so there was nothing to join again.
- The other five pairs of `country-file`, `leads-without-sql`, `shape-stamp-n`, `upbeat-rubin` join clean.

## What it cannot see

- A number that merged without a conflict and is wrong. If its guard is red afterwards the script says so and puts the files back; it does not count such a number by itself.
- A file whose test program compiles to nothing. A slip of this script's own once wrote an empty `architecture.rs`, and `scripts/boundary-check` stayed green on it; the script now refuses when a number both sides have is missing from what it wrote. The guard itself was not changed.
- Doors and calls are lower bounds (`leaves_map.rs` says so); the script only repeats what the guard counts.
