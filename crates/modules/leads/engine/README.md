# The lead follow-up workflow

When a lead has waited a day with no answer, this workflow drafts one short
SMS for it and puts the draft in the owner's inbox. Nothing is sent until the
owner approves the draft there.

## What a run does

1. `lead.followup.check`: is the lead still new, and did its form have the
   consent tick? If not, the run ends here and no model is called.
2. `lead.read`: the page the form was on and the lead's status. The run never
   sees the name, the phone number or the visitor's message.
3. One model step with the prompt in `prompts/lead_follow_up.toml`. The model
   calls `lead.followup.send` with a text. That call is not sent: it waits in
   the owner's inbox. On approval the message is queued as an SMS to the lead
   and the lead is marked as contacted.

A run makes two model calls: the one that writes the draft, and a short
closing answer after the owner's decision. Both are billed to the site's
wallet and both count toward the run's budget (`budget_usd` in the workflow
file). The turn limit is two, so a run can make no third.

## Who gets a follow-up, and who never does

- Only a lead whose form had the consent tick. A site whose form has no
  consent wording stores every lead without the tick, so that site never
  drafts a follow-up: add the wording to the form first.
- Only a lead the leads module itself asked a follow-up for, and once. A call
  that names some other lead is refused.
- Not a lead a person already answered, and not one that was erased.

## The rules an approved message still has to pass

There is one outreach path. An approved follow-up is queued by the CRM's own
outreach code, under the site's outreach settings (the dashboard's «قانون‌های
ارسال پیام»), exactly as an approved CRM draft is:

- **Do-not-contact:** a business that said «عدم تماس», or where any contact
  said it, gets nothing, on its own number or a contact's.
- **Opt-out line:** it must be written in the settings, and it is added to the
  end of the message. With no line, nothing is sent. The cold-SMS switch is
  not needed, because the lead ticked consent.
- **Quiet hours:** an approval inside them sends nothing and settles nothing.
  The draft keeps waiting, the inbox shows the reason, and the same approval
  works once the hours have passed.
- **Daily cap:** follow-ups and CRM drafts count toward the same cap.

Before a text is queued it is also checked: 1 to 268 characters, no control
character, no link or address, no run of five or more digits, and at least
one Persian letter.

A run is started by the leads module itself (`lead.followup.due`, a day after
`lead.created`), once per lead.

A follow-up is one per phone number: a request that was answered, or already
followed up, settles the others from that number. Nothing is queued in the ten
minutes before the quiet hours.

## The files

| File | What it holds |
| --- | --- |
| `workflows/lead_follow_up.toml` | the three steps, the turn limit and the budget of a run |
| `prompts/lead_follow_up.toml` | the model's instructions |
| `agents/lead_follow_up.toml` | the role: its three tools, its model class and node |
| `policy.toml` | the risk tier of each of the three tools |

## Installing it on a site

Before switching it on, check that the site's SMS provider is set up and that
the outreach settings hold an opt-out line: an approved message is queued for
the provider, and the lead is marked as contacted at the same moment.

A site whose engine folder does not hold this workflow is skipped: the look a
day later asks for a run, the engine answers that it has no such workflow,
and nothing is recorded as failed.

The engine reads `<data_dir>/engine/`.

1. Copy `workflows/lead_follow_up.toml`, `prompts/lead_follow_up.toml` and
   `agents/lead_follow_up.toml` into the same folders under
   `<data_dir>/engine/`.
2. Add the three lines under `[tiers]` in this folder's `policy.toml` to the
   `[tiers]` table of the site's `<data_dir>/engine/policy.toml`. If the site
   has no `policy.toml` yet, copy this one. Do not add
   `lead.followup.send` to `internal_writes`: it sends outside the business.
3. Check that the site's `routing.toml` routes the model class `writer` on the
   node `hub`, and that `nodes.toml` names `hub` as `this_node`. If the site
   uses other names, change `model_class` and `node` in the agent file.
4. Restart the server. A config the engine refuses is logged and leaves the
   engine off, so read the log after the restart.

## Turning it on

The workflow is off after installing. It runs only after a signed-in person
turns it on with `engine.workflow.set` (`{"name": "lead_follow_up", "on":
true}`). That person becomes its owner: runs act for them, with no more than
their permissions, and they need `lead:read` and `lead:write`.

Turning it on for a real site is the founder's step.
