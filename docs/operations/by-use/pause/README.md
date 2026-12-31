# The outbox pauses after a send without an answer: by use

**Verdict (steward worker 2, 31 December 2026, 10:14 UTC): IT HOLDS, and without a silence it is THE SAME.** New `99ce2aaa4` (`train/4`), old `326b4775d`. Two programs by `scripts/by-use`:

| | Commit | SHA-256 of the program | `karb --version` |
|---|---|---|---|
| old | `326b4775d` | `eb643ac972870c8b5526d457c29f8903146732c7eb46b3ccbebb71099c6b82f4` | 0.18.57-181-g326b4775d |
| new | `99ce2aaa4` | `41ed17a686681628ce7517329228438225d76e8eac2cbdb93eb96bb058c35ab6` | 0.18.57-247-g99ce2aaa4 |

Bale and Kavenegar are stand-ins on the same machine: no key, no address outside, no message to anybody. The clock of each program is moved (`clock.c`), so that half an hour takes seconds.

## Without a silence: the same

The same 84 sends to the gateways, in the same order. Of the 1,452 lines written down 0 differed in the first run; in the second 4 did, all of one moment: the look at one program fell just before its second send, at the other just after it (both sent at the same hundredth of a second). The scenario now looks when all is at rest, and that part, run once more by itself (`CALM_ONLY=1`), gives 0 of 1,452.

Bale and SMS each: taken; refused; "too long"; 401 and 403; 429; 500 up to the sixth and last try; 502; 503; well again; sent again by hand, twice. What the gateway was sent, the rows, and the owner's list.

## In a silence, on the new program

| Asked | Seen |
|---|---|
| Twelve wait, the gateway takes and answers nothing | one is spent in the first half minute (**the old program: five**), SMS goes on beside it |
| No reply, a hang, a 504, a reply cut off, one after the other | the next goes out after 1, 2, 4, 8, 16, 30 and 30 minutes, never sooner by the gateway's own clock: 72, 135, 255, 496, 975, 1,815 and 1,815 seconds |
| "Send again" by hand in the pause | it waits like the others |
| Well again | at the pause's end all that waited goes out; none twice, but the one sent again by hand |
| A clear answer, a refusal too | the count begins anew at 1 minute, the next ones follow at once |
| 503 in between | tried again later, not given up; the count stays (the next pause is 2 minutes) |
| The clock set back by two hours, by 30 minutes | the pause is not believed, it ends at once; one queued before that is not lost, it goes when its time comes |
| Set back by 25 minutes in a pause of one | it ends after 26 minutes, under the 30 |
| A restart in the pause | it is forgotten: one more is spent, not all |
| SMS silent | one is spent, Bale goes on; **a sign-in code goes out in the middle of the pause** |
| The owner's list, at six moments | the same as what the gateway saw: "may have arrived" for these alone, a refused one not, the right number waiting |
| At the end, 44 messages | each sent, refused or "may have arrived"; none waits, none lost; the gateway took each once |

The rules are those of the second whole run; all 44 hold. Two of my own measures were wrong in the first: one began to count a pause too late, one looked for old messages by their text, which is emptied after some days. Neither was the program.

## Seen beside it; both are the same before the change

- **A Kavenegar reply that is cut off or is not JSON** is written down as failed, not as "may have arrived", though the message may have gone (read in the code of `providers/kavenegar`; Bale's is right). SMS is parked.
- After the clock is set back, what was queued before waits as long as the clock went back.

## Not asked

The real gateways · two SMS providers sharing one pause · SMSGate and Mellipayamak · the page that shows the list (its answer was read, not its picture).

## Again

```
cc -shared -fPIC -O2 -o /tmp/clock.so docs/operations/by-use/pause/clock.c -ldl
CLOCK_SO=/tmp/clock.so scripts/by-use <old> <new> --features=leads,shop,studio,cad --dashboard=none \
    -- python3 docs/operations/by-use/pause/pause.py
```

About eleven minutes; the two programs run beside each other. It needs `docs/operations/by-use/files/files.py`.
