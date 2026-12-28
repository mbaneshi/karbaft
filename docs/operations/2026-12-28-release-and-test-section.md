# Section release and test: taken up (2026-12-28)

From session 5, by the founder's move of code work to the cloud. With contract-file (packs there and back) and 15 (look and
second readings). Session 1 alone merges and installs.

| # | what | waits for | due |
|---|---|---|---|
| 1 | v0.18.37 (a76d408cc), whole check; nothing else on this machine until it ends | running | about 04:07 UTC, 28th |
| 2 | merge gate: list of what is missing before it may enter dev, with dates. The switch stays off, turning it on is the founder's | session 4's Handover on ci/verdict-gate | 29th, 12:00 |
| 3 | release of v0.18.37 built here; no install, no upload | session 1's exact command | 29th, 18:00 |
| 4 | second run of refactor/owner-work-train, with one mistake planted in the hook and one in the language guard | the final commit from 5 | after 1 |

For 3 it passes when: the program starts, says its version and features, opens a copy of a v0.18.36 database made from
invented data, and the minutes are known.

What this session can and cannot do:

- It pushes to `claude/trusting-cray-sgnwz2` and to new `check-results/...` branches, nowhere else. Repairs to a train or to
  ci/verdict-gate are described here and made by their owners.
- Messages from here to 5 and 13 are refused by the server. Everything goes by Handover commits on this branch, so red and
  PASSED are seen only when the branch is read.
- Checks shared by idle machines: only when faster than this warm one (35 min whole). All shares need the same mac-check, Linux
  and Node 26. The cold shares of tonight took 14 to 21 min each, warm 9 to 14.
