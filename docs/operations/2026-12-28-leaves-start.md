# What leaves the server and the kernel: the count at 10:33 on 28 December 2026

The table of [`LEAVES.md`](../architecture/LEAVES.md), counted on `dev` `2d894e94a` (v0.18.40), where `dev` stood at 10:33 Tehran time. Same rows and same counter as there (`crates/core/tests/leaves_map.rs`); what lines, doors and calls mean is written there. A record, not kept up to date.

| Row | Lines | Doors | Calls |
|---|---|---|---|
| Booking | 1,727 | 23 | 18 |
| Shop | 94 | 0 | 5 |
| Content plan | 532 | 9 | 3 |
| Offers and demo links | 179 | 8 | 2 |
| Tasks and colleagues' work | 246 | 7 | 3 |
| Studio | 619 | 18 | 0 |
| Keys and MCP | 1,438 | 17 | 5 |
| Search engines | 435 | 9 | 5 |
| Control room | 2,616 | 23 | 8 |
| Agent and brief | 7,321 | 110 | 32 |
| Page builder and look | 18,840 | 87 | 247 |
| Visitor numbers | 2,845 | 9 | 8 |
| Members and plans | 3,310 | 55 | 18 |
| Sign-in and staff | 2,210 | 43 | 49 |
| Files | 4,233 | 32 | 26 |
| Languages | 2,600 | 38 | 70 |
| Notices and inbox | 747 | 21 | 37 |
| Wallet's shop front | 259 | 22 | 4 |
| Packs and samples | 5,694 | 39 | 39 |
| Dashboard shell | 5,456 | 65 | 17 |
| Stays: server | 7,920 | – | – |
| Stays: kernel | 21,373 | – | – |

All rows that leave, added up: 61,401 lines and 635 doors. The doors are added row by row, so a name that two rows use counts twice.

Until `67052936f` (v0.18.41) only lines moved: members and plans 3,310 to 3,315, languages 2,600 to 2,614, packs and samples 5,694 to 5,712.

To count it again: check out `2d894e94a`, take `leaves_map.rs`, `LEAVES.md` and `scripts/boundary-check` from the commit that added this file, and run `UPDATE_LEAVES=1 scripts/boundary-check`.
