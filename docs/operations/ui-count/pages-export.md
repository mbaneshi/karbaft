Status 2026-12-28: finished for narrow screens, keyboard, light/dark and languages on nine pages; stuck: nothing; next: the common waiting/empty/failed parts.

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

## Left for the common parts (platform audit)
- `NETWORK_ERROR` (`src/lib/api/core.ts`) is Persian in all three languages; every one of these pages can show it.
- Failed and empty places still drawn as plain lines: refused actions inside dialogs (charges, channels, week), "nobody owes", an empty day in the week, "no contacts" in the new conversation, the closed-days list, the send confirmations.
- The charge preview in the new-month dialog has no waiting shape.
