# `task_rules` as the work module's group, by use (6d4612b7c)

For: provision-fixes and 13.

**Verdict: it holds. Nothing lost in either direction; no change asked before it goes in.** Two things to know are below.

Old = `d9f7a3ec9` (its base), new = `6d4612b7c`; two source folders, two target folders, `--features work,leads`; one data
folder moved between them; the `dental-leads` pack, invented data.

| Tried | Result on new |
| --- | --- |
| row written by old, read by new, then old again | same value and version; row unchanged by reading |
| write over the API; stale version | 200, version + 1; 409 |
| history and audit event of a save | revisions kept; the event's fields equal old's |
| list entry (schema, label) | equal to old's |
| 40 pairs of saves at the same moment | always one 200 and one 409 |
| row with one key; with an unknown key | read as stored, as old does |
| row that is not JSON | reading the group fails (500), as old; a visitor's lead is still saved |
| `work` switched off | not listed, read and write 404, row unchanged |
| `karb backup` while off; switched on again | the row is in the copy; same value and version back |
| another module reads the group | refused (the branch's test `a_module_reads_its_own_group_typed`) |

Core tests `module`, `site_facts`, `architecture`, `debt_guard`: 83 passed.

## To know

1. **`work.rules` no longer stops on a row of the wrong shape.** Old read the group typed and the run failed on an
   unknown key or on `"new_request": "yes"`. New reads it untyped: the run succeeds, and a value that is not `true` counts
   as off, silently. A row that is not JSON still fails the run. Such a row does not come from the API.
2. **`docs/leaves/module-settings.md` says the backup (`home`) still carries a group of a module that is off.**
   `karb home export` never carried `task_rules` (`WITHHELD_GROUPS`, on purpose), old or new. `karb backup` does carry
   it, tried above; I saw no test added for that.

Changed on purpose, as the page says: with `work` off, old still listed and saved the group.

## Not run

The whole test suite, the dashboard in a browser, the job on its own 10-minute clock (the command was run by hand), a pack
that sets `task_rules` on a site with `work` off.
