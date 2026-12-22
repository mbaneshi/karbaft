# The site recipe

A recipe is one small JSON file of choices that becomes a site. It names an industry pack, how the site should look, its languages and the business it is for. Box: engine.

```
karb pack apply --config site.toml --recipe recipe.json [--dry-run]
```

`--recipe` stands in place of `--pack`, `--vars` and `--direction`. Everything else is `pack apply` as it was (`docs/guides/pack-format.md`): it adds only what the site lacks, and a dry run writes nothing. The recipe is read and checked before the site is opened, so a bad file changes nothing.

## The file

```json
{
  "recipe": 1,
  "pack": "packs/dental",
  "direction": "calm",
  "theme": { "look": "minimal", "primary": "#2B5F8A" },
  "languages": { "base": "fa", "enabled": ["en"] },
  "business": {
    "business_name": "دندان‌پزشکی نمونه",
    "city": "شیراز",
    "phone": "071-1234567",
    "address": "خیابان نمونه، پلاک ۱"
  }
}
```

| Key | Holds | Maps onto |
|---|---|---|
| `recipe` | The format, `1` | — |
| `pack` | A built-in pack name or a pack directory | `--pack` |
| `direction` | One of the pack's directions (`karb pack directions` lists them) | `--direction` |
| `theme.look` | A look id from `design/tokens/looks.json` | the theme's `look` |
| `theme.primary`, `theme.accent` | Brand colours, `#RRGGBB`; giving one sets the theme's colours to the business's own | the theme's `primary`, `accent`, `preset: custom` |
| `theme.type_pair` | The pair of typefaces, by the theme's id | the theme's `type_pair` |
| `theme.roundness` | `sharp`, `soft` or `round` | the theme's `roundness` |
| `languages` | `base` and `enabled` | the pack's `languages` |
| `business` | `business_name`, `city`, `phone`, `mobile`, `address`, `map_link`, `instagram`, `hours`, `tagline` | the lines of a `--vars` file, with the same limits and checks |

Only `recipe` and `pack` are required. An unknown key refuses the file. The JSON Schema is `packs/recipe.schema.json`; a test keeps it equal to the type in `crates/server/src/recipe.rs`.

The theme keys are applied on top of the direction's theme, so a recipe may take a direction's colours and change only its look.

## What to know

- The base language decides the reading direction of the pages (`fa` and `ar` right to left, `en` left to right). It does not translate the pack's text: a Persian pack with base `en` keeps its Persian words.
- One recipe on two fresh sites gives the same pages. Only the stored address of each picture (`/media/<id>`) is new per site.
- A refusal names the key at fault, never the value a person typed.
