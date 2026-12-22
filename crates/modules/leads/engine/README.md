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

A run is started by the leads module itself (`lead.followup.due`, a day after
`lead.created`), once per lead.

## The files

| File | What it holds |
| --- | --- |
| `workflows/lead_follow_up.toml` | the three steps, the turn limit and the budget of a run |
| `prompts/lead_follow_up.toml` | the model's instructions |
| `agents/lead_follow_up.toml` | the role: its three tools, its model class and node |
| `policy.toml` | the risk tier of each of the three tools |

## Installing it on a site

Before switching it on, check that the site's SMS provider is set up: an
approved message is queued for it, and the lead is marked as contacted at the
same moment.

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
