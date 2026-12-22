# The MCP door: outside agents on a karb site

Issue: #459. Box: engine (every customer space gets the same door).
Status: slices 1 and 3 are built, and the first half of slice 2 (the business
profile as a resource). The rest of 2, and slices 4 and 5, are proposals.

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

The door also offers one MCP resource, `karb://business/profile`: the
business's own description from the settings group `brain` (name, field,
service area, opening hours, services with prices, tone, audience, common
questions), as JSON without its empty fields.

- The type is the whitelist. A field reaches an agent only by being part of
  `Brain`, which holds the public description and no personal data. No
  other settings group, and no other address, can be read as a resource.
- `resources/list` names it, `resources/read` returns it, and
  `resources/templates/list` is empty. There are no subscriptions.
- Any valid key reads it, a key limited to some record types too: the
  profile is the business's public face, not one of its records.
- It is read-only. The owner edits it in the dashboard, as before.

## Who may come in

An access key, sent as `Authorization: Bearer <key>`.

- Only a signed-in person makes a key (`mcp.key.create`, permission
  `mcp:manage`). An agent can not make, list or revoke keys.
- The key is shown once. The site stores its SHA-256 hash.
- A key ends when it is revoked, after 90 days, and when its person's
  password changes. A person holds at most 10 active keys.
- A session cookie is not accepted at the door, and a key is not accepted
  anywhere else.
- A key can be limited to some record types. Outside its limit a tool does
  not exist for that key.
- The inbox shows which key a proposal came through, and the event log
  records `mcp:<key id>` as the cause of everything a call writes.
- 120 calls a minute per key.

### Closed until a key exists

In a build with the `mcp` feature, the module is on at a site from its
first start, like every module, and the owner can switch it off. That is a
decision, with this guarantee: on is not open. Until a person makes a key,
every request to the door gets a bare 401, whatever the method, and
nothing is listed or read. A test holds this (`mcp_door.rs`,
`a_site_with_no_key_gives_nothing_away`).

A door that starts switched off, so the owner must turn it on first, is
the stricter choice. Modules have no "starts off" setting today; adding
one is a kernel change and is not part of this work. If it is wanted, it
is one optional field on a module's declaration, read when a site first
meets the module, with an ADR and the `core-change` label.

### Which rows a read returns

A generated read returns every row of its record type that the key's
person may read. A record type has no rule today for which of its rows are
public. For a type with a draft or `published` state, a read through the
door therefore covers the unpublished rows too. That fits the dashboard
assistant, which acts for a signed-in owner. An outside agent should get
only the public rows.

The rule that would give it that (a type declares which rows are public,
and a caller that does not act for a signed-in owner gets only those) is a
kernel change. It is not part of this work.

Two things follow:

- **Condition.** The door is not switched on for any site until the
  public-rows rule exists. The `mcp` feature stays out of the production
  build until then.
- **Until then, the keys screen says so.** Next to the list of what a key
  may read, the screen shows: «دسترسی خواندن، ردیف‌های منتشرنشده را هم
  در بر می‌گیرد.» (a read permission covers unpublished rows too). The
  sentence is decided here; the screen gets it in a later change.

### People who sign in by phone code

A key ends on its person's password change. A person who signs in by
phone code has no password, so that ending does not apply to them: their
keys end by revoke or after 90 days.

Such a person's keys should also end when their sign-in is reset by
someone else or moves to another phone: an operator ending their sessions,
their mobile number changing, or staff recovery handing the account to a
new device. Those events belong to the `accounts` lane (sign-in and staff
recovery). The border: `accounts` owns and emits the event; this module
only subscribes to it, the same way it subscribes to
`user.password_changed`, through `mcp.key.revoke_for_user`. No such event
is subscribed to yet.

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

Sign in to the dashboard and open «دستیارهای بیرونی» (`/mcp`). Make a key,
copy it, and point an MCP client at `https://<site>/v1/mcp` with the header
`Authorization: Bearer <key>`.

## The keys screen

Box: customer space (the site's own dashboard). Route `/mcp`, in the menu
under the assistant section, only while the site's `mcp` module is on and
only for a person who holds `mcp:manage`.

- Make a key: a name, and either everything the site offers agents or a
  chosen list of record types. Each type says what an agent may do with it
  (read, propose changes). The list comes from `GET /v1/mcp/types`, which
  answers a session only.
- The new key and the door's address are shown once, with copy buttons.
  Closing the panel removes the key from the page.
- Active keys: name, made, ends, last used (Jalali), and what each reaches.
- Revoke asks a second time before it acts.

## Slices

1. **Door, keys, tools** (this change).
2. **Resources**: the business's description as an MCP resource (built);
   the site's skills as MCP prompts once skills are data (proposed).
3. **Keys in the dashboard** (this change): a screen to make, see and
   revoke keys, with a per-key choice of which record types it may touch.
4. **MCP client**: the site's own assistant uses outside MCP servers as
   tools, each behind an adapter and the AI gate, with redaction before
   any text leaves.
5. **Cell to cell**: two karb sites talk through each other's doors with
   keys exchanged by their owners.
