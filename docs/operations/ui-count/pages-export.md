Status 2026-12-28: finished, the nine pages use the shared waiting, failed and empty parts; stuck: nothing; next: taking the commits into a version.

# Appointments, charges, channels, content/week: repairs

Base `train/v0.18.39` (`927426c56`). One commit per page; the second charges commit is a test that belongs with the rent month. No shared component changed. Pictures (before and after, Persian, light, 360 px, invented data) are in `pages-export/`.

## Checked on each page
- 360 px, with invented names that have no place to break: nothing sideways. One test a page, `web/dashboard/e2e/narrow-<page>.spec.ts`, except settings.
- Light and dark, main view and the dialogs or tabs opened: axe finds nothing.
- Persian, English, Portuguese: no Persian text on the English or Portuguese pages as drawn with answers from the server.
- Keyboard: every control is a native button, link or field (read in the code and axe; not tabbed through by hand).

## What changed
| page | change |
|---|---|
| appointments | long names wrap |
| appointments/all | long names wrap in the phone cards |
| appointments/closed | long names wrap |
| appointments/settings | none needed |
| charges | long names wrap; expenses and leases show a skeleton while waiting and the error panel with retry when refused, never "nothing here"; retry also reloads the month |
| charges/setup | long pasted names wrap |
| charges/unit | long line titles wrap |
| channels | long names and messages wrap; empty send log and empty thread use the empty state |
| content/week | long titles wrap |

## Shared waiting, failed and empty parts
Brought in after `9469aaa79` by merging `origin/claude/common-states` (no rebase), then one commit per page, so a version can take the repairs above without these. No shared component changed. Pictures: `pages-export/states-*`, only where the look changed.

| page | change |
|---|---|
| appointments | day, bookings per doctor and the booking form use `LoadState`; the form shows waiting for services, offers retry when they do not come, and says "none" only after the answer |
| appointments/all, closed, settings | `LoadState` and `ErrorLine` in place of hand-made chains; looks the same |
| charges | "nobody owes" and leases through `LoadState`; the month preview has a waiting shape; a refused reminder is an error line |
| charges/setup, unit | `LoadState` and `ErrorLine`; looks the same |
| channels | send log, conversations and contact search through `LoadState`; a failed search shows the error and retry, not "no contact"; a refused reply or new conversation is an error line |
| content/week | refused actions are error lines; week, empty day and publish preview use `LoadState` |

## One date field
The three appointments places that had their own day, month and year lists (the day view, the booking form, closed days) use the kit's `DatePicker`, which is already on this branch; nothing was brought in from `claude/form-by-schema` (`696ebd727` is where the idea is noted). The stored value is the same `YYYY-MM-DD`; `src/routes/appointments/storedDate.test.ts` moves an existing booking and checks it. Closed days: past days cannot be picked, "until" cannot be before "from", and "until" can now be cleared. Pictures: `pages-export/dates-*`, 360 and 1280.

## Still plain, on purpose or for later
- The top bar cuts a long business name at 360 px with no "…" (`web/dashboard/src/lib/components/frame/AppShell.svelte:130`: `.brand` is `inline-flex`, so `text-overflow: ellipsis` does not reach the text). It is shared, so it is not changed here; the charges pictures use a shorter invented name and do not show a repair.
- `NETWORK_ERROR` (`src/lib/api/core.ts`) is Persian in all three languages; every one of these pages can show it.
- Success confirmations ("sent") stay plain status lines: there is no shared part for them.
- Hints and warnings that are not states stay as they are: "pick a service", "pick a conversation", no posts or channel in the week (with their links), booked days and hour conflicts, a refused row in setup.

## Run
With `dev` (`67052936f`) merged in: `npm run check` 0 errors, 1,972 unit tests passed, browser suite in the container 1,064 passed and none failed; no reference picture changed. The six failures seen earlier came from the base lacking `05900866`. None of the pictures here shows the search hint that commit shortened.
