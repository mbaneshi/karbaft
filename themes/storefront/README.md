# storefront: a reusable Karbaft theme package

Full-bleed hero with optional video, sticky header, three-column footer, tiered shop catalogue and product pages.
It contains **no client text**. Everything specific to one site lives in that site's overlay.

## Layout

    theme.toml            name, version, engine range, token list
    blocks/ shop/ blog.html   templates that replace the engine's defaults of the same name
    css/look.css          the look; reads CSS variables with neutral defaults
    site/data.html        STUB of the site data (a site overlay replaces it)
    tools/build.py        composes package + site overlay into a deployable theme

## A site overlay (private, one per site)

    site.toml             theme + version it was built for
    site/data.html        {% set d = {contact, photos, hero_video, strings{en,ar,...}} %}
    css/tokens.css        :root{--ink,--navy,--orange,--orange-strong,--paper,--water}
    static/               photos, hero video (served at /static/...)
    pack/                 the pack (pages, chrome, seed rows, media)
    leakcheck.txt         terms the generic package must never contain

## Build

    python3 tools/build.py --engine-themes <karbaft>/themes/default --site <overlay> --out <dir>

Output: `<dir>/active/` (copy to `<data_dir>/themes/active`), `<dir>/pack/`, `MANIFEST.json` (sha256 per file) and a `.tar.gz`.
The build fails if the package leaks a term from `leakcheck.txt`, or if the engine's `base.html` no longer has the injection point.

## Why the data is inlined at build time

The engine registers only template names its default theme already has, so a theme cannot ship `site/data.html` as a partial.
The build replaces the `{#@site-data#}` marker with the site's `{% set d = ... %}`. A core change that loads every `.html` under
`themes/active` would let the package `import` it instead; the source would not change.

## Not covered (needs core)

second hero button, links inside cards, Arabic for shop pages and posts, Safari range requests for the hero video,
`/en/...` URL compatibility.
