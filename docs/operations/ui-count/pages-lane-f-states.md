Status 2026-12-28: finished (nine pages use the shared parts; end-users needed no change). Stuck: nothing. Next: take the commits, or leave them out.

# Ten pages: the shared waiting, failed and empty

Branch `claude/pages-lane-f-states`: `63ebcee7c`, then a merge of `claude/common-states`, then one commit per page. No shared component changed. `afbfe60b7` (the queue's badge) is untouched.

| page | commit | change |
|---|---|---|
| inbox | `b88e3496f` | waiting and failed |
| outbox | `3888259ec` | waiting, failed, refused "send again" |
| crm | `d46b5138e` | waiting, failed, empty; refusals in its four dialogs; the draft dialog offers retry when its lists did not come |
| crm/queue | `8b81c1fde` | waiting, failed, row and settings refusals |
| crm/import | `5ed458898` | waiting says so to a screen reader |
| crm/notice | `e34d637f4` | waiting, failed, empty; a refused preview or send is an error line, not a failed-page panel |
| sales | `c3fc9b2af` | waiting, failed, empty; refusals in the deal dialog; the offer section waits with the shared shape |
| sales/numbers | `cf3943f5d` | waiting and failed |
| end-users | none | its states are the shared table's and the empty state already |
| colleagues | `82ec846bf` | waiting and failed; the switch-off dialog shows waiting and offers retry |

Still lines of their own: the inbox's refusals that carry a link, the CSV import's list of failed rows, hints and "sent" confirmations.

Pictures (360 px, light, invented data) in `pages-lane-f-states/`: the two places that look most different. The offer section's waiting shape also differs; no picture.

## Checks

- `npm run check` 0 errors; 1971 unit tests pass (one selector in `queue.test.ts` follows the error line's markup); style lint clean; build passes.
- Browser suite in the CI image: 1046 passed, 10 failed. The same 10 fail on the base (`63ebcee7c` plus common-states), with byte-identical pictures.

## Reference pictures that differ (none changed)

- `sales-desk` 360 and 1280, light and dark (4): from `7c7ef008b` on the base, as `pages-10-lane-f.md` says: today's rows now have their lines, 3 px taller.
- `faq-empty` 360, `posts` 360, `fleet-demos-list` 360, light and dark (6): red on the train before either branch (`common-states.md`).
