# Joining branches that conflict only in counted numbers

Asked by 5 on 2026-12-28, for the one who joins (13). Scripts: `scripts/join-counts`, its test `scripts/test-join-counts`.

## What it does

In a checkout where `git merge` has stopped, `scripts/join-counts`:

1. reads every conflict. All of them must be a counted number: `LINES_IN_A_CIRCLE` in `crates/core/tests/architecture.rs`, or rows of the table in `docs/architecture/LEAVES.md` with the same rows and the same "where it goes" on both sides. Anything else: it does nothing, names the file and line, exit 2.
2. counts again on the joined tree with the counters as they are: `UPDATE_LEAVES=1 scripts/boundary-check` writes the table, and the circle's guard says its own count, which is written into the constant. No side's number is taken.
3. compares each guarded number with its ceiling: the number in `HEAD`, plus for each joined branch what that branch declared since it left `HEAD`'s history, either the rises in its `Raises: NAME old -> new: why` lines or, for a number of lines, its claims in `crates/core/line-budget`, whichever is larger. Above the ceiling it is red, says by how much and which branch, and puts the files back as the merge left them, exit 1.
4. runs `scripts/boundary-check` once more on the result. A red check there is a finding about the join: red, files put back.
5. prints the numbers and the `Raises:` lines the merge commit needs. It does not stage, commit, merge or push.

No counter and no guard is changed; the script only calls them. It needs `rustc`, not cargo, and takes a few seconds.

## How "declared" is read

5's rule was "at most the parent's number plus what the joined branches declared in crates/core/line-budget". A claim file counts kernel lines only, and `LINES_IN_A_CIRCLE` and a row's doors are raised on a branch with a `Raises:` line, not with a claim. So a branch's declaration for a number is the larger of the two, not their sum. If only claims should count, it is one line in `main` (`mine = ...`); say so.

## The test

`scripts/test-join-counts` makes a throwaway copy of the checkout and three joins, counted by the real counters (27 s here):

| Join | Made up | Expected, and so it is |
|---|---|---|
| numbers only | two branches add 3 and 5 lines to the kernel, each with its claim and its `Raises:` lines | exit 0; the circle and the row are the base's number + 8; the guards are green; nothing staged, the merge not ended |
| numbers and code | the same, and both change one line of code | exit 2; the file of code is named; no file touched |
| a rise nobody declared | the second branch adds 5 lines with no `Raises:` line and no claim | exit 1; "5 too many"; the branch is named; every file as the merge left it |

## On the four real branches (tried in a throwaway copy, nothing pushed)

`country-file`, `leads-without-sql`, `shape-stamp-n`, `upbeat-rubin`: five of the six pairs join clean. `upbeat-rubin` with `shape-stamp-n` stops in `architecture.rs` (the constant, 17,947 and 17,963) and three times in `LEAVES.md`. The script does NOT resolve that pair, and says why:

- line 31, the row "Booking": numbers only. Its case.
- line 43: the table, where one side has a row the other has not ("Stays: look, pure"). A row that exists is not a count.
- line 111: the lists under the table that say which files stand in which row ("Stays: kernel" with `core/actor.rs` on one side and `core/came_from.rs` on the other, and the new row's list). That is the map, written by hand, not a number counted from the code.

So the measured pair conflicts in more than counted numbers, and by 5's own condition the script stops there and names lines 43 and 111. Once the one who joins has merged the map by hand (both sides' files in their rows), the conflicts left are the script's case.

What would cover this pair too, not built because it is not counting: a three-way merge of each row's file list as a set (a file added on either side is in, removed on either side is out), with `leaves_map` as its guard (red when a file stands in no row or in two), and a row added on one side taken as it is.
