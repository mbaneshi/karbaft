# The files service leaves the kernel: by use, before and after

**Verdict (steward worker 2, 31 December 2026, 07:15 UTC): THE SAME.** New `9d6515b71` (`claude/files-step-files`: the service in a crate of its own, its SQL in one folder), old `0053dc994`, which lies directly under it. 2,286 requests to each, 5,064 lines written down, **0 differ**; run twice with this script.

| | Commit | SHA-256 of the program | `karb --version` |
|---|---|---|---|
| old | `0053dc994` | `0693605189a229d229d3ea53c2e52e31ca4750ff1893f64b00ecd5b169f62d3c` | 0.18.55-245-g0053dc994 |
| new | `9d6515b71` | `9da3ef1de76f09ccb3fcb3bdb9c2b6dc62e5891c78cdb05ec28bfa136505854a` | 0.18.55-254-g9d6515b71 |

`train/4`, `99ce2aaa4` against `326b4775d` (31 December, 09:44 UTC): 5,064 lines, 0 differ.

Before that, the move alone, `f4165cd57` against `55924c08f`: 5,045 lines, 0 differ.

**It can see a difference.** With `planted.patch` on the new program (a link gives one download too many; a deleted picture leaves its first small copy on the disk) 266 lines differ, and both faults are among them: `[shared 2]` answers 302 for 410, and 144 files lie on the disk for 143.

**One run said 6.** It was one line, three times: of sixteen uploads sent at the same moment, two were logged in the other order. The old program differs from itself in the same 6 lines between two of its runs. The script now writes such neighbours in one order.

## What is asked

Once with the site in Persian, once in English; all data invented:

- **types**, as a file and as media: seven pictures (JPEG, PNG with and without transparency, WebP, GIF, grey, tiny) and twenty other files, among them HTML, SVG, a program, wrong, missing and overlong types, a picture called text and HTML called a picture, a picture cut short. Each is taken by its address, by HEAD, in part, as a preview and as media in four or five widths; the bytes and the size of every picture are compared.
- **names**: thirty, Persian with half-spaces and digits, direction marks, paths, quotes, line breaks, NUL, 1,000 letters, nothing.
- **sizes**: 0 to 3 MB around the 1 MB limit, with a length and chunked; **in parts**: 6.4 MB, parts reversed, missing, with a wrong tag, none, more and fewer bytes than said, given up, finished twice, sent late.
- **links**: 1 hour to 30 days and beyond, two downloads, twelve at once on a link for three, expired, taken back, changed by a letter; **the signed address** with each of its fields changed, emptied and left out, expired by a second, signed for another key.
- **whose it is**: one customer, another, nobody, a made-up cookie, a writer and the owner, each at the files of all of them: list, take, preview, share, begin, delete, set room.
- **no room**: a customer's quota, sixteen uploads at once into room for six, the whole site full.
- **the assistant**: text, Word, PDF, a program, an empty, a broken and a long file, a customer's file, up to three pictures; what the model was sent is compared.
- **deleted**, then asked for by every old address; **an account erased** with its files; **a backup restored** with a copy of the files as a site of its own, its overdue files swept at the start.
- At four moments the four tables, every event and every file on the disk.

## Not asked

An S3 bucket (only the disk) · storage paid from the wallet · an upload that stalls or is cut off · the pictures a pack or the studio puts in · a signed address waited out for its ten minutes (it was signed again with an earlier end) · a customer's session comes from the database, since no SMS can be read.

## Again

```
scripts/by-use <old> <new> --config=docs/operations/by-use/files/site.toml --features=leads,shop,studio,cad \
    --dashboard=none -- python3 docs/operations/by-use/files/files.py
```

It needs Pillow, about two minutes for each build and 100 seconds for the walk.
