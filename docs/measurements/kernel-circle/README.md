# Lines of the kernel that lie in a circle: the rule, and what the counts can't see

Written 28 December 2026 by session 5. Kept here so that anyone can count again. Session 7 writes its own count from this rule before it reads the scripts.

## The rule

- **Area:** a file or folder directly in `crates/core/src`. `lib.rs` is not an area; a name it re-exports stands for the area it comes from.
- **Reference A to B:** code of area A holds a path that starts at the crate's root (`crate::`, or as many `super::` as lead there) and whose next name is area B or a name re-exported from B. In `crate::{a, b::c}` every first name counts. One such place makes the edge A to B; more places don't make it stronger.
- **Not counted as references:** comments, doc comments, the insides of strings, and items under `#[cfg(test)]`.
- **Lines of an area:** all lines of its files, comments, blank lines and tests included.
- **In a circle:** A reaches B and B reaches A, following edges. The number is the sum of the lines of all such areas.
- **Free of the page builder and the module list:** areas that reach none of `module`, `site` and `view`.

## What a count of this kind can't see

Paths that a macro produces; a type used without its path (through a method's return value); the dependencies of other crates on these areas; whether an edge is one constant or a real tie. **A build outranks every count:** if the kernel compiles in two crates along the line, that is the result, and the table says whether it was reached.

## Files

| File | What it is |
|---|---|
| `kernel-circle-WRONG.py` | the first script. Wrong: it missed 16 references. Kept to show the fault |
| `lexcircle.py REV...` | the second one, a small lexer instead of regular expressions |
| `cuts.py REV [STEPS]` | which edges hold the circle, by calculation |
| `crates/core/tests/architecture.rs` on `refactor/page-builder-ties` | the port that runs with the tests; drops only a test module at the end of a file |

"Before" is `v0.18.35`, as everywhere in this folder. The way from there to `dev` b812767b8, which got worse, belongs in the table.
