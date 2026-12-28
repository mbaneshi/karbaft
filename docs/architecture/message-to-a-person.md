# A message to a person, named by the record it is about

A trial, not for `dev`: the name has to be read by F and allowed by the founder first. Base: `train/v0.18.47` (8cd97d6ab).

Today `leads` and `appointments` call the CRM's code (`karb_module_crm::direct::send_sms`) with a phone number. In the trial they name their
own record, and the kernel finds the number and asks whoever holds the rules for messages. The rules stay in the CRM, where they are.

**"The person's id" is the id of the lead or of the booking.** Neither is a contact of the CRM: a visitor leaves a name and a number, and
no contact is made. A person with one id across modules does not exist in the program, and the trial does not make one.

## What the CRM's sender answers today, and must go on answering

Read from `crm/src/direct.rs`, `said_no.rs` and `outreach.rs` at the base, in the order in which it asks. The first "no" is the answer.
Each row is a case in `crates/modules/crm/tests/message_to.rs`, which runs the old call and the new one on the same site and compares the
answer, the row in the outbox and the row in the CRM's count.

| # | Situation | Answer | Queued | Counted for the day |
|---|---|---|---|---|
| 1 | the number is no mobile of the site's country | `needs_mobile` | no | no |
| 2 | a contact with this number said no, in any spelling of the number | `do_not_contact` | no | no |
| 3 | another contact of the same business said no | `do_not_contact` | no | no |
| 4 | another business that shares a number with that one | `do_not_contact` | no | no |
| 5 | no opt-out line is written | `optout_missing` | no | no |
| 6 | the text with the opt-out line is over 400 characters | `body_too_long` | no | no |
| 7 | quiet hours, in the zone of the settings, else the site's | `quiet_hours` | no | no |
| 8 | the day's cap is reached; drafts and direct messages count together | `cap_daily` | no | no |
| 9 | none of these | the outbox id | SMS, normal form of the number, opt-out line added once | yes, with the asking module's name |
| 10 | the text already ends with the opt-out line | the outbox id | the text as it is | yes |
| 11 | two reasons at once (said no and quiet hours) | the first in this order | no | no |
| 12 | the CRM is switched off on this site | as if it were on: every rule holds | as above | as above |

**Consent is not in this list because the CRM's sender does not ask for it.** It is told only a number. A lead without the tick is
refused by `leads` before the sender is called, and a booking has no such tick. The switch «پیامک سرد» does not count on this path either
(`the_consent_tick_decides_not_the_cold_sms_switch`). Both stay so.

**The log.** The sender writes no event of its own. The outbox row and the count row are its trace, and the asking command writes its own
event (`lead.followup_sent`, `booking.updated`) in the same transaction: all of it is kept or none. The count row holds no number and no
text. Both stay so.

## What is new, because it could not happen before

| Situation | Answer |
|---|---|
| no module of this build holds rules for messages | `no_sender`: nothing goes out; an answer, not an error |
| the record is gone | `gone` |
| the record belongs to another module, or has no phone field, or two | an error: a fault in the program |
