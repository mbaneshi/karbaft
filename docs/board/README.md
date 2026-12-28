# The project board: ready for a session on the Mac

By the steward, 2026-12-28, at session 5's request. **Nothing on the board was read or changed.** This machine can't reach the project: GraphQL and `users/…/projectsV2` are both refused (403). Everything below comes from GitHub's issues and pull requests; whether an item is on the board, and its old value, must be read on the Mac.

## 1. One contradiction, for the founder before anything is set

"Closed = done" would put 245 issues and 10 pull requests under Done that were not done: 197 deferred, 47 issues and 10 pull requests consolidated into another item, 1 rejected. The founder's own words when approving those closings (27 December): "I would never want a future session to interpret a closed issue as evidence that we built something, abandoned the idea, or decided it was unnecessary."

The steward's proposal: closed means **Done**, except where the label says `closed: deferred`, `consolidated` or `rejected`; those are **Parked**, and the label says which. The built-in workflow can't read labels, so it is right for ordinary closings, and whoever closes something as deferred sets Parked by hand.

## 2. The clicks (only after the answer to 1)

1. Open project 25, then ⋯ (top right), then **Workflows**.
2. **Item closed**: Edit, Status = **Done**, "Save and turn on workflow".
3. **Pull request merged**: Edit, Status = **Merged**, "Save and turn on workflow".
4. **Item reopened**, if it is on: set Status = **Backlog**, because "In progress" is only for the table in `NOW.md`.

Written from `docs/runbooks/github-project-setup.md`; not tried here. That runbook says not to use "Item closed", for the same reason as section 1, so it needs a correction when this is decided. A closed-by-merge pull request may match both 2 and 3: try one before trusting it.

## 3. Today's wrong states, once

[2026-12-28-closed-items.tsv](2026-12-28-closed-items.tsv): every closed item with its new status (column `new_status`).

| New status | Issues | Pull requests |
|---|---|---|
| Merged | | 616 |
| Done | 103 | 44 (closed, content already in `dev`) |
| Parked | 245 | 10 |
| LOOK: closed without merge and without a label | | 33: leave as they are |

Leave an item alone when it already says Released or Live: that is more than Merged. `scripts/gh-project-triage` can't read this file, and it adds missing items to the board: change only items that are already there. **Save number, old value and new value of each change before writing**, and send the list to the steward for the register (#1393).

## 4. In progress and Now

Only the rows of "What each piece serves" in `NOW.md`. Its rows name branches, not issue numbers, so there is no exact list to copy: an item stays only if its pull request's branch is in the table or a row's owner names it. All others that say In progress go to Backlog, all others that say Now go to Next. The two target values are the steward's proposal.

## 5. Parked instead of waiting for the founder (Status = Parked, Gate = none)

- **Named by session 5:** #421 #425 #429 #515 #803 #574.
- **The like, by the steward's reading:** #424 #427 #428 (three more moves of own sites), #474 (foreign sites), #540 (automatic delivery of solutions), #567 (next steps of the sales loop), #570 (clinic sales).
- **Still waiting for the founder, not parked:** #173; the open questions #1398 #630 #621 #615 #605 #330 #265; the launch steps #175 #319 #320; the Cell #807 #808 #809 #810.

**#173 is clean-up:** removing what was kept for going back from the change of 10 December. It deletes copies of data, so it needs the founder's yes to the exact commands. **#237 is neither:** it was a fault check, is finished and closed, and goes to Done.

## 6. The columns Who and Outcome

Not checked, because the board can't be read here. If any item has a value in either, stop and tell session 13. Take the two lines `sel Who` and `sel Outcome` out of `scripts/gh-project-setup` as well, or its next run makes the columns again.
