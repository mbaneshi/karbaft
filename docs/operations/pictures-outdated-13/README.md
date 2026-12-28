# Thirteen outdated reference pictures, beside today's site (2026-12-28)

**For the founder's yes or no.** Each sheet shows the reference and dev 67052936f side by side, the differing area in a pink frame, header and footer once more in full size.
No reference was drawn again, no limit changed. How they were found: `../2026-12-28-flickering-pictures.md`, section 5.

| Sheet | Counted / allowed | What differs |
|---|---|---|
| [01](01-home-law-light-1280-full.png) two-brands.spec.ts/home-law-light-1280-full.png | 4,467 / 4,487 | header and footer |
| [02](02-home-law-light-1280-none.png) two-brands.spec.ts/home-law-light-1280-none.png | 4,467 / 4,487 | header and footer |
| [03](03-home-karbaft-light-1280-full.png) two-brands.spec.ts/home-karbaft-light-1280-full.png | 4,415 / 4,487 | header and footer |
| [04](04-home-karbaft-light-1280-none.png) two-brands.spec.ts/home-karbaft-light-1280-none.png | 4,415 / 4,487 | header and footer |
| [05](05-type-pair-vazirmatn.png) type-pairs.spec.ts/type-pair-vazirmatn.png | 4,415 / 4,487 | header and footer |
| [06](06-type-pair-lalezar-vazirmatn.png) type-pairs.spec.ts/type-pair-lalezar-vazirmatn.png | 4,397 / 4,480 | header and footer |
| [07](07-home-light-accent-dark-1280-full.png) two-brands.spec.ts/home-light-accent-dark-1280-full.png | 3,650 / 3,770 | header and footer |
| [08](08-home-light-accent-dark-1280-none.png) two-brands.spec.ts/home-light-accent-dark-1280-none.png | 3,650 / 3,770 | header and footer |
| [09](09-type-pair-markazi.png) type-pairs.spec.ts/type-pair-markazi.png | 4,260 / 4,480 | header and footer |
| [10](10-type-pair-estedad.png) type-pairs.spec.ts/type-pair-estedad.png | 4,250 / 4,480 | header and footer |
| [11](11-look-neo-light-accent.png) looks.spec.ts/look-neo-light-accent.png | 2,127 / 2,304 | header only |
| [12](12-look-neo-karbaft.png) looks.spec.ts/look-neo-karbaft.png | 2,073 / 2,304 | header only |
| [13](13-look-neo-law.png) looks.spec.ts/look-neo-law.png | 2,068 / 2,304 | header only |

Everything else on each page is the same, pixel for pixel. The three `look-neo` pictures show only the first screen, so they say nothing about the footer.

What differs, the same in all of them:

1. **Header and footer stand in line with the page's column**, no longer at the edges of the screen (4a1be89d9, b0aedf1fa).
2. **Karbaft's own icon is gone** from sites without a logo of their own (6ddcc9af4: "Until a logo is uploaded the header and footer show the site's name alone").
3. **Footer only: the link «حریم خصوصی» is gone.** The footer shows it only when the site has a published privacy page, and these test sites have none. A site with such a page
   keeps its link.

All three were made on purpose. The words that stayed are the same pixels in their new place; the light-and-dark button differs by a shade of at most 15 of 255 at its edge.
