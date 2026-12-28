# The project board: one list for a session on the Mac

By the steward, 2026-12-28, for session 5. **Nothing on the board was read or changed.** From the cloud the project can't be reached: GraphQL and `users/…/projectsV2` are both refused (403). Done here is everything that needs only issues and pull requests; the rest is this list, in order.

| # | Step on the Mac | Ready here |
|---|---|---|
| 0 | **First, decided on 28 December at 18:17:** the 255 to Parked, with `docs/board/set-parked`, section "The 255" | [parked-255.tsv](parked-255.tsv) and the script |
| 1 | The founder's clicks in the browser | section "Clicks" |
| 2 | Read every item with its number, Status, Horizon, Gate, Who and Outcome, and save it as a file. This is the way back | nothing: only the Mac can |
| 3 | Set the status of the other closed items that are on the board | [2026-12-28-closed-items.tsv](2026-12-28-closed-items.tsv), column `new_status`, as of v0.18.37 |
| 4 | Set the parked ones: Status = Parked, Gate = none | section "Parked" |
| 5 | "In progress" and "Now": only what the table "What each piece serves" in `NOW.md` names | section "In progress" |
| 6 | Look whether Who and Outcome are empty on every item. If one isn't, stop and tell session 13. If all are, delete both columns, and take the lines `sel Who` and `sel Outcome` out of `scripts/gh-project-setup`, or its next run makes them again | nothing: only the Mac can |
| 7 | Send the steward number, old value and new value of every changed item, for the register (#1393) | |

Rules for all steps: change only items that are already on the board (`scripts/gh-project-triage` adds missing ones, so don't use it here), leave Inbox and Backlog unsorted, close nothing, change no issue text. An item that says Released or Live stays: that is more than Merged. Never use `--force-statuses`: it empties the status of every item.

## The 255

The founder said yes on 28 December at 18:17 (`NOW.md` on `supervisor`, question 15): the 255 items that were closed and not done (197 deferred, 57 taken into another item, 1 rejected; 245 issues, 10 pull requests) get Status = Parked. Nothing is closed or deleted. Compared with GitHub the same evening: the list is still exact, number by number.

**Not done yet:** this session can't reach the board (403, tried again after the yes). On the Mac, from this folder's branch:

```bash
docs/board/set-parked
```

```bash
docs/board/set-parked --apply docs/board/before-255.tsv
```

The first says what would change. The second writes every value from before into the file, then changes. It stops at the first item that is open again, has another label, or says Merged, Released or Live. `--undo docs/board/before-255.tsv` sets back what it changed. Tried on an invented board only: change, stop, and back to the same values; never on the real one. Please commit `before-255.tsv` afterwards and send the last line.

## Clicks

1. Project 25, ⋯ at the top right, **Workflows**.
2. **Item closed**: Edit, Status = **Done**, "Save and turn on workflow".
3. **Pull request merged**: Edit, Status = **Merged**, "Save and turn on workflow".
4. **Item reopened**, if it is on: Status = **Backlog**.

Written from `docs/runbooks/github-project-setup.md`, not tried. The workflow can't read labels: whoever closes something as deferred sets Parked by hand. A merged pull request may match both 2 and 3: try one first. The runbook advises against 2, so it needs one corrected line once this is decided.

## Parked

- **Named by session 5:** #421 #425 #429 #515 #803 #574.
- **The like, by the steward's reading:** #424 #427 #428 (more own sites), #474 (foreign sites), #540 (automatic delivery), #567 (sales loop), #570 (clinic sales).
- **Stay "waiting for the founder":** #173 (clean-up that deletes copies of data, so it needs a yes to the exact commands); the questions #1398 #630 #621 #615 #605 #330 #265; the launch steps #175 #319 #320; the Cell #807 #808 #809 #810.
- #237 is finished and closed: Done.

## In progress

The table names branches, not issue numbers. Read on 28 December, 08:42: of the open pull requests only #1420 (v0.18.38) stands on a branch that `NOW.md` names, and of the issues #670 (the interface) is the one it works on by name. Everything else that says In progress goes to Backlog, and everything else that says Now goes to Next. Both target values are the steward's proposal. Read the table again on the day: it changes by the hour.
