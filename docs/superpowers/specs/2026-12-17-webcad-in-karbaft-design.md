# webcad inside Karbaft: first slice

Status: approved by the founder 2026-12-17; the slice ends at a local run on the founder's Mac. Date: 2026-12-17.
Home: this file moves to `mbaneshi/karbaft` `docs/superpowers/specs/` once approved.
Checked against Karbaft `dev` @ `7f35774`.

## Intent
Karbaft should serve engineers as well as businesses. Sample customer 41 is that engineering face.
Karbaft is extended, not forked. NEXUS is the CAD engine; webcad is the product.
Sample customer 42 contributes ideas (typed quantities, procedures, verify before accept) in later slices.

## The slice
An engineer opens `/cad/` on a sample customer 41 site, signs in by phone, draws, saves,
closes the browser, comes back, and reopens the drawing.

## Goals
- Sign-in is Karbaft's end-user sign-in (`/u/sign-in`, `karb_member` cookie).
- Each engineer sees only their own drawings, stored in Karbaft file storage.
- No Supabase in this build of the app.
- A site without the `cad` module behaves as it does today.

## Non-goals
Goal-oriented or agent features, sample customer 42 code, `plan2bim`, payments and plans,
teams or sharing, dashboard pages, moving NEXUS source, moving webcad.ir users or
data, replacing the webcad.ir deployment, DWG write.

## Anti-goals
- A second copy of Karbaft, or a second sign-in system.
- Engineering words in the Karbaft kernel (guardrail F21).
- A public Karbaft clone that no longer builds without private code.

## Design
1. **Module `cad`** (`crates/modules/cad`, cargo feature `cad`, off by default).
   A new module is enabled on first boot, so the real per-site switch is the
   `[apps] cad` setting: without it nothing new is served or allowed (my call).
2. **New SDK seam: app mount.** A module declares a path (`/cad/`) and that it needs a
   signed-in end user. The server serves a built single-page app from a directory named
   in site config (`[apps] cad = "<dir>"`). Unknown paths without a dot fall back to
   `index.html`. No `..` traversal. Not signed in: `303` to `/u/sign-in?next=/cad/`.
   Module off, feature off, or directory missing: the normal not-found page, and a
   missing directory is logged at boot. The prefix is reserved like public-page prefixes.
3. **Storage for end users.** Today only `plans` gets a subject resolver
   (`app.rs`); `files` never does, so members cannot store anything. Wire
   `MemberSubjects` into file storage only when `[end_users]` is set and `[apps]`
   names a module with an app mount; it answers only while that module is on. It implements `plans::SubjectSource` (async) while files expect the
   synchronous `SubjectResolver`, so one of them has to adapt.
   Members get less than the current resolver would give them (my call): private
   small files only; no share links, no `media` kind, no multipart uploads; 100 MiB
   quota each. Calls from the CAD app are always scoped to the member, even when the
   same browser holds a dashboard session. Test that one member cannot list, read
   or delete another's file.
4. **NEXUS "karbaft" build** (in the NEXUS repo, chosen at build time):
   - base path `/cad/`
   - `AuthService`: who am I from `GET /u/me`; sign-in and sign-out go to `/u/...`
   - `CloudStorageService`: list, upload, download, delete on `/v1/storage`, one JSON
     file per drawing, file name = drawing name
   - no Supabase, Google sign-in or external error reporting at run time
5. **Save.** A drawing is identified by its file id, not its name. Upload the new
   file, then delete the previous one. If the previous one is already gone, tell the
   engineer another copy was saved elsewhere and keep both. Saving under a name that
   another drawing has asks before replacing it. No cloud autosave in this slice.
   Local recovery copies are keyed by member and kept on sign-out; unsaved
   work is written to its recovery copy before signing out. Drawings saved only on this
   computer are keyed by member, hidden from other members and never deleted (founder,
   2026-12-17). They stay on the disk; hiding is not encryption.
6. **Erasure.** When a member erases their account, their drawings are deleted too.
   Members who have drawings are not erased automatically for inactivity (my calls).
   Drawings over the small-upload limit (10 MiB by default) fail with a clear message.

## Member storage, as built
| Limit | As built |
|---|---|
| One file | 10 MiB (`[storage] max_small_bytes`), small upload path only |
| Total per member | 100 MiB, unless a quota is set for them |
| Files kept | 1000 |
| Upload attempts | 120 per hour (in memory, per process) |
| Uploads at once | one; a second gets `429` before its body is read |
| Empty files | refused |
| Visibility | private only: no share links, no `media` kind, no multipart |

- A client sends `X-Karb-As: member` to act as the signed-in member: the dashboard session in the
  same browser is then not looked at.
- An account that has stored files is not erased automatically for inactivity.
- Erasing an account, by the member or by staff, deletes its files.
- A member's upload is charged to the operator's wallet, at the same price as staff uploads.
- There is no site-wide total: the limits are per member, and sign-up is open to any phone.
- A mount whose directory is or holds `data_dir` (the database and, by default, the stored files),
  or overlaps the local storage directory in either direction, is refused: nothing is served, member
  storage is not opened by it, and an error is logged. Checked at boot and on every request, symlinks
  followed. A directory nested inside `data_dir` (outside the storage directory) is allowed.

## Errors
Failed save keeps the drawing open and says why (signed out, too large, quota, offline).
Never report a save that did not happen. The app's local recovery copy stays on.

## Tests
- Server: app mount (signed out, signed in, module off, directory missing, traversal).
- Server: storage isolation between two members; member blocked from other `/v1` routes.
- NEXUS: the two services against a fake HTTP backend.
- One browser run: sign in, draw a line, save, reload, reopen, line is there.

## Constraints
- Karbaft core changes need the founder's `core-change` label. An agent never applies it.
- Found while planning: the F20 kernel budget has 1 line free (25,649 of 25,650). This slice
  raises it, in the same reviewed PR.
- One process and one SQLite database per site; geometry stays in the browser.
- Karbaft is AGPL-3.0 and public; NEXUS stays in its own repo under Apache-2.0.

## Approaches
| Question | Options | Choice |
|---|---|---|
| Relationship to Karbaft | fork; extend inside its repo; separate repo using it as a library | **Extend inside** (founder). A fork drifts; a library needs a new seam and version tracking |
| How CAD appears | built app mounted by a module; separate webcad service with shared sign-in; rewrite inside the dashboard | **Mounted app**: one process, one sign-in, no rewrite |
| Where CAD source lives | stays in NEXUS, delivered as a build; copied into Karbaft; git submodule | **Stays in NEXUS** (my call): nothing moves, public builds keep working |

## Left to the builder
Seam type names, how the build directory is produced and copied to a server,
caching headers, the wording of messages (Persian first).
