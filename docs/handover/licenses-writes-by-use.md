# The licence catalogue's writes, by use (31 December 2026)

Old program beside new, made-up data. **Every step gave the same result.**

| | Commit | Target folder | SHA-256 of `karb` |
|---|---|---|---|
| old | `f3c92dfe8` | `tgt-old` | `15a079ecf61bf2eb6a3e89103eb7f5c53e0731d06978d1d3b319c3faf4e26b0a` |
| new | `9c3ec66fe` | `tgt-new` | `408b266058c7612652fbdd87b9839ddae68ad35b9fa3161b6e33019f345221d2` |

Debug builds, default features.

A start file made by the old program (five licences, two sectors), copied for each side. Then, on both: the same file imported again; grown to eight; that file twice; shrunk (items gone, families gone); a licence's family changed; an import without deriving. Loaded with `karb data import`, derived by the import and twice by `licenses.derive` over HTTP.

Compared after each step: the import's answer; the eight tables and their declarations; the outbox and the event log without ids, times and hashes; the derive answers; the list, search, compare, sector and licence pages.

Back to the old program: it opened the file the new one wrote, imported, derived and served the same as the old side; `karb audit verify` passed (38 events).

Not run: selling, renewing or taking back a licence. This module has no such command; its two are `licenses.import` and `licenses.derive`.
