# Row "Tasks and colleagues' work": moved whole into `work`

31 December 2026, branch `claude/row-work`, with `train/b2` `f34ba46ea` merged in.

## The one difference an owner sees

**A drafted follow-up whose time to be approved has passed no longer makes the task say "waits in inbox".** `leads` answers with
`Read::proposed`, which leaves an expired proposal out. Test `an_expired_draft_is_not_said_to_wait`; one line in the release note.

Two more, not seen by an owner:

- With `work` off the job ends `skipped` (before: `ok`, `changed: 0`), and `work.rules` run by hand is refused with `module.disabled`.
  `karb status` reports neither.
- Within one run, new tasks stand in the order the requests came, not in the order they were stored.

## Where it is

`modules/work/src/pass.rs`: the job `work.rules`, its command, one `Read` for the whole pass. The settings group `task_rules` keeps its name.
`leads.new_since` gives `drafted`. LEAVES: 244 lines, 6 doors, 3 calls at the start; 0, 0, 0 now. The server's file was moved first, unchanged
(`65e957a96`), so history follows it.

The job reads `task_rules` typed (`read.settings`). A stored value that is not JSON or has the wrong shape fails the run (`internal`,
counted as a failure), as before, and is not read as "off". A run by hand now also names the group; before, neither did.

`work.ensure` and `work.close` stay: a signed-in person who holds `work:system` (the owner's `*:*`) can run them through the commands API;
an agent is refused.

## Kernel

Only what was merged in: `m.settings` (`c991fd61e`, claim 28), `read.settings` (`eb2f075e9`, claim 35), `Read::proposed` (`da5a0d3e7`,
claim 32). The row's own commits change nothing in `crates/core/src`. Server lines that name a module: 105 before the branch, 91 now.

## Tests

The four behaviour tests: two assert what they asserted (module off, time gone by). The waiting draft's test keeps its assertions on other
data (a UUID id, an end far off). The test of `work` off is rewritten for `skipped`. Every task and every task event was the same, old
(`d9f7a3ec9`) against new, on invented data, the job's own run among them.

## Old against new, run again with a target folder each

The first comparison built both trees into one target folder and kept no program, so it could not show that two programs ran. Run again:
each tree into its own folder, the same throwaway dump of tasks and task events over invented data, 97 lines each.

| Tree | Program's SHA-256 |
|---|---|
| v0.18.55, `f47975323` | `b97968399335c56c5c32cae578032ee58744dd796dced275025c153572601ac6` |
| `dev` `87636e632` | `4c1cb58388f3e1a0830c0ae899b6db2d0391a9d08102288cf41d100c3f30f40a` |
| `87636e632` with one planted change (a title) | `576fecfcebb91b14f9542f73ae613ba263e9515b90a08f0c61c236672ac57572` |
| `d9f7a3ec9` | `379a031e9fec3a68447b690616ed20d2ddde8d47885c464333879652481ff2c0` |
| `6fb669d93` | `4e9d22a330f90be2260f837686d633e4151d2b2d2f5d0b5e31b56f8450a0b3a9` |

`f47975323` and `87636e632`: no difference. The planted change: 62 differing lines, so the dump sees a change. `d9f7a3ec9` and
`6fb669d93`: no difference.

Why one folder is unsafe: two worktrees get the same file name for a program (`zz_compare-768b4c8bfd9ab53a` for `87636e632` with and
without the planted change), and cargo judges a source fresh by its time, so one tree can be handed the other's program.

## For the row "Dashboard shell"

`web/dashboard/src/routes/crm/FollowUps.svelte` knows `work_task` by name. Not touched here.

## Run

`cargo test -p karb-server --test work_rules`: 11 passed.
