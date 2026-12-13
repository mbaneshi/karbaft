# Bale hub live probe (throwaway bot only)

Three questions the Bale docs leave open (spec §3 and §8). Answer them against
a **throwaway test bot supplied by the founder**. Never run any step against
the official bot: a probe can steal or discard its updates and message real
users.

## Prerequisites

- A throwaway bot token, created for this probe and revoked afterwards.
- A scratch machine, not a production host. No server is touched.
- A test Bale account that has started the throwaway bot.
- The token never enters the repo, a commit, a ticket or a shell history.

Shell hygiene: read the token silently and keep it in the environment only.

```sh
setopt HIST_IGNORE_SPACE 2>/dev/null   # zsh: lines starting with a space stay out of history
read -s BOT_TOKEN && export BOT_TOKEN    # paste, press Enter; nothing is echoed
API="https://tapi.bale.ai/bot$BOT_TOKEN"  # real default base: https://tapi.bale.ai/
```

Prefix any line containing the token with a space (history ignores it), and
close the shell, then `unset BOT_TOKEN`, when done. Note that `$API` (with
the token) still appears in curl's argv, so other users of the scratch
machine can see it in `ps` while a request runs; acceptable for a throwaway
bot that is revoked afterwards, never for the official one. Do not paste curl output
that contains the token URL into notes.

Send the bot two or three fresh messages from the test account before each
experiment, so there is something to fetch.

## (a) Two concurrent `getUpdates` pollers on one token

Question: does Bale give both pollers the same updates, split them, or reject
one (for example HTTP 409 conflict)?

1. Terminal 1 and terminal 2 (both with `BOT_TOKEN` set), long-poll at once:
   `curl -sS -m 40 "$API/getUpdates?timeout=30"`
2. Send a message from the test account while both are waiting.
3. Repeat with `offset=<last update_id + 1>` in one terminal only, then call
   again from the other without an offset.
4. Record the HTTP status and the `update_id` values each poller received.
5. For one private message from the test account, record `message.from.id`
   and `message.chat.id` from the response. The hub only processes a private
   message when the two are equal (its private-chat filter assumes that);
   if Bale sends different values, stop and report before any activation.

| Run | Poller 1 result (status, update_ids) | Poller 2 result (status, update_ids) | Same updates to both? | Conflict error / body shape |
|---|---|---|---|---|
| a1 simultaneous, no offset | | | | |
| a2 message sent while both wait | | | | |
| a3 offset confirmed by one poller | | | | |

Conclusion (fill in): _both receive / split / one rejected_.

Private message ids (fill in): `from.id` = ___, `chat.id` = ___, equal: yes/no.

## (b) `setWebhook` vs polling exclusivity

Question: while a webhook is set, does `getUpdates` fail, or work, and does
polling cancel the webhook?

1. `curl -sS "$API/getWebhookInfo"` (baseline).
2. `curl -sS "$API/setWebhook" --data-urlencode "url=https://example.invalid/hook"`
   (an unreachable URL is fine; the point is the API's reaction).
3. `curl -sS -m 40 "$API/getUpdates?timeout=5"`: record status and body.
4. `curl -sS "$API/getWebhookInfo"` again.
5. Always finish with `curl -sS "$API/deleteWebhook"`, then repeat step 3 and
   confirm polling works again.

| Step | HTTP status | Response (description only, no token) | Notes |
|---|---|---|---|
| 1 getWebhookInfo (baseline) | | | |
| 2 setWebhook | | | |
| 3 getUpdates with webhook set | | | |
| 4 getWebhookInfo after polling | | | |
| 5 deleteWebhook, then getUpdates | | | |

## (c) kill -9 the hub mid-turn

Question: after a hard kill between "mark processing" and "site replied", does
the user get the "resend" message on restart, and is the site NOT called again?

1. On the scratch machine, write a hub config for the throwaway token (token
   file mode 0600, `db_path` in a scratch directory) with one `[[sites]]`
   entry pointing at a fake site on loopback that logs every request and
   implements both routes the hub calls:
   - `POST /v1/bot/links/redeem`: answer 200 at once with a fixed
     `{"token": "probe-token", "link_id": "probe", "expires_at": "<an RFC 3339
     time a day ahead>"}`, so linking works;
   - `POST /v1/bot/chat`: sleep about 60 s, then answer 200 with
     `{"reply": "ok", "conversation_id": "c1", "changeset_id": null,
     "review_url": null}`.
2. `karb-hub check --config <file>`, then start the hub.
3. Link the test account to the fake site, send a normal text message, and
   wait until the fake site logs the request.
4. `kill -9 <hub pid>` while the fake site is still sleeping.
5. Restart the hub. Watch the test account's chat and the fake site's log.
6. Wait at least two minutes: no second request may reach the fake site.

| Check | Observed |
|---|---|
| Fake site request count before kill | |
| Fake site request count after restart and 2 min wait (must equal before) | |
| User received the fixed "resend" message after restart (yes/no, delay) | |
| Same message delivered again to the site (must be no) | |
| Hub log shows no token or message text | |

## (d) A message to someone who has been silent

Question (for `docs/superpowers/specs/2026-12-13-bale-code-channel-design.md`,
§3 and §7 step 0): Bale says a free bot's send capacity depends on how much
users interact with it, and sells a business API for "re-contacting users
outside an active conversation". Does a plain `sendMessage` still reach a
user who started the bot and then stayed silent? What does a burst do?

1. From the test account, open the throwaway bot and press Start. Read the
   chat id once: `curl -sS -m 10 "$API/getUpdates" | jq '.result[-1].message.chat.id'`
   then `export CHAT=<that id>`. Do not write to the bot again until step 5.
2. Baseline, at once:
   `curl -sS -m 10 "$API/sendMessage" -d chat_id="$CHAT" -d text="probe d: now"`
3. After 24 hours of silence, the same call with `text="probe d: 24h"`.
4. After 7 days of silence, the same call with `text="probe d: 7d"`.
5. Burst: thirty sends in one minute to the same chat:
   `for i in $(seq 1 30); do curl -sS -m 10 "$API/sendMessage" -d chat_id="$CHAT" -d text="probe d: burst $i" | jq -c '{ok, error_code, retry: .parameters.retry_after}'; sleep 2; done`

For each send record the JSON's `ok`, any `error_code` and
`parameters.retry_after`, and whether the message appeared in the test
account. Keep the token out of what you paste.

| Send | `ok` | `error_code` / `retry_after` | Arrived (yes/no, delay) |
|---|---|---|---|
| Baseline | | | |
| After 24 h of silence | | | |
| After 7 days of silence | | | |
| Burst: first refused send (number), `retry_after` | | | |

Reading the result: if the 24 h and 7 d sends arrive, pushed sign-in codes
are viable at small volume and the design's §5.3 stands. If either is
refused or silently dropped, the design switches to the pull described
there.

## Wrap-up

- Revoke or delete the throwaway token; `unset BOT_TOKEN`; remove the scratch
  config, token file and database.
- Record the results in spec §3's table in a follow-up commit (replace the
  "Unknown" rows for two pollers and webhook exclusivity with the findings,
  and note the date and that the probe ran on a throwaway bot).
