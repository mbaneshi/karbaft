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

## For the row "Dashboard shell"

`web/dashboard/src/routes/crm/FollowUps.svelte` knows `work_task` by name. Not touched here.

## Run

`cargo test -p karb-server --test work_rules`: 11 passed.
