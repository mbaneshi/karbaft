# Access keys, MCP and the engine by code: by use, on both programs and on each other's database

## The joined head `da841c5f2` (`train/mcp`) against dev `4fcb7b64a`

**Verdict (steward worker 2, 31 December 2026, 13:11 UTC): IT HOLDS. The keys, MCP and the engine by code are THE SAME; the doors differ only where the change means them to.** Two programs, each from its own checkout and its own empty target:

| | Commit | SHA-256 of the program, built with `mcp,leads,shop` | `karb --version` |
|---|---|---|---|
| old | `4fcb7b64a` | `3e04f9e28e5e038b428e0cde2e1f57bcc7779eae4ee79ada72869dd65ea49968` | 0.18.58-11-g4fcb7b64a |
| new | `da841c5f2` | `eb0d45882597d3c9309c5ff985420f31e20ceab698ed736dd7c438177772d30f` | 0.18.58-55-gda841c5f2 |

- **The scenario below:** 1,179 lines on each of the four sites; new alone against old alone **0 differ**. Where the two take turns on one database one line differs, see "last use".
- **The doors, 551 lines more:** nothing differs beyond the list here.
- **Planted fault** (`planted-mcp.patch`, every key for programs sees drafts): 45 lines of the scenario and 46 of the doors differ, among them `api.published_only` turned into an answer with the draft.

| Asked at the doors | Seen, in both programs unless said |
|---|---|
| the keys screen's two reads, the inbox and the list of messages not sent, by the owner, secretary, orders, writer, one who may only make keys, only send again, nothing at all; nobody; a made-up session | the same for each: 200 for who may, 403, 401; the inbox is empty for who may see nothing |
| a key at those four, at the commands, records, wallet, plans | 401 everywhere |
| each kind of staff, and a customer, where only a key may go | 401 everywhere |
| a session and a key together | each door looks at its own: a wrong key is not saved by a good session, nor the other way round |
| thirteen ways to write a key; a program, our page, another site; eight content types, 2.2 MB; odd bytes, odd addresses; the limit | the same |
| MCP switched off | the key's doors say `module.disabled` to everyone, with or without a key; the screen's reads say it to staff, and 401 to nobody, a customer or a key |

**What differs, all meant:**

1. `no-store` on **each of the 528 answers** given to a key (200 and 202), on the screen's reads and on the list of messages not sent. **The refusals to a key (401, 403, 404, 422, 429) carry none**, as before; they hold no record, though a 422 names the fields sent.
2. A part switched off says `module.disabled` to staff where it said `not_found` (the offer's preview); a visitor still gets "not found".
3. `/v1/outbox/failures?limit=x`: 422 with a problem in JSON, was 400 in plain text; `limit=1&limit=2` is now answered, was 400.
4. A broken `%ff` in an address: 400 as before, in other words.
5. The order of the keys inside the inbox's JSON.

**Last use, for whoever goes back a version:** the time a key was last used is now noted in a table of its own, `mcp_key_used`, and `mcp_key.last_used_at` is written no more. The new program reads both. The old one does not know the table: after going back, its list says "never used" of a key used only under the new one, until it is used again. The key itself works.

**A leftover:** `crates/server/tests/addresses.rs.orig` (2,863 lines) came in with a merge; it is not in dev.

# The first run: batch 4

**Verdict (steward worker 2, 31 December 2026, 10:40 UTC): THE SAME.** New `99ce2aaa4` (`train/4`: the four key tables are side tables, both doors stand behind the kernel's agent door), old `326b4775d`. Four sites, 431 requests and 1,160 lines each, **0 differ**, twice.

| | Commit | SHA-256 of the program, built with `mcp,leads,shop` | `karb --version` |
|---|---|---|---|
| old | `326b4775d` | `4a57845596e3e99e8719c9e97a86d9e39e5df7c6de94387a11ab9b1634f9dcab` | 0.18.57-181-g326b4775d |
| new | `99ce2aaa4` | `01fd7282c2aab871d568706bda96a5a3a222b7ea4f3a9d11a2b84afb7a4225aa` | 0.18.57-247-g99ce2aaa4 |

**One database, both programs.** Each site is begun, stopped, and started twice more: old old old · new new new · **old new old · new old new**. All four write down the same: every answer, the events, the proposals, and every row of `mcp_key`, `mcp_key_unpublished`, `mcp_api_grant`, `mcp_api_request` and `mcp_api_idempotency`, column by column with its type. The columns are the same; the text of the schema is too, but for white space.

**It can see a difference.** `planted.patch` (a key for programs that is to see drafts loses that): 70 lines differ on the new program alone, 23 and 57 where the two take turns.

**On each of the four:** no key stands in a table, an event or the program's log, only its hash; each change by an agent waited for the owner; every row of the four tables names a key that is there.

## What is asked

- **Keys:** six kinds made (all, by record type, with drafts, by a list of commands, that with drafts, another's); eleven refused; a writer and nobody; the list; the two screens' reads; the eleventh key of one person.
- **MCP, with each of the six, no key, a wrong one, another's shape and an empty one:** hello, the list of tools, the search with and without drafts, a published record, a draft, one that is not there, a tool outside the key; six bodies that are no call; a session used as a key and a key as a session.
- **A change proposed:** the same twice files one; an old version, a draft the key may not see, a wrong price, no version; the inbox; approved, approved again, refused, one that is not there.
- **By code:** what each key may call; the reads; a call outside the list; **the same request with one Idempotency-Key** three times, with another body, with another key, after it was approved and after it was refused, after one that failed; eight at the same moment: one proposal; where it stands, asked by its own key and by another.
- **Limits:** eleven changes waiting for one key; 130 calls in a minute: 120 pass; another key meanwhile; a minute later.
- **How a key ends:** revoked, twice, by another person; its person switched off and on again, another role, a new sign-in link, a new password; the module switched off and on; after 90 days (alive on day 89).
- **A day later** the repeats are forgotten by the hourly job; a proposal nobody decides runs out.

The clock of each program is moved (`../pause/clock.c`).

## Not asked

A program stopped between filing a change and writing whose it is · a person deleted (no command does it) · `appointment.find_slots`, not in this build · the keys screen's picture.

## Again

```
cc -shared -fPIC -O2 -o /tmp/clock.so docs/operations/by-use/pause/clock.c -ldl
CLOCK_SO=/tmp/clock.so scripts/by-use <old> <new> --features=mcp,leads,shop --dashboard=none \
    -- python3 docs/operations/by-use/keys/keys.py
```

A minute and a quarter once the programs are built.
