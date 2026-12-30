# Joining branches that conflict only in what is counted

Asked by 5 on 2026-12-28, for the one who joins (13), who then wrote down what it does by hand. Scripts: `scripts/join-counts`, its test `scripts/test-join-counts`.

## What it does

In a checkout where `git merge` has stopped, or right after a join that made its commit, `scripts/join-counts`:

1. reads every conflict; nothing is touched before all of them are known to be its case:
   - `crates/core/tests/architecture.rs`: `LINES_IN_A_CIRCLE`;
   - `crates/core/tests/debt_guard.rs`: any `const NAME: usize = N;`;
   - `docs/architecture/LEAVES.md`: rows of the table, and under "## Files" the list of files of a row.
   Any other file still in conflict, any other line of these files, the page's text when the other side changed it against the base, a row the other side added or removed: it does nothing, names the place, exit 2.
2. looks for a guard's constant that one side took out (the circle, any constant of `debt_guard.rs`). It prints `removed by <branch>: NAME`, and is red, touching nothing, until a commit of that side says so in its message: `Removes: NAME: why`. A guard never disappears silently.
3. counts on the joined tree with the guards as they are. No side's number is taken (two sides that both lowered a number give a third). `UPDATE_LEAVES=1 scripts/boundary-check` writes the table. A constant in conflict is first given a number no guard can count, so the guard's own message about it ("N, 7000001 listed") says what it counts, and N is written.
4. joins the lists of files three ways, row by row, from the three versions git kept: HEAD's list, without what the other side took out, with what it put in, each new file after the one it follows on the side that added it. A file is never put into a row by guessing.
5. is red, and puts every file back as the merge left it, when a guarded number of the joined tree is
   - new on one side only (a guard or a row the other side does not have) and not exactly what that side wrote. Exactly that number passes: it has no other side to be above, and the guard holds it to what it counts in step 6; or
   - above both parents' numbers (it prints both and the joined one): 13's rule, a rise needs its own `Raises:` line and the founder; or
   - above HEAD's number plus what the joined branch declared for it since it left HEAD's history: 5's rule. It says by how much and which branch.
6. runs `scripts/boundary-check` once more without `UPDATE_LEAVES`. Anything but green is red, files put back: a red guard is a finding about the join, and a guard that was not built or did not run has counted nothing. `scripts/boundary-check` prints `FAIL name` for a red guard but only an error and exit 1 for one that rustc cannot build, or when rustc is missing; so the script trusts a run only when every guard it lists answered `ok` or `FAIL` and the exit code agrees. The first run, with the made-up numbers, may be red only through the guards of the constants in conflict. Red too when a guard does not say its count, or when a number both sides have is missing from what was written.
7. prints what it wrote, which files came into which row from the other side, and the `Raises:` lines for numbers above HEAD's. It does not stage, commit, merge or push. `scripts/boundary-rises` and `scripts/test-ci-features` are for the one who joins to run after it.

No counter and no guard is changed; the script only calls them. It needs `rustc`, not cargo, and takes a few seconds.

## Two rules for the ceiling, both kept

5: "at most the parent's number plus what the joined branches declared in crates/core/line-budget". 13: "refuse any number above either parent's". They are not the same, and the script is red when either is broken.

- What a branch declared for a number is the rises in its `Raises:` lines for that number, and nothing else. A claim in `crates/core/line-budget` is leave for kernel lines, not for the circle or a row: with claims counted, a branch with 111 claimed kernel lines could have grown the circle by 111 without a `Raises:` line (7's reading of the first version, which did count them).
- By 13's rule two branches that each add declared lines to the same count cannot be joined by the script (join 4 of the test): the sum is above both. That is meant: the one who joins writes that rise with its reason.

## The test

`scripts/test-join-counts` makes a throwaway copy of the checkout and eight joins, counted by the real guards (about two minutes here), 40 checks:

| Join | Made up | Expected, and so it is |
|---|---|---|
| numbers only | one branch adds 3 lines to the kernel, the other takes 2 out | exit 0; the circle and the row are neither side's number but the base's + 1; the guards are green; nothing staged, the merge not ended |
| numbers and code | the same, and both change one line of code | exit 2; the file of code is named; no file touched |
| a rise nobody declared | the second branch adds 5 lines with no `Raises:` line and no claim | exit 1; "5 too many"; the branch is named; every file as the merge left it |
| above both parents | both add lines, 3 and 5, and declare them | exit 1; both parents' numbers and the joined one are printed; every file as the merge left it |
| the lists of files | each branch adds a new file to the row "Stays: kernel" | exit 0; both files stand in that row and in no other; the guards are green |
| a guard that cannot be built | the join before, only `LEAVES.md` in conflict, the guards' programs deleted and rustc out of `PATH` | exit 1; "a guard was not built or did not run"; every file as the merge left it |
| a constant only one side brings | one branch adds a guard with its own constant, both move the circle | exit 0; the constant is what its branch wrote; the circle is the third number; the guards are green |
| a guard's constant taken out | a branch removes a guard with its constant, first without a word, then with `Removes:` in its commit | without: exit 1, "removed by eight-b: MADE_UP_GUARD", no file touched; with the name alone, or the name and a colon and no reason: the same; with: exit 0, it still says who removed it, the guards are green |
| a join without a conflict that leaves the table behind | one branch takes a line out of a file of the row Booking and touches no number; the merge does not stop | exit 0; Booking's lines are counted again (the base's - 1); a line says "LEAVES.md, Booking: lines 1,703 -> 1,702"; written, not committed |

The ninth is 13's finding while joining Offers (30 December): `LEAVES.md` was not in conflict, so the script left it alone and the table kept old numbers (doors 570 for 568, lines to leave 60,593 for 60,592, "Stays: kernel" 22,563 for 22,758, "Stays: server" 8,163 for 8,305), and the guards stayed green, because they refuse only a row that grew. Now the table is counted on every join, in conflict or not, and written when it differs, with a line for each number that moved; and the script also runs after a merge that did not stop (HEAD is then the join, its first parent the side joined into). With the script as it was, the ninth join says "no merge is stopped here; nothing done".

The eighth is 5's rule of 30 December; with the script as it was, the removal passed without a word. 13 tried the seventh's repair (`7eab9287c`) on the join it had refused: ten seconds, every number right.

The seventh is 13's finding at the join of v0.18.53 (30 December): `leads` brought a new constant, `OLD_CREATION_HOOKS = 19`, and the script read it as a rise from 0 and refused the join. With the script as it was, the seventh join is red.

The sixth is 7's finding: before the repair the script said "counted on the joined tree and written", exit 0, with HEAD's old numbers. With the old behaviour planted back, the sixth join is red in all three of its checks.

Not made up: a conflict in `debt_guard.rs`. It goes through the same code as the circle's constant.

## On real joins (in a throwaway copy, nothing pushed)

- **13's join `7999668f4`** (parents `39a3de54a` and `ca8467003`). The merge also stops in `crates/core/src/sdk.rs`, which is code: the script names it and does nothing. With that file resolved as the real join has it, the script writes `architecture.rs`, `debt_guard.rs` and `LEAVES.md` **byte for byte as 13 did by hand**: the circle 17,947 (the sides had 17,951 and 17,938), `core/actor.rs` in "Stays: kernel".
- **`upbeat-rubin` joined with `shape-stamp-n`** (the pair 5 measured), `upbeat-rubin` as HEAD: written. Circle 17,948 (17,947 and 17,963), `core/came_from.rs` and `core/shape_stamp.rs` into "Stays: kernel", `server/carried.rs` into "Visitor numbers", seven numbers above HEAD's and none above both parents, the guards green.
- The same pair the other way round, `shape-stamp-n` as HEAD: nothing done, because the other side added the row "Stays: look, pure". Join into the side that has the newer page.
- `baf3c25b9`, the second join 13 named, has one parent in this history, so there was nothing to join again.
- The other five pairs of `country-file`, `leads-without-sql`, `shape-stamp-n`, `upbeat-rubin` join clean.

## A guard that says the table differs, proposed and NOT switched on

`leaves_map.rs` already counts every row; `rises` compares the count with the table and reports only `value > limit`. Reporting `value != limit` as well (the table is behind: "lower it, or run `UPDATE_LEAVES=1 scripts/boundary-check`"), and the same for the rows that stay ("Stays: kernel", "Stays: server", which no guard holds today), is about ten lines and costs nothing at run time: the same pass, the same numbers. The circle's guard and `debt_guard.rs` already work that way (`now >= listed`, "it fell: lower the number").

Not built, because every branch under way whose table is behind would turn red at the same moment. If it is wanted: behind a switch that one version turns on (an environment name read by the test, as `UPDATE_LEAVES` is), announced a version ahead, and turned on in the commit of a join right after `join-counts` wrote the table. Until then this script is the only thing that brings a fallen row back.

## What it cannot see

- A number that merged without a conflict and is wrong. If its guard is red afterwards the script says so and puts the files back; it does not count such a number by itself.
- A file whose test program compiles to nothing. A slip of this script's own once wrote an empty `architecture.rs`, and `scripts/boundary-check` stayed green on it; the script now refuses when a number both sides have is missing from what it wrote. The guard itself was not changed.
- Doors and calls are lower bounds (`leaves_map.rs` says so); the script only repeats what the guard counts.
