# Branches whose work is already in `dev`

28 December 2026, 03:20 Tehran, session 13, for session 5's question to the founder. `dev` b812767b8. Nothing was deleted.

**Of 694 branches, 405 are proven to hold no work that `dev` lacks. By the rules asked for, 13 could go today; about 260 by the evening of 30 December, because most are younger than seven days.**

| | |
|---|---|
| Proof A: the last commit is an ancestor of `dev` | 334 |
| Proof B: `git cherry` finds every commit in `dev` under another hash | 71 |
| Kept: last commit within seven days | most of the rest |
| Kept: a merge commit in it, which `git cherry` does not look at | 43 |
| Kept: open pull request / NOW.md / Handover line / fixed name | 6 / 2 / 1 / 2 |
| Kept: its last commit would be stored nowhere else, so a hash could not bring it back | 6 (counted without the seven-day rule) |

A branch can have several reasons. **The 281 I named at 03:15 was wrong:** my clone had a cut history. It is 334. The script now refuses such a clone.

- `list.tsv`: what could go. `kept.tsv`: proven but kept, with the reason. `restore.txt`: hash and name.
- Counted forward, if nobody commits to them: 29 December 19:00 about 60, 30 December about 260, 31 December about 300, 4 January about 350.
- "In `dev`" means the change went in. Whether `dev` changed it again later is not looked at.
- Branches that exist only on the Mac are not seen, and neither is a worktree there that still uses one of these.

## Bringing them back

One branch: `git fetch origin 'refs/pull/*/head' && git push origin HASH:refs/heads/NAME`. For proof A the fetch is not needed.
Rehearsed on a throwaway copy with GitHub's pull request copies: the 349 that would go without the seven-day rule were deleted, the copy cleaned of everything unreferenced, and all 349
restored; the list of branches and hashes was identical to before. Not rehearsed on GitHub itself.

## If the founder says yes

Run the list afresh in the same hour, so that a branch used since is off it. Delete by name and hash, so that one that has moved is refused:
`git push --force-with-lease=refs/heads/NAME:HASH origin :refs/heads/NAME`. Who does it is the founder's or session 5's to say; not me.

## So that the pile does not grow again (a proposal, nothing changed)

Switch on GitHub's own setting "Automatically delete head branches" (off today): a branch goes when its pull request is merged, GitHub keeps the commit and offers "Restore branch".
It would have caught 270 of those 349. The rest went in inside a bundle, without a merged pull request of their own; for those session 1 runs `scripts/branches-done` after each bundle
and deletes what it lists, under one standing yes from the founder. The setting is the founder's; an own robot with the right to delete is not needed.
Before switching it on: a pull request that is stacked on a merged one should move to `dev` by itself (`docs/operations/work-plan.md` says so); try it once.
