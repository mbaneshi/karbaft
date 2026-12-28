Status: finished (the measure and its tests). Stuck: nothing calls it, because the place where a save measures is not there yet. Next: `engine-spec` calls `judge` from that place.

# The weight of a page (warning only, FD-84)

Code: `crates/server/src/page_weight.rs`. Tests: `crates/server/tests/page_weight.rs`. No kernel change, no new library, nothing stored.

## What is counted
The bytes of the HTML, CSS and script as Rust renders them, plus the stored size of every font, picture, video and linked file the page names, each once. A picture with several sizes counts as the one a phone takes (640 wide); a video counts its first source. Sizes are as stored or written, before any compression. Every font face a stylesheet declares counts, so fonts are an upper bound. An address whose size is not known is listed, not guessed.

The default theme's home page (the golden fixture, with its font): 143,913 bytes.

## When it warns
The page is over `PAGE_BYTES` (1 MiB, **a proposal**) and the save added weight. The warning names one file the owner chose: the smallest that alone brings the page under, else the largest. It never refuses. The fixed 2 KiB of decorative script is checked by `tests/public.rs` and is not judged a second time.

## For `engine-spec`: one place, one function
No save-time place was found on `origin` (`claude/see-through-measure` measures, and says nothing calls it yet). Proposed shape, so that there are not two:

```rust
pub fn judge(before: Option<&Weight>, after: &Weight) -> Vec<Finding>;
pub struct Finding { measure, level: Level /* Refuse | Warn */, found, limit, nearest }
```

- Gathering (`weigh`) is apart from judging. The other measures add their facts to what `judge` receives and their findings to what it returns; `Finding` and `Level` are the one vocabulary for both.
- `weigh` needs the rendered page, which only the server has. If the save place is in the kernel, the server hands it the `Weight`; `Finding` then moves to the kernel with it.
- `found` and `limit` are bytes here; a contrast needs its own unit, to be settled when it joins.

## Not done
- Not wired into a save, and no warning is shown to anyone: both wait for that place, and showing it changes the look.
- The lookup for uploaded pictures' stored sizes is the caller's (`stored`); it is not written.
- Pictures named only by a script are not seen.
