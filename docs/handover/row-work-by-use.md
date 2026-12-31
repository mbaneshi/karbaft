# Row "Tasks and colleagues' work": run by use, old against new

31 December 2026, by m1. New: `claude/row-work` `ecb2a75e7`. Old: `train/b2` `ecb8cdad3`.

**Which head.** The scenarios ran on `ecb2a75e7` against `ecb8cdad3`, not yet on `6fb669d93`, today's head.
Read, not run: from the one to the other the program changes in two places. `registry.rs`: the named reads hold the gate weakly
(train B's repair, `f34ba46ea`). `pass.rs`: a stored group that does not read says "settings group task_rules" in its error, and still
fails the run. Neither touches an answer below, except that error text (see "Differs as announced").

**Verdict: it can go in. One difference is not in the commit's list and needs a yes (finding 1); one is small (finding 2). No task is lost, made twice or closed wrongly.**

Two folders, two target folders, the same scenario file in both, made-up data, ids and times now numbered.
2,300 lines of answers, tasks, settings and event log on each side; 57 lines of the diff differ (both sides counted), all of them named below.

## Findings

1. **With `work` off its settings are closed (new, not in the commit's list).** Before: `task_rules` stood in `/v1/schema`, `GET` gave it, `PUT` saved it.
   Now: not listed, `GET` and `PUT` answer 404 `settings.unknown_group`. The stored row stays, and comes back unchanged with the module.
   This is what the kernel does for every module's group; it only has to be accepted, as "skipped" was.
2. **A stored time zone that is not JSON stops the pass** (`the stored zone`, no task made). Before, the zone came from the config and the pass ran.
   The start writes that row again from the config, so it lasts until the next start at most. An unknown zone name is no problem on either side.
3. **Better: a broken request older than seven days no longer stops the pass.** Before, one such row failed it every time. A broken request of the last seven days still fails it, in both.
4. Small: `module.toml` still says "the server runs them until the row moves".

## Differs as announced

- An expired follow-up is no longer said to wait in the inbox.
- `work` off: the job ends `skipped`, 0 failures, `karb status` healthy; by hand `module.disabled`.
- Within one run the new tasks stand in the order the requests came.

Follows from the move: the job's module is `work`, not `kernel`; `/v1/modules` lists the group under `work`; two error texts in the log lost "stored settings corrupt:".

## The same on both sides

| Tried | How |
|---|---|
| A request waiting | seven days to the second, a time ahead, no status, every status; answered, gone, answered and back; the day turning at midnight in Tehran |
| Bookings to confirm | nine statuses, no status, a provider that is gone, the count following the day, all confirmed, one more after that, a day that came, days passed unnoticed |
| A waiting draft in the title | two drafts of one request, a draft of another command, ids that are no id, decided, input gone, input that is not JSON |
| Tasks changed by hand | title, state, day, person and rule edited, a task deleted, tasks without subject, key or state, a task older than its request |
| Settings over the API | saved and read back, conflict, wrong type, unknown field, empty, one rule off while its task is open, both off |
| `leads` off, `appointments` off, both | nothing made, nothing closed; on again: caught up |
| A broken stored row of settings | eleven values, with the job's outcome and failures, and `PUT` over it |
| Broken country, currency and language rows; broken booking, provider and task rows | same result |
| Site in Persian, English and Portuguese | the task titles are Persian in all three, before and now; the brief's line and the label the same |
| Three passes at once, twelve rounds | same tasks, none twice, no failure |
| 400 random steps over many days, modules switched on the way | every answer, task and event |
| A site of the old version opened by the new, and back | settings kept, one job row, same tasks |
| Who may run it | person, agent, visitor, odd input |

## Speed

One pass that changes nothing, build without optimisation, median of 7: 100 open requests 23 -> 36 ms, 1,000: 1,660 -> 350 ms, 5,000: 43,700 -> 1,860 ms.

## Not tried

A site whose plan does not hold `leads` or booking (locked, not switched off) · a release build · the dashboard's pages in a browser · the whole test (22 parts).
The scenarios, with how to run them: [`row-work-by-use.rs`](row-work-by-use.rs).
