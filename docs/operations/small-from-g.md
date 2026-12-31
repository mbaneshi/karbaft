# Small and "for later" items from G's answers, by dashboard page

From `docs/answers-g.md` at `e819cfd63`. **★ = worth an hour, to my eye; 5 chooses.** Not checked against today's `dev`: some may be mended already. Three points for session 5 are not written here.

## Every page, the frame
- ★ Every draw of a screen document asks for all of `/v1/views`; keep it once per opening of the dashboard.
- With the late pieces on, a first visit that opens a page directly costs about 122 KB more. To settle before a switch is on for everybody.
- A page loading just as the programs change places may hear the new one first and never say it is old. Rare; leave.
- The newer-program sentence is out of sight far down a long page. G: leave.

## Studio
- After "later" the sign-in window comes back at the next letter (it saves by itself).

## Translations
- ★ Save A, go to B, come back to A before the save is done: it says saved, and A shows its old words until opened again.

## Appointments
- ★ One test missing: the same patient and time with another service must not be told "booked".
- Near midnight, a place in another time zone: says "this one was not" though it was; a second press books twice. Enough for now.
- A booking whose reminder cannot go (a bad number) is shown nowhere; say it on the day's board.

## Record pages drawn from documents
- ★ After "try again" the page head keeps the general word, not the record's name.
- The head can show the name you saved although someone else has changed it since.
- ★ A read that failed is kept, so "try again" asks nothing.
- A test should hold that the shop settings' document keeps `keep` (without it a delete button returns).
- Pressing a list row goes to the first button the person may see, so another place for someone without that right.
- ★ A reader without the right to write sees "show to the buyer" (today's page too); the server refuses, one repair in `Seen.svelte`.

## Screen documents and pieces
- The two late pieces live in `lib/view` and reach back into `routes/crm` and `routes/charges`.
- `recordRules.test.ts` reads `.svelte` files only; add `.ts`.
- One test would catch a sure duplicate let through on the rent import.

## Sales, gallery, pictures
- ★ Portuguese names missing: two sales labels, and two catalog entries in the gallery.
- Six reference pictures (posts, faq-empty, fleet demos at 1280) still show the old search sentence and stay green.
- The `phone` line in `ReportPanel.catalog.ts` still says every table turns into cards.
