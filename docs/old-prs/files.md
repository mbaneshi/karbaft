# Old pull requests: files, pictures, documents

Owner: `export`. Branch `claude/old-prs-files`. Base `train/v0.18.36` (`9ca369a13`).
Written 28 December 2026.

| PR | Verdict | Size | Against the base |
|---|---|---|---|
| #956 lossy WebP served as uploaded | take | 2 files, +137 -9 | not in the base; merges without conflict (1461 commits behind) |
| #1083 the document reader shuts itself in | take | 7 files, +460 -24 | not in the base; merges without conflict (1186 commits behind) |
| #1408 lopdf 0.42 to 0.48 | discard: no released `pdf-extract` takes a lopdf newer than 0.42 | 3 files, +143 -139 | merges, does not build |

## #956: take

The base still saves an uploaded lossy WebP again without loss, several times
larger (`crates/core/src/storage/media.rs`, the ruling at the top).

Before `dev`, the founder's: the `core-change` label (the PR's `label` check is
red for it), and one narrowed ruling. "The original is never served as site
media" gets one exception: a WebP of one lossy frame and nothing else is served
byte for byte. That form has no place for camera metadata.

## #1083: take

Its base branch `feat/read-documents` (#1010) is merged and in the train. The
reader in the train does not have this piece.

New libraries, both Linux only:

- `landlock`: takes the file system away from the reader (no file is opened).
- `seccompiler`: refuses the system calls a parser has no use for (sockets,
  starting programs, reaching other processes, changing a file's mode or owner).

On a host whose kernel offers one of the two but not the other, or neither,
reading goes on. The reply names what stays open (`files`, `network`,
`processes`) and the server logs it once.

## #1408: discard, lopdf stays on 0.42

`pdf-extract` 0.12.1 is its newest release and requires lopdf `^0.42`. The reader
hands its lopdf document to `pdf_extract::output_doc_page` (`pdf.rs:69`), so a
0.48 document is another type and cannot be passed. The other build errors
(`get_page_content` returns the bytes, real numbers are `f64`) are small, but
repairing them does not repair this one. Two copies of lopdf, with each file
written out and read again between them, is not worth it.

Take it again when `pdf-extract` moves. Until then the weekly update will offer
it again.
