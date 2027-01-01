# The door asks a person

Some commands reach outside, move money or erase. The page that has the button used to be the only place that asked "are you sure". Now the command says what it does, and the door asks. F's shape, 30 December 2026.

## What a command says

`Command::EFFECT`, in `core::sdk` as `Effect`:

| Value | On the wire | Meaning | A person is asked |
|---|---|---|---|
| not said | `null` | nobody has decided yet; works as before | no |
| `Inside` | `inside` | this site's own records only | no |
| `Outward(OnceBy)` | `outward` | someone outside gets something | yes |
| `Money(OnceBy)` | `money` | money moves | yes |
| `Erases` | `erases` | something is gone for good | yes |

`Outward` and `Money` cannot be said without what stops the same thing from happening twice, `OnceBy`:

| Value | On the wire | What holds |
|---|---|---|
| `Version(field)` | `{"version": "<field>"}` | the version the person saw, in that input field; checked inside the write, moved on by the run |
| `Key(field)` | `{"key": "<field>"}` | a key of its own in that input field, stored. The window makes it **when it opens**, not when the button is pressed. The same key with another input is refused |
| `State(sentence)` | `{"state": "<sentence>"}` | the state the command finds inside its write, such as "already sent". Nothing to send |

The lock is in the command's write, not in the confirmation: two requests at one moment carry the same confirmation. The field of `Version` and `Key` must be a required input, or the program does not start. That a lock really holds only a test can say: `crates/server/tests/once_lock.rs` sends each such command twice in a row and twice at once with one confirmation and expects one effect. A new command without a sample there makes it red.

`GET /v1/commands` carries both as `effect` and `once`. A page drawn from a document may not press a command that has not said its effect.

## The two calls

**1.** `POST /v1/commands/{name}` with the input, as always. The permission, the callers and the input are checked, then the command's `dry_run` is asked. Nothing runs. Answer, `409`, `application/problem+json`:

```json
{
  "type": "/errors/command.confirmation_needed",
  "code": "command.confirmation_needed",
  "title": "Conflict",
  "status": 409,
  "detail": "this action needs the person's confirmation",
  "preview": { "before": null, "after": { "channel": "bale", "handle": "@example", "text": "…" } },
  "confirm": "9f2c…"
}
```

`preview` is what the command says it would do now, by convention `before` and `after`; its keys are the command's own. `confirm` is 64 characters, opaque.

**2.** The same request with the same body and one header more: `x-karb-confirm: <confirm>`. The door asks `dry_run` again. The same: the command runs and answers as always. Different: `command.confirmation_needed` once more, with the new `preview` and the new `confirm`. The window shows the new text and asks again; it must not send by itself.

A `confirm` belongs to one person, one command, one input and one preview. Another person's, or one for another input, is answered like none at all.

`command.no_preview` (`409`): the command must be confirmed and cannot say what it would do. It does not run.

Every other error comes as before, on either call, for example `validation.failed`.

## Who is asked

Only a person. An assistant's call becomes a proposal, and approving it in the inbox is itself the confirmation: the inbox shows the same preview. A command that says an effect and has no preview is not approved there either (`command.no_preview`). A command with an effect that an assistant could run by itself (`Auto`) does not start the program. A job is not asked.

**Condition before the first command that moves money is switched on** (F, 31 December): between the look at the card in the inbox and the approval, the preview can change, and the inbox does not notice that yet; the window does. The approval must carry the `confirm` of what was shown, judged in `decide` under the same lock. If it has changed, nothing runs and the new text is shown.

## What it does not do

- It stops a page that forgot to ask or showed something old. It does not stop somebody who sends both requests on purpose.
- Nothing is stored, so a `confirm` can be used again as long as the preview is the same. It is not the guard against a second press: `OnceBy` is.
- A command may refuse before the question. The send of a post names the post's version: when its text was changed in another tab, the owner reads "the post has changed; look again" and presses twice more. The window's own sentence, "what would be sent has changed", comes when the preview changed and the input did not, such as another channel (tried by session 15, 31 December).
- Between the second `dry_run` and the run there is a moment. What must not change in it, the command checks itself, inside its write (a version, as `content.post.send` does).

## For whoever adds an effect

- Its preview shows an earlier try, with its time, as `before`, so that one confirmation is for one try.
- Give the command a `dry_run` and, unless it only erases, a `OnceBy` first, with its sample in `once_lock.rs`. It must not contain what changes with the clock, or the person is asked for ever.
- The command and its page come in one merge: from then on the old page is answered `409`.
- Code of the server that runs the command for a person outside this door is refused too, until it asks. That is on purpose.
