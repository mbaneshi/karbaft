# Kernel line claims: history

**Since 31 December 2026 nobody writes a file here.** The founder decided that the kernel's line count stops nothing any more: the test F20 in `crates/core/tests/architecture.rs` prints the number and the difference to the sum of these files. What is here stays, as the record of what each change added and why.

How it was until then:

The kernel has a size limit (test F20 in `crates/core/tests/architecture.rs`). The limit is the base constant there plus every claim in this folder.

A pull request that changes the size of `crates/core/src` adds **one file here**, named `<issue>-<short-name>.txt`, for example `725-documents.txt`:

```
# Versioned documents for pages and the theme (core-change, #725).
# 31,846 lines before, 32,848 after.
1002
```

Lines starting with `#` say why. Exactly one line holds the signed line count: positive when the kernel grows, negative when code leaves it. Measure the count on the branch after rebasing; if a later rebase changes it, update the number in your own file.

Every claim is its own file, so two lanes never edit the same line and never conflict over the limit. A kernel pull request is run by a second session before it merges (ADR 0024, FD-63).
