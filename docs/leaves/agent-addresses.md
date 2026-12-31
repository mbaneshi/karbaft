# The assistant's routes as addresses (half page)

Read on dev `f806346b5` for the routes and on
`claude/tender-tesla-k25k7k-mcp-move` `76fe3c50a` for the doors. To be read
again on dev once the MCP doors are in. No code.

| Route | Who | What it needs that an address does not give today |
|---|---|---|
| GET `/agent/conversations`, `…/{id}`, `/agent/turns/{ref}` | `Person(agent:chat)` | the caller's id |
| GET, DELETE `/bot/links`, POST `/bot/link-codes` | `Person` | the caller's id |
| GET `/agent/tools` | `Person` | the caller's permitted commands |
| POST `/agent/chat` | `Person(agent:chat)` | the caller's id and rights (files, context page); `Refuse::Said` and `Full` carry its refusals |
| POST `/bot/links/redeem` | a visitor's right | its own miss limits |
| POST `/bot/chat` | `Key` | the key's holder as an actor, for the whole turn, not only `req.agent()` |
| GET `/brief` | after the follow-up step | |

**The first question: who declares them.** `ModuleBuilder::address` is a
module's, a module sees `core::sdk` only, and the engine is not a module.
Proposed: the engine hands the server a list of `Declared` (`Declared::of` is
public) and the server mounts it beside the modules'. Its structs hold their
own pool and engine. But `Declared`'s limits and `db` are the kernel's alone,
and a `Key` address without `db` is refused: that needs one door.

**Doors to ask for (each a new name, so asked first).**
1. The signed-in caller: id and rights (`req.person()`).
2. The commands the caller may run.
3. A way for the engine's addresses to have limits and a key lookup.

**Order, each green alone.** (1) declaring from the engine and door 1: the
three history reads and the three link routes. (2) `tools`. (3) `chat`.
(4) `redeem`, `bot/chat`. Turns are spawned inside `answer`, as the routes
spawn them now.

**Not verified:** that a problem body, 204 and `Retry-After` come out as today
for each refusal; how the same-origin layer meets a chat client's POST.
