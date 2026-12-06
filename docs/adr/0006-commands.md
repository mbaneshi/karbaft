# 0006 — Commands, Policy, agent autonomy · one-way

**Decision.** Every action is a typed **Command** (`settings.update`, later `lead.reply`, `invoice.post`) with an input schema, a permission (`collection:action`), and an **autonomy** level for agent actors: `Auto`, `Ask` or `Never`. One dispatcher: not-found → Policy (deny by default) → autonomy → validate → execute → event log. The dashboard, API, Bale bot, MCP and automations all call Commands. An AI agent is an actor with its own permissions.
**Why.** Raw CRUD can't be gated, previewed or reviewed when an agent does it. This is the line between "AI is a text button" and "AI operates the business".
**Consequences.** `Ask` returns `command.needs_approval` until the changeset flow (0016) exists. `GET /v1/commands` lists commands with input schemas: the seed of the MCP server.
