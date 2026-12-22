# Public files beyond pictures

Status: part one built with this document (2026-12-22). Box: engine. The
storage part is kernel (`crates/core/src/storage`); the blocks are catalog
entries in `crates/modules/blocks`.

## What

An owner uploads a PDF, a video or a sound file and puts it on any page: a
download button, a video player, a sound player. These are files published
on purpose, as pictures are today. Nothing private.

## Before this

A stored file is `file` (private) or `media` (public). `media` accepted
four raster picture types only. Public media is served by
`GET /media/{id}?w=` as a re-encoded size. Any other type was a private
file, served only as an attachment to its owner.

## The storage part (kernel)

- The `media` kind also accepts PDF, MP4, WebM, MP3, M4A and OGG. Each is
  recognised by its first bytes, not by its name or the type the browser
  declared. The check runs when a one-call upload arrives and when a
  browser upload completes; a refused file is deleted.
- One public door, `GET /media/{id}/file`, found only for `media` objects
  of these types. A PDF is served as an attachment; a video and a sound
  are served to play in place. `nosniff` on every answer.
- A video that carries the place it was recorded is refused with a plain
  message, because the place cannot be taken out without rewriting the
  file.
- The widget name `file` joins `WIDGETS` in `crates/core/src/definition.rs`.
- Size: a published file is read whole to be checked, so it has the same
  ceiling as a picture's source (20 MiB). Quota is counted as for
  pictures.

## The blocks (group `media`)

| Block | Props | Notes |
|---|---|---|
| `download` | `src`, `label` (required, translatable) | The type and the size are read from the stored file when the page is drawn, in the page's digits, so they are never stale. Variants `button` and `card`, drawn with the classes the button block and the look's card already have. |
| `video` (part two) | `src`, `poster`, `label`, `caption`, `ratio` | The browser's own controls, nothing loaded before play, never autoplay, never a loop. |
| `audio` (part two) | `src`, `title`, `caption` | The browser's own controls, nothing loaded before play. |

The file prop is a string with a pattern that takes only the door's
address (`/media/<id>/file`), with `x-widget: file`. A pack writes
`media/<name>`, and `karb pack apply` gives it that address.

A block whose file is gone draws nothing on the page.

Style: only the keys every block takes today.

## The dashboard

The `file` widget: pick one of the site's published files or upload one.
Before the upload it says two things: a PDF is published as it is, with
its hidden details such as the author's name; anyone who sees the page can
open the file. It keeps no list of accepted types: the server answers, and
a refusal is shown from the message table.

## Guarantees, each held by a test

1. A private `file` can never be reached through the door.
2. A file whose bytes are not the type it claims is refused at upload.
3. An HTML or SVG file can never become public media.
4. A video that carries a location tag is refused with a plain message.
5. Quota as for pictures.
6. No script on the page.

## Stays out

Transcoding; thumbnails made from a video; streaming formats; captions and
subtitles; a file attached to a record; anything private. The assistant
can place a block that names a file already published; it cannot upload.

## Cut

Two pull requests. First: the storage part, the door, the widget and
`download`. Then: `video` and `audio`, with range requests on the
local-disk adapter.
