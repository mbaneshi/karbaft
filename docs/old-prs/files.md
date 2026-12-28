# Old pull requests: files, pictures, documents

Owner: `export`. Written 28 December 2026.

| PR | Verdict | Where |
|---|---|---|
| #956 lossy WebP served as uploaded | take | `claude/old-prs-files`, waits for the founder's yes |
| #1083 the document reader shuts itself in | take | `claude/reader-locks` (this branch) |
| #1408 lopdf 0.42 to 0.48 | discard: no released `pdf-extract` takes a lopdf newer than 0.42 | nowhere |

## #956: take

The picture is served as uploaded.

## #1083: take

This branch: `train/v0.18.37` (`a76d408cc`), then #1083 at `428f55083`, then the
filter covering open descriptors and x32 call numbers, then the two guards being
required, then the reader starting threads and no other process. No file of the
four shared ones is touched.

New libraries, both Linux only:

- `landlock`: takes the file system away from the reader (no file is opened).
- `seccompiler`: refuses the system calls a parser has no use for (sockets,
  starting programs, reaching other processes, changing a file's mode or owner).

Both guards are required to read a document. On a host without them the owner is
told in one line (Persian and English), no file is fetched, and the rest of the
site works. No setting changes this. At start-up the server logs once whether
documents can be read on the host.

- Oldest kernel: **Linux 5.13**, with Landlock built in and switched on (the
  `lsm=` list), and seccomp filters. Ubuntu 22.04 and newer are above it;
  Debian 11 (5.10) is below it.
- A release build reads only on Linux x86_64 and aarch64. A development build on
  macOS also reads, for tests; a release build that could do so does not compile.

Checked on Linux x86_64, kernel 6.18:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| clippy, workspace and `karb-server` leads-only, all targets, warnings refused | clean |
| `karb-docs` tests, usual and static musl: guard missing, guard not starting, both present | pass |
| `karb-docs` clippy for aarch64 Linux, and for macOS in development and release | clean |
| `karb-core` and `karb-server` tests, dashboard built in this tree | pass |
| dashboard `check`, `vitest`, `build` | clean, 1880 pass |

Not checked: aarch64 and macOS were not run; no real older kernel or container
(a missing guard is stood in for by a filter); no static server binary built; no
browser test.

## #1408: discard, lopdf stays on 0.42

`pdf-extract` 0.12.1 is its newest release and requires lopdf `^0.42`. The reader
hands its lopdf document to `pdf_extract::output_doc_page`, so a 0.48 document
is another type and cannot be passed. Repairing the other build errors does not
repair this one. Take it again when `pdf-extract` moves; until then the weekly
update will offer it again.
