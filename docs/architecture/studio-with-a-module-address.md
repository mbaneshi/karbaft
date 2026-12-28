# Studio's three signed-in routes with "a module's address"

A second case beside offers, so the name is not shaped for one. Source:
`crates/server/src/api/studio.rs`, `studio_brand.rs`. No kernel code here; the
declarations are sketches, not a proposed signature.

The file has three routes. (The door table's 6 is how often `CurrentUser`
appears in the row.)

## 1. The starter

```
GET /studio/templates/tip/starter?story=
who:     signed in, studio_composition:write
answers: a command of the module, its result as JSON
```

Fits, once the address can answer JSON. The handler's one read
(`SELECT DISTINCT pack_id FROM pack_seed`) moves into the command; who owns
that table is a separate question.

## 2. The preview

```
GET /studio/compositions/{id}/pages/{page}/preview
who:     signed in, studio_composition:read
answers: the module's own code: PNG bytes, or 304
```

Fits: the path, the permission, module off, not found.

Does not fit:
- The answer is bytes with `ETag`, `Cache-Control` and `nosniff`, and the
  request's `If-None-Match` is read.
- It is neither a template nor a command. Drawing runs off the async threads,
  in a queue of one; when the queue is full the answer is 429. The queue can
  live in the module crate, beside the renderer.
- The site's name, logo, theme and address (`studio_brand`) are not an
  address's business. They need the theme name and a files name.

## 3. The export

```
POST /studio/compositions/{id}/export
who:     signed in, studio_composition:write AND storage:write
answers: the module's own code, JSON
```

Fits: two permissions, if "who" takes a list. The origin check.

Does not fit "run a command":
- A command is one write transaction. The export draws for seconds per page and
  must not hold the write lock meanwhile.
- It writes files. Nothing is uploaded by the user: the server makes the files
  and puts them in the site's storage, checks the site's cap, and deletes what
  it stored if a later page fails. An address gives none of this.
- It keeps running when the caller hangs up.
- It stores an event with values (`studio_composition.exported`,
  `{version, pages}`). The open `Tx::audit` writes field names only. Changing
  what the event stores would change stored data, so it needs a name of its own.
- Its own error code `studio.export.partial` names the files left behind.

## What follows for the name

| Route | As named | Needs more |
|---|---|---|
| starter | no: it answers JSON | JSON answers |
| preview | no | the module's own code; bytes and request headers; theme and files names |
| export | no | the module's own code; files, an event with values |

`CurrentUser` leaves the row only when all three routes move. So with Studio as
the second case, the choice to make is this one: does an address only run a
command, or can it also hand the request to the module's own code, as a public
page hands its GET to `load`?
