# The cancel link at its limit says that nothing changed · `claude/row-cancel-limit-words`

On `claude/row-booking-code-b`. G's wish; for the founder to see first, it holds
nothing up. Picture: `docs/handover/pictures/cancel-link-limit.png` (fa, en, pt;
invented site and number).

Whoever presses "cancel" too often in ten minutes reads one sentence more, and
the site's telephone where a contact block has one (no number: the sentence
alone):

| | |
|---|---|
| fa | این بار چیزی در نوبت شما تغییر نکرد. اگر عجله دارید، تماس بگیرید: … |
| en | Nothing about your appointment was changed this time. If it is urgent, call: … |
| pt | Desta vez, nada foi alterado na sua marcação. Se for urgente, ligue: … |
| ar | لم يتغيّر شيء في موعدك هذه المرة. إن كنت على عجلة، اتصل بنا: … |

"This time", because an earlier press may have cancelled it: "your appointment
has not been changed" could be untrue then.

No overflow at 320 and 390. Run, green: `booking_flow` (one new test),
`booking_language`, `portuguese`, `boundary-check`, clippy.
