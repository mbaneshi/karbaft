# Vendored fonts

Every face a public page can load. All are served from this site
(`/static/<file>`), never from another host. A page loads only the faces its
type pair uses (`themes/default/base.html`; pairs in
`crates/core/src/theme/derive.rs`).

All four are licensed under the SIL Open Font License 1.1, checked from the
`OFL.txt` in each upstream repository at the commit below. None declares a
Reserved Font Name, so a subset may keep the family name. The licence text is
in `NOTICE` at the repository root.

| File | Family | Used by pair | Upstream | Version, commit | Bytes | sha256 |
|---|---|---|---|---|---|---|
| `vazirmatn.woff2` | Vazirmatn (variable, wght 100 to 900) | `vazirmatn`, `vazirmatn-display`, `vazirmatn-system`, `lalezar-vazirmatn` body; fallback of every pair | https://github.com/rastikerdar/vazirmatn | v33.003, `83629f877e8f084cc07b47030b5d3a0ff06c76ec`, file `fonts/webfonts/Vazirmatn[wght].woff2` | 111,152 | `4e3fa217d38fdafc1fea4414ceb58ca5e662cf0ab5fa735a8c8c20e8b42cad92` |
| `markazi-text.woff2` | Markazi Text (variable, wght 400 to 700), a naskh text face | `markazi` | https://github.com/BornaIz/markazitext | 1.001, `a876c4f0111b96f407741a877e79f207e9117338`, file `fonts/variable/MarkaziText[wght].ttf` | 73,376 | `4c5a548f5fb020c7262c1073c6eece8861dbf7f651198ce44fb7e80fd159e275` |
| `estedad.woff2` | Estedad (variable, wght 100 to 900), a sans | `estedad` | https://github.com/aminabedi68/Estedad | 8.5, `97d10596b3a260c040336199c2e83a6305d37663`, file `fonts/Estedad[wght].ttf` | 75,096 | `15747aff476b72c85fc9399cf97fa476c1160d2f5c5ca2e45225f4c38b52a9f2` |
| `lalezar.woff2` | Lalezar (one weight), a display face for headings | `lalezar-vazirmatn` headings | https://github.com/BornaIz/Lalezar | 1.004, `238701c4241f207e92515f845a199be9131c1109`, file `fonts/Lalezar-Regular.ttf` | 54,148 | `51f7cb9f2711a2f42f48bb51e278a09718b16f2ab125c8011776da981f16612b` |

Upstream source files, sha256: `MarkaziText[wght].ttf`
`424b7331681160ff2a4b209bfc356ea9564d429a7daea43ee4dc28de8ff4f9fe`,
`Estedad[wght].ttf` `3134e31a27d58e615967e714c7799fbfa2de952876f8597b33dc57ffe0e99d03`,
`Lalezar-Regular.ttf` `7b80807bc831f141de0f7dcf6816412bf0c548968d548c5156ca388733390ea9`.

Lalezar's newest tag is 1.003 (2016); the pinned commit is the later 1.004
build with the OpenType features fixed for Google Fonts (2017-02-28), the
head of its default branch.

## Vazirmatn

Copied unchanged from the upstream release (the sha256 above is the upstream
file's). It is not subset: it is the character set the other three are cut to.

## How the other three were made

Subset to Vazirmatn's character set (811 code points: Latin, Arabic and
Persian letters and their presentation forms, Persian and Arabic digits, the
zero-width non-joiner and joiner, punctuation and currency signs), keeping
every OpenType layout feature, the variable axis and the name table. With
fonttools 4.69.1 and brotli 1.2.1:

```sh
U=$(cat unicodes.txt)   # the list below, on one line
uv run --with fonttools==4.69.1 --with brotli==1.2.1 pyftsubset <upstream>.ttf \
  --unicodes="$U" --layout-features='*' --name-IDs='*' --name-languages='*' \
  --flavor=woff2 --output-file=<file>.woff2
```

The output is byte-for-byte reproducible with these versions.

Coverage checked after subsetting: پ چ ژ گ ک ی and the Persian digits ۰ to ۹
are in all three. Markazi Text and Lalezar have no glyph for U+200C (zero-width
non-joiner); it is a default-ignorable character, so the browser's shaper
still breaks the join and draws nothing (checked on a rendered page:
«می‌شود» shapes as two words, and no fallback font is fetched for it).

`unicodes.txt` (Vazirmatn v33.003's cmap):

```
U+0000,U+000D,U+0020-007E,U+00A0-017F,U+018F,U+0192,U+01A0-01A1,U+01AF-01B0,U+01F0,U+01FA-01FF,U+0218-021B,U+0237,U+0259,U+02BC,U+02C6-02C7,U+02C9,U+02D8-02DD,U+02F3,U+0300-0301,U+0303,U+0309,U+030F,U+0323,U+060C-060D,U+0610-0612,U+0615,U+061B,U+061F,U+0621-063A,U+063D,U+0640-0658,U+065A-065B,U+0660-0671,U+0674,U+0679,U+067C,U+067E,U+0681,U+0685-0686,U+0688-0689,U+0691,U+0693,U+0695-0696,U+0698,U+069A,U+06A0-06A1,U+06A4,U+06A9-06AD,U+06AF,U+06B5,U+06BA,U+06BC-06BE,U+06C0-06C3,U+06C6-06D0,U+06D2-06D5,U+06DC-06DE,U+06E9,U+06F0-06F9,U+0762-0763,U+2000-2015,U+2017-201E,U+2020-2022,U+2025-2027,U+202A-2030,U+2032-2033,U+2039-203A,U+203C,U+2044,U+2074,U+207F,U+20A3-20A4,U+20A6-20AC,U+20B1,U+20B9-20BA,U+20BC-20BD,U+2105,U+2113,U+2116,U+2122,U+2126,U+212E,U+215B-215E,U+2202,U+2206,U+220E-220F,U+2211-2212,U+2215,U+221A,U+221E,U+222B,U+2248,U+2260,U+2264-2265,U+25CA,U+25CC,U+FB01-FB04,U+FB50-FB51,U+FB56-FB59,U+FB66-FB6D,U+FB7A-FB7D,U+FB88-FB95,U+FB9E-FB9F,U+FBA5,U+FBA7-FBB1,U+FBBF-FBC0,U+FBD3-FBDC,U+FBDE-FBDF,U+FBE2-FBE3,U+FBE8-FBE9,U+FBFC-FBFF,U+FD3E-FD3F,U+FDF2,U+FDFC,U+FE70-FE74,U+FE76-FEFC,U+FEFF,U+FFFC-FFFD
```

## Adding a face

Only SIL OFL 1.1 (or a licence at least as open) from the upstream
repository at a pinned commit; read its `OFL.txt` first. Subset as above, add
a row here and the copyright line in `NOTICE`, and a type pair in the kernel.
