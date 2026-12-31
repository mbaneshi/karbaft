# The conversations page after the hooks ask which command writes, by use (31 December 2026)

Old program beside new, made-up data, a stand-in Bale on the same machine (no real provider). **The same at every step**, but for the seal table, which the new program no longer creates.

| | Commit | Target folder | SHA-256 of `karb` |
|---|---|---|---|
| old | `a5becc831` | `tgt-ch-old` | `1aba01fd36f019ee0463d86cb35821f77c5740c0e2a3e84dbff19b952264951c` |
| new | `05705b1fa` | `tgt-ch-new` | `84368778c6929e874cb243959524d8438ade35f0550279db9594b449bda88e95` |

Debug builds, default features and `channels`. Pressed over HTTP with the commands the page calls, not in a browser. Nothing receives messages yet, so the thread and the customer's messages were written as rows.

| Pressed | Result, the same on both |
|---|---|
| A message arrives | Listed, unread, in the conversation. |
| An answer goes out | Queued, sent to the stand-in once. |
| Marked as read, and again | Read. |
| A second answer pressed twice at once | The same. |
| An answer that fails, then "send again", then pressed again | Failed, then sent; the second press is refused. |
| The eight generic commands on threads and messages, and the entity routes | Refused; no table changed. |
| Old program on the file the new one wrote, and on a file born on the new one | Lists, answers, sends, marks read; a generic delete is refused; `karb audit verify` passes (32 events). |

Five runs: four the same at all 20 steps; one differed in three steps that follow the two presses at once, and did not repeat.

Not pressed: SMS threads, the dashboard page in a browser, a file first used by the old program and then by the new.
