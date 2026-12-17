# The translations file

`karb translations import --config <config.toml> --file <translations.json> [--dry-run]`
loads translations for pages and for the site's name, tagline and menu. It works as
the operator through the audited `translation.set` command. The pack format does not change.

The whole file is checked before anything is written. If any row is wrong, the command
lists every wrong row (`row 5: …`) and writes nothing. Running the same file again
changes nothing. `--dry-run` prints what would change and writes nothing.

## Shape

A JSON array of rows:

```json
[
  {"target": "settings:site", "lang": "en", "published": true,
   "fields": {"name": "Farzanica", "tagline": "…"}},
  {"target": "settings:chrome", "lang": "en", "published": true,
   "fields": {"menu:/about/label": "About", "footer_note": "…"}},
  {"target": "page:about", "lang": "en", "published": true,
   "fields": {"title": "About", "block:b1/title": "Hello", "block:b2/markdown": "…"}}
]
```

- `target`: `page:<slug>`, `settings:site` or `settings:chrome`.
- `lang`: `ar` or `en`. It must already be in the site's `languages` setting (`enabled`).
- `published`: show this language's version to visitors. Every translatable field of
  the target must be filled first. A language is public only when the home page,
  the site name and (if the menu has labels) the menu are published.
- `fields`: path → text. An empty text removes the field.

## Field paths

| Path | Text |
|---|---|
| `title` | the page's title |
| `block:<id>/<prop>` | a block prop: `hero` has `title`, `subtitle`, `cta_label`, `image_alt`; `text` has `markdown` |
| `name`, `tagline` | the site (`settings:site`) |
| `header_cta_label`, `footer_note` | the chrome (`settings:chrome`) |
| `menu:<href>/label`, `footer_link:<href>/label` | a menu or footer link label, keyed by its link |

Blocks with lists of items (`cards`, `services`, …) cannot be translated yet.
Internal Markdown links such as `[x](/about)` become `/en/about` on the English site.
