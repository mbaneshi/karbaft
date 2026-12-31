# The door asks a person

Some commands reach outside, move money or erase. The page that has the button used to be the only place that asked "are you sure". Now the command says what it does, and the door asks. F's shape, 30 December 2026.

## What a command says

`Command::EFFECT`, in `core::sdk` as `Effect`:

| Value | On the wire | Meaning | A person is asked |
|---|---|---|---|
| not said | `null` | nobody has decided yet; works as before | no |
| `Inside` | `inside` | this site's own records only | no |
| `Outward` | `outward` | someone outside gets something | yes |
| `Money` | `money` | money moves | yes |
| `Erases` | `erases` | something is gone for good | yes |

`GET /v1/commands` carries it as `effect`. A page drawn from a document may not press a command that has not said its effect.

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

Only a person. An assistant's call becomes a proposal, as its autonomy says, and approving a proposal in the inbox is itself the confirmation: the inbox shows the same preview. A job is not asked.

## What it does not do

- It stops a page that forgot to ask or showed something old. It does not stop somebody who sends both requests on purpose.
- Nothing is stored, so a `confirm` can be used again as long as the preview is the same. A command that may be pressed twice needs a preview that changes when it has run (the balance before, "already sent"), or its own guard.
- Between the second `dry_run` and the run there is a moment. What must not change in it, the command checks itself, inside its write (a version, as `content.post.send` does).

## For whoever adds an effect

- Give the command a `dry_run` first. It must not contain what changes with the clock, or the person is asked for ever.
- The command and its page come in one merge: from then on the old page is answered `409`.
- Code of the server that runs the command for a person outside this door is refused too, until it asks. That is on purpose.
