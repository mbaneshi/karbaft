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
   "fields": {"name": "Sample customer 1", "tagline": "…"}},
  {"target": "settings:chrome", "lang": "en", "published": true,
   "fields": {"menu:/about/label": "About", "footer_note": "…"}},
  {"target": "page:about", "lang": "en", "published": true,
   "fields": {"title": "About", "block:b1/title": "Hello", "block:b2/markdown": "…"}}
]
```

- `target`: `page:<slug>`, `post:<slug>`, `settings:site` or `settings:chrome`.
- `lang`: `fa`, `ar` or `en`: a second language of the site, never its base language. It must already be in the site's `languages` setting (`enabled`).
- `published`: show this language's version to visitors. Left out, the stored value stays
  (a new translation is a draft). Every translatable field of the target must be filled
  first, and the translated text must fit the block or setting it goes into (a hero title
  is at most 120 characters, a menu label 40). A page with blocks other than `hero` and
  `text` cannot be published yet (their text has no translation slot until slice 2b).
  A language is public only when the home page, the site name and the menu and footer
  (`settings:chrome`, which may have no fields) are published. A page with no published
  translation sends `/en/<slug>` to the base page.
- `fields`: path → text. An empty text removes the field.

## Field paths

| Path | Text |
|---|---|
| `title` | the page's title |
| `block:<id>/<prop>` | a block prop (the visible text of every built-in block: `hero` has `title`, `subtitle`, `cta_label`, `image_alt`; `text` has `markdown`; and so on; never links, image sources or phone numbers) |
| `block:<id>/<list>/<prop>#<hash>` | a prop of one item in a list (`items`, `rows`, `buttons`). `<hash>` identifies the item by its Persian text, so reordering the items keeps each translation with its text; if the Persian text is edited, the translation is dropped and the field is missing again. Get these paths from `karb translations missing` rather than writing them by hand |
| `title`, `body` | a post (`post:<slug>`): its title and Markdown body |
| `name`, `tagline` | the site (`settings:site`) |
| `header_cta_label`, `footer_note` | the chrome (`settings:chrome`) |
| `menu:<href>/label`, `footer_link:<href>/label` | a menu or footer link label, keyed by its link |

Pages with blocks added by modules (the shop, for one) cannot be published in a second language yet.

## Finding what is left

`karb translations missing --config <config.toml> --lang en` prints a file in this shape with every field still to translate (or whose Persian text changed), each holding its Persian text. Replace the texts with translations and feed the file to `import`. The dashboard's «ترجمه‌ها» screen shows the same thing beside an editor.
Internal Markdown links such as `[x](/about)` become `/en/about` on the English site.
