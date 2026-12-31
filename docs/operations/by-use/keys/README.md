# Access keys, MCP and the engine by code: by use, on both programs and on each other's database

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
