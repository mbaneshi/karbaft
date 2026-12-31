# A booking whose reminder did not go: who is told

By m2, for F, before any code. Wished for by G and F, and asked for by 5 and the steward on 31 December 2026. **Nothing here is built.** Read in the source; the numbers are of made-up rows.

## What happens today

The hourly pass (`appointments.due`) sends tomorrow's reminders in the evening. A booking it can't write is left out, and the others get theirs. That one is said in two places nobody looks at: the job's answer (`skipped`) and the server's log. So the patient isn't reminded, and the practice doesn't know.

Three more are passed over without even that. `remind_one` answers "nothing to do" for:

- a booking with no phone number in it (old rows);
- a booking whose own switches can't be read;
- a day that is no day, so it is nobody's "tomorrow".

No command of ours writes any of these rows. An old version, an import or a hand in the database may.

## The shape: ask what did not happen, not what is broken

What matters to a practice is one thing: **this patient should have had a reminder by now and has not.** That can be asked of the booking itself at any time, whatever the reason:

> booked or confirmed, still ahead, its reminder switched on or its switches unreadable, `reminded_at` empty, and the hour its reminder was due is more than **two passes (2 h)** ago.

- **No table, no new field, no list of broken rows.** The pass doesn't have to tell anybody; a pass that failed as a whole, or a server that was off that evening, shows too, and rightly.
- It ends by itself: the row is mended and the next pass reminds, or the time of the booking has come.
- One function in booking (`overdue`), used by all three places, so that they can't say different numbers. The due hour comes from the same code the pass asks (`reminder_hour`, `is_eve`), moved into a function of its own and not written twice.

## Where a person looks

| Place | What it says | What it touches |
|---|---|---|
| **1. The day's list** (`/appointments`) | On that booking's own line, where "یادآوری: فرستاده شد" stands today: **"یادآوری: فرستاده نشد؛ پرونده را باز و ذخیره کنید"**, with a link to its own form | `staff.rs`: `ReminderLine` gets the reason `overdue`; it has reasons already (`no_texts`). One phrase in three languages. The staff see the booking they may see anyway, so no name goes anywhere new |
| **2. The morning brief** | **"۲ نوبت امروز یادآوری نگرفت"**, linked to the day's list. No line when there is none | `owner.rs`: a second `WaitingCount` beside "نوبت امروز", with a number and a fixed key, as every line of the brief. It leaves the site by SMS or Bale, so it can hold no name by its shape |
| **3. The inbox** | **One** item for all of them, not one each: "یادآوریِ ۲ نوبت نرفت", from the evening on | A new `InboxSource` in booking, as the crm's. Its number is in the inbox's notice too, which a job sends the owner |

**My proposal: 1 and 2 now, 3 only if F or the founder wants the owner told in the evening.** With 1 the desk sees it on the evening before, on tomorrow's list, when somebody can still call. With 2 the owner hears it in the morning. The third is the only one that reaches a phone in the evening, through the inbox's notice. But that notice says "N things wait for your **decision**", which this is not, and it goes out once in 24 hours at most, so a waiting draft may have used it up.

## What it doesn't do

- It names no reason. "Two values for one field" helps nobody at the desk; open it, look, save.
- It doesn't mend a row, and sends nothing late by itself.
- A hold that isn't released (the other work of the pass) blocks a slot, and nobody is told of that either. The same shape would do: `held`, and its end more than two hours ago. Not in this piece unless F says so.
- A booking whose `status`, `start_at` or `local_date` itself can't be read is in no day's list and can't be asked about. The rule in the retention page takes it two years after it was made. A line for those would need a look through all bookings; I would leave it.

## What it touches

| | |
|---|---|
| Kernel | nothing, and no new name of the sdk |
| Stored data | nothing |
| Rights | `booking:read`, as today |
| Files | `appointments/src/due.rs`, `staff.rs`, `owner.rs`, `sql/due.rs`; the dashboard's `appointments/messages.ts` and its two languages, `data.ts`, `+page.svelte` |
| Counts that may rise | one SQL line; `shapes.txt` (a new value in a text, no new field) |
| Cost | one question on the day's list and one in the brief, by the index the pass uses; to be measured with 6,000 bookings before it is called done |

About 60 lines and the tests.

## Tests, before the code

1. Each odd kind (two phones, no phone, unreadable switches): not said before its hour and two passes, said after, gone when the row is saved and the pass has run.
2. A sound booking is never named: reminder off, reminded, too early, approved this evening (its message stands for the reminder), booked after the reminder's hour for tomorrow.
3. The pass didn't run at all: all of tomorrow's are named, and none after the next pass.
4. The three places say the same number.
5. Planted: the hour not asked, the switch not asked, `reminded_at` not asked. Each red.

## Questions for F

1. The question "what did not happen" in place of a list of what was left out: yes?
2. The fifth case of test 2: somebody books at 21:00 for tomorrow at a practice that reminds at 18:00. Today the next pass reminds them within the hour. So two hours after **the later of** the due hour and the booking's making. Is that enough?
3. Only 1 and 2, or the inbox too?
4. The hold that isn't released: in this piece, later, or never?
