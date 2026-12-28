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

## How it looks

```rust
// in a command of booking
tx.message_to(ctx, "booking", &booking_id, &text).await?      // Ok(outbox id) or Err("quiet_hours")
db.may_message(read.conn(), now, "booking", &booking_id, &text).await?   // the same answer, nothing sent
// in the CRM, once
m.message_rules(direct::Rules);
```

- The number is the record's one field with `x-type: phone`; a module says nothing more. A record with none or two is refused.
- The module's own name goes into the CRM's count by itself.
- The way is SMS, as today. A record that also holds a Bale chat could be sent there later without a change in the asking module; nothing
  of that is here.

## What it changes in the numbers

| | before | trial |
|---|---|---|
| crates that name another module's crate | 11 | 9 |
| modules that depend on the CRM's crate | 3 | 1 (`channels`) |
| names in `core::sdk` | 93 | 94 (`MessageRules`, used by the CRM alone) |
| ways to register | 16 | 17 |
| kernel lines | 43,302 | 43,440 |
| lines in the circle of areas | 17,942 | 17,961 |
| storage type named in modules | 302 | 304 (the CRM's two new functions) |

**The dependence is not gone, it is no longer in the code.** Booking and `leads` still need rules to exist. Without the CRM in the build
they would send nothing (`no_sender`), and the approval of a booking would be refused with that code. Nobody can meet it today, because
every build holds the CRM. Before one is made without it, the code needs words in the inbox, and it has to be decided whether an approval
without a message is then allowed.

## Left for `channels` (row 2 of the ties)

It sends to a contact of the CRM, over SMS or Bale, and an answer to someone who wrote first follows looser rules (no quiet hours, no
cap, no opt-out line). So it needs two things this trial does not have: a record of another module as the target, and "this is an answer".
Reading a contact's name is F's named read.
