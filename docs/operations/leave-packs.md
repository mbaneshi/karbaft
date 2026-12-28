# Packs and samples leaves the server: the doors, and the first step

Status 2026-12-28: stopped (no new work). Done: the table and the first step (`2000f50c2`). Not verified: the full workspace tests were not run.

Row "Packs and samples" of [`LEAVES.md`](../architecture/LEAVES.md), counted on `train/v0.18.47` `8cd97d6ab`:
5,712 lines, 39 doors, 39 calls. A door is by definition a name `core::sdk` does not hand out, so none of the
39 is in the module's door today. The list is a lower bound (names reached through methods are not seen).

```bash
LEAVES_ROW="Packs and samples" cargo test -p karb-core --test leaves_map -- --nocapture
```

## The 39 doors

| Where it ends | Doors | Names | What it takes |
|---|---|---|---|
| Putting a site together: the host's work, not the tool's | 4 | `config: Config`, `site: SiteModule`, `app: build_state`, `app: capabilities` | nothing new: the program hands the tool a running site (first step) |
| The module door has the thing under another spelling | 2 | `language: parse` (`Lang` is in the door), `booking: MODULE` (the id `appointments`) | no name, but a copy of the rule or the id in the tool; not done, it would only move the count |
| A sample site's request gate (`sample_site.rs`): the server answering a visitor | 7 | `api/auth: CurrentUser`, `problem: Problem`, `public: base_ctx_in`, `public: server_error`, `language: for_lang`, `language: for_base`, `wording: t` | first decide whether the gate belongs to the tool at all; a tool that runs once cannot answer requests, so this part is the server's or a shared program's |
| Asks for a new name | 26 | see below | a kernel or shared name each |

The 26, by what they are for:

- **What a pack file says (10):** `Brain`, `Languages`, `SiteSettings`, `ChromeSettings`, `PhoneSettings`, `ThemeSettings`, `Page`, `Post`, `PieceDef`, `SettingsGroup`.
- **Checking and writing it (8):** `begin_write_in`, `install_batch`, `library: sync`, `refuse_place_writes`, `style_problems`, `acts_of`, `to_db`, `EntityDef`.
- **The running site and its files (3):** `AppState`, `storage: Kind`, `storage: SITE_SUBJECT`.
- **What another row answers (5):** `booking_facts: sample_rows`, `shop_facts: sample_rows`, `brand: current`, `language: available`, `language: retired`.

Two rows that leave first would take names with them: "Page builder and look" holds what a pack file says
about pages and look, "Languages" holds `wording` and `language`.

## The first step (`2000f50c2`)

The recipe command is handed a running site; the program puts it together in one place (`open_site` in
`main.rs`). No kernel change, no new name.

| | before | after |
|---|---|---|
| Lines of the row | 5,712 | 5,708 |
| Doors | 39 | 35 (`Config`, `SiteModule`, `build_state`, `capabilities`) |
| Calls | 39 | 39 |
| `main.rs` lines | 1,565 | 1,533 |

Checked: 11 packs and 1 recipe applied and previewed (`--dry-run`, real, `--demo`) by the program before and
after give the same output and the same rows (ids, times and hashes left out); `scripts/boundary-check`,
`cargo fmt --check`, clippy with `mcp,charges,content,channels` and leads-only; a new test
(`crates/server/tests/recipe_order.rs`), red when the site is opened before the recipe is read.

The numbers in `LEAVES.md` are left as they are.
