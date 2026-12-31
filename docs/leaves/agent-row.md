# Row "Agent and brief": plan (dev 73309119c; 5,131 lines, 76 doors)

The agent loop is already in `crates/engine` (`agent/`, `assistant/`). The engine is a consumer of the kernel, not a module, so it is not held to `core::sdk`. What stops a file from moving there is what it takes from the **server** (AppState, Problem, the signed-in user, page rendering) and from **modules**.

| Files (server/, core/) | For a person | Goes to |
|---|---|---|
| `api/agent.rs` | chat with the assistant, attach a picture or document, history, a turn's steps | logic to engine (needs `karb-docs` there); thin routes stay |
| `api/bot.rs` | link a chat app with a code; chat from it | turn choice and pause replay to engine; routes, token extractor, rate limits stay |
| `chat_files.rs` | a chat's files are its owner's | engine |
| `brief.rs`, `api/brief.rs` | one message each morning; the same lines on the home | job, settings, outbox rule to engine (`words` handed in); route stays; the card's receiver with proactive |
| `proactive.rs` | three follow-up cards to tap "send" on | filing, daily limits to engine; each case is told by its module (leads, crm, appointments) |
| `engine.rs` | the engine starts with the site | stays server: it is the starting (config, providers, supervised tasks) |
| `changeset.rs`, `changeset_op.rs`, `api/changesets.rs` | see a proposed change, preview, approve or reject | preview and routes stay; `changeset.rs`: question 1 |
| `core/bot_link.rs` | the chat link | stays kernel: password change and staff removal end links in their own transaction |

Nothing streams today: a reply is one answer, steps are read by polling.

**Missing doors.** One new name: a module says its follow-up cases (case, receiver, pinned command, text), like `waiting` counts; used by `proactive.rs` (`bookings`, `offers`, `leads`) and `api/brief.rs` `receiver`. From MCP (`Who::Key`, `Refuse::Said`, `req.write`): none is needed while the routes stay server's; they would be needed to make `/bot/chat` and its coded refusals addresses, and `Who::Key` is not yet in `dev`.

**Commits, each green:**
1. `chat_files` and the chat's attachment, context and history logic to engine.
2. The bot turn (engine or kernel path, pause replay) to engine.
3. Brief job and settings to engine.
4. The follow-up door; leads, crm, appointments answer it (server still files).
5. Proactive filing to engine. `offer_seen` to crm after that.
6. `changeset.rs`, as answered.

**For F.**
1. `changeset.rs` (1,277): approval applies every op in one transaction. (a) stays kernel; (b) moves to engine, opening `entity::{create_in, update_in, piece_versions, refuse_place_keys}`, `EntityStore::{pool, changed}`, `library::{prepare, validate}`. I lean (a).
2. What stays (routes, `engine.rs`, `bot_link`, maybe changeset) must be re-listed under "Stays", or the row never reaches 0. That changes the measure, so it is not done without your word.
3. The new door's name.
