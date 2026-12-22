# The MCP door: outside agents on a karb site

Issue: #459. Box: engine (every customer space gets the same door).
Status: slice 1 is built in this change. Slices 2 to 5 are proposals.

## What it is

The Model Context Protocol (MCP) is the common way an AI agent finds and
calls tools. With an MCP door, any agent that speaks it (a desktop
assistant, a phone app, an agent on another karb site) can work with a
site. The site does not need to know the agent, and the agent does not need
code written for karb.

The door adds no new power. It is a second entrance to the rules the
built-in assistant already follows.

## Question 1: what can an agent do?

Only what records opted in to.

| Tool | Offered when | What happens on a call |
|---|---|---|
| `<type>__read`, `<type>__find` | the record marks fields `x-agent` (ADR 0050) | runs; returns only the marked fields |
| `<type>__create`, `<type>__update` | the record sets `AGENT_PROPOSES` (ADR 0037) | nothing is written; a proposal waits in the owner's inbox |

Nothing else is listed, and a name outside the list is refused before any
command runs. Delete is not offered.

Every call goes through `Proposals::submit`, the kernel's entrance for a
non-human. So the same four rules hold as for the built-in assistant:

1. The agent acts as its person's agent and holds no more than they do.
   A person who loses a permission loses it at the door on the next call.
2. A change needs the owner's approval. The agent gets the proposal's id and
   is told nothing was changed.
3. The same request again, while its proposal waits, files nothing new.
4. At most 20 proposals from the door wait at once.

## Question 2: what does an agent know about the business?

In slice 1: what the generated reads return, which is the fields each record
chose to show an agent. Free text typed by visitors, names and phone
numbers are not marked, so they do not leave.

Slice 2 adds MCP resources for the business's own description (profile,
services, hours, wording) from the business brain. They pass through the
same rule: only what is marked for agents.

## Who may come in

An access key, sent as `Authorization: Bearer <key>`.

- Only a signed-in person makes a key (`mcp.key.create`, permission
  `mcp:manage`). An agent can not make, list or revoke keys.
- The key is shown once. The site stores its SHA-256 hash.
- A key ends when it is revoked, after 90 days, and when its person's
  password changes. A person holds at most 10 active keys.
- A session cookie is not accepted at the door, and a key is not accepted
  anywhere else.
- The inbox shows which key a proposal came through, and the event log
  records `mcp:<key id>` as the cause of everything a call writes.
- 120 calls a minute per key.

## Where it lives

- `crates/modules/mcp`: the keys. A module with its own table (`mcp_key`),
  through `karb_core::sdk` only. No kernel change, no migration.
- `crates/server/src/api/mcp.rs`: the protocol. `POST /v1/mcp`, JSON-RPC
  2.0, one JSON answer per request. Methods: `initialize`, `ping`,
  `tools/list`, `tools/call`. Protocol versions `2025-06-18`, `2025-03-26`
  and `2024-11-05`.
- Build feature `mcp`, off by default and not in the production feature
  set. In a build that has it, the owner can switch the module off for a
  site, and the door then answers 404.

Works the same on `cloud` and `onprem`: the door is part of the one binary
and calls no provider.

## Try it

```bash
cargo run -p karb-server --features mcp -- serve
```

Make a key (signed in to the dashboard, from the browser console or any
client that holds the session cookie):

```
POST /v1/commands/mcp.key.create   {"label": "desktop assistant"}
```

Then point an MCP client at `https://<site>/v1/mcp` with the header
`Authorization: Bearer <key>`.

## Slices

1. **Door, keys, tools** (this change).
2. **Resources**: the business's description as MCP resources; the
   site's skills as MCP prompts once skills are data.
3. **Keys in the dashboard**: a screen to make, see and revoke keys, with
   a per-key choice of which record types it may touch.
4. **MCP client**: the site's own assistant uses outside MCP servers as
   tools, each behind an adapter and the AI gate, with redaction before
   any text leaves.
5. **Cell to cell**: two karb sites talk through each other's doors with
   keys exchanged by their owners.
