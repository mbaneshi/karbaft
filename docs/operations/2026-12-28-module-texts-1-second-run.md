# Second run: fewer language lines outside the kernel (`claude/module-texts-1`, `9561e235f`)

Session 13, 28 December, 10:26 Tehran. I wrote none of it. Joined with dev `2d894e94a` without conflict, tree `fc4db4673`. Cloud container, one run each, default modules.

**Green, and the fall is real. It can go in.**

| Ran on the joined tree | Result |
|---|---|
| `cargo test -p karb-core --test debt_guard` | 12 passed, 0 failed |
| `cargo test -p karb-module-leads` | 30 passed, 0 failed |
| `cargo test -p karb-server --lib --test portuguese --test plans` | 194, 18 and 6 passed, 0 failed |
| besides, 11 server suites that use addresses with a language or the sample site (`language_public` 52, `layout_render` 33, `home_export` 28, `compositions` 21 and seven more) | 184 passed, 0 failed |
| clippy for server and leads with `-D warnings`, `cargo fmt --check`, `boundary-check`, `boundary-rises` | clean |

## 1. Is the fall real? Line by line, 78 to 69

| Where | Lines | Gone, or written differently |
|---|---|---|
| `language::parse` | 4 | gone: a new language needs no line there any more |
| plan pages | 2 | gone: one decision stood three times and now stands once. The third line stays, and with it the debt itself: these pages speak Persian only |
| brand of the sample site | 1 | gone: two match lines became one exception |
| leads, `owner_text` and `owner_sms` | 2 | gone from the program, moved into the tests, which the guard does not count. Honest: nothing outside the tests called them; the hook words the alert through `alert` with the site's language |

So seven are gone altogether and two were dead code. None is hidden in another spelling. The 47 to 45 are the two match lines of the brand.

## 2. Which planted fault turned which test red

| Planted | Result |
|---|---|
| `parse` accepts "FA" | `a_code_in_an_address_is_exactly_the_kernels_own` red |
| `parse` accepts the unknown code "fr" | the same test red |
| the brand is asked in `pt` | `the_brand_is_asked_in_the_page_language_or_english` red |
| a Portuguese site serves the plan pages | `persian_only_pages_are_not_served` red |
| one more language line in the server | `languages_named_outside_the_kernel_may_only_fall` red |

## 3. What would a fifth language get from `brand_code`?

Read, not run: there is no fifth language to run it with.

- Before: the brand's English name. Now: the brand's name in that language if `brand.toml` lists one, else the name in Latin letters (`Brand::local_name`). With no brand: "our team", as before.
- Both brands in the repository list no English name, so English already gives the Latin one: the same result as before. Only a brand with an English name different from its Latin one would show a difference.
- That is the better behaviour, and it needs no line in the test: the test can only name languages that exist.

An idea, not a condition: `brand_code` may not be needed at all. `local_name("pt")` falls back to the Latin name by itself, so `brand.fill(text, lang.as_str())` gives the same for both brands. That would be one language line less, 69 to 68. Only a brand that lists `en` and not `pt` would differ.

## Not covered

The other server suites, other module selections, a browser. The whole check comes with the version.
