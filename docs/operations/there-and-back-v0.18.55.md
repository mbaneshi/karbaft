# There and back before installing v0.18.55

Run 31 December, `scripts/there-and-back`, all 11 packs, invented data, localhost. New program: `ecb8cdad3`
(`train/b2`) for v0.18.54, run again; `d9f7a3ec9` (same `crates` and `web`) for the v0.18.35 row.

| Old program | Packs | Checks passed | Failed | Verdict |
|---|---|---|---|---|
| v0.18.54 | 11 of 11 pass | 943 | 0 | **final head `f34ba46ea`**: going back to v0.18.54 reads everything the new program wrote |
| v0.18.35 | 11 with 2 fails each | 921 | 22 | same 22 on plain `dev` `a26f48e6a`, page for page: not from the trains |

**The 22 against v0.18.35:** `up` and `direct`, "the same pages: status and words". Status differs on no page.
Words differ on blog pages: the list and each post now show the date and a way back to all posts (`007cc1683`).
In the last step v0.18.35, started on the upgraded folder, read everything the new program wrote.

**The v0.18.54 row is the second run.** The first built both programs into one target folder, which does not prove
which code the old one holds; it was withdrawn. In the second, each program has its own checkout and its own empty
target folder. Proof that the old one is old, taken on these two binaries:

| | old | new |
|---|---|---|
| `karb --version` | `karb 0.18.54` | `karb 0.18.54-178-gecb8cdad3` |
| commit of the checkout | `ceca9c04f` (tag v0.18.54) | `ecb8cdad3` |
| `karb status`, same database holding a country code that cannot be read | no line about it | `country degraded` |

The script's tag was set to v0.18.54 (a one-line copy): as committed it reads the old program's source at its own
tag, v0.18.35, even with `--old`, and then fails one check per pack on the `currency` settings group.

**The final head, `f34ba46ea`** (tree `6ee35c93e57e`): run against v0.18.54 again, the new program built from its own
checkout into its own empty target folder (`karb 0.18.54-180-gf34ba46ea`), the old program the clean build above.
11 of 11 packs, 943 checks, 0 failed. v0.18.35 was not repeated for the two commits since `ecb8cdad3` (a test and a
change in how the module registry is held; no stored data).

**Restoring the copy made before the update** loses the work done after it, in every run, as the script lists it
(approvals decided, new pages, posts, people, keys, entries, orders and bookings since).

Not tried: the assistant adding a key (no model; `only_read.rs` uses a scripted one), bookings and orders where a
pack has none.
