# Languages to 0: 1,508 lines, half a page

31 December 2026, code read on `train/4` `be1fb55e7`. **Nothing is moved, nothing was run** but the row's counter
(`LEAVES_ROW="Languages"`: 1,508 lines, 17 doors, 51 calls). For F and 5.

| Files | Lines | What it does for a person | Proposed | Door missing |
|---|---|---|---|---|
| `core/portuguese.rs` | 43 | a visitor reading Portuguese sees days and times as Portugal writes them | **Stays: kernel**: the `appointments` module calls it through the sdk, beside `booking.rs` and `karb-words` | none, a line |
| `core/settings/languages.rs`, `core/base_lang.rs`, `core/wording.rs` | 136 | the owner's choice of languages; a module's own words on its pages | **Stays: kernel**: the module registry, the proposal cards and settings call them | none, a line in `LEAVES.md` |
| `core/translation.rs` | 335 | a translation is saved or removed, with its event, and flagged when the source changed | **Stays: kernel**: writes the kernel's own tables and knows page, post, site, chrome | none, a line |
| `server/translations_import.rs` | 156 | the operator loads translations from a file | **Stays: server**: a command line is the host's (`m.tool` is refused) | none, a line |
| `server/api/translations.rs`, `server/translations_view.rs` | 173 | the translator sees base text beside translation; the operator lists what is missing | a shared program, `karb-translations` | the kernel's `base_fields` and `get` for one record; the site's languages (`site()`, listed, not built); `missing` reads `site_page` and `site_post` |
| `server/language.rs` | 665 | a visitor reads the site in a second language | with the public pages, not before | `site().languages`; reads of translated pages and posts |

**Commits, each green alone**

1. The four **Stays** lines in `LEAVES.md`, after F's yes (670 lines leave the row; no code).
2. The translator's view as a program (173), after F says how it reads one record's base and translation.
3. `language.rs` (665): no commit is planned here. It is the public side's.

**So no code can move today, and 0 is not reachable in this row alone:** 670 lines are a question of listing, 838 wait for a door or for the
public pages.
