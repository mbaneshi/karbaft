# A file in, a file out, by use (519d148b8)

**Verdict: it works as k1's page says.** Run by `provision-fixes`, a second
session, on a debug build of the server listening on a local port, with a test
module (no shipped module has such an address yet). A throwaway test, not kept.

- Sizes: 0, 7 and 8 bytes under a limit of 8 are taken, 9 is 413; 4 MiB to the
  byte comes back the same, one more is 413; chunked bodies alike; a length
  said as 1 GB is 413.
- Types: any type is taken. HTML, SVG, XHTML and JavaScript go out as
  `application/octet-stream`, attachment, `nosniff`.
- Names: Persian kept; a path loses all but its last part; line breaks, quotes,
  direction marks and NUL are dropped; a name of 1,000 letters is cut.
- Cut off half way: the module is not asked, and the next call is served.
- 24 files of 1 MiB at once: each got its own bytes and name back.
- Who: no session 401, without the right 403, from another site 403. A visitor's
  address takes a file without a session and keeps its limit of size.
- Module off: 404 (401 with no session), and the module is not asked.
- After the refused ones no new file is on disk; none of the calls logged an event.
