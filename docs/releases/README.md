# Release notes

One short note per tag, in Persian. A version's note is the files of the folder
`docs/releases/vX.Y.Z/`, one per piece of work, read together as one note; or,
as it was until v0.18.55, the single file `docs/releases/vX.Y.Z.md`; or both,
the file first. They are
embedded in the `karb` binary and shown, newest first, at `/whats-new`
(`crates/server/src/whats_new.rs`, `themes/default/whats-new.html`). A note is
reviewed like code: it goes in a PR to `dev` before the tag is cut.

## Writing a note

The reader is a site owner or a visitor, not a developer. Say what they will
notice, in plain words; no PR numbers, crate names or jargon.

```markdown
# نسخه ۰٫۱۸٫۸

## تازه‌ها
- **عنوان کوتاه:** یک یا دو جمله درباره‌ی آنچه اضافه شد.

## چه چیزی برای صاحب سایت تغییر کرد
- آنچه ممکن است روی سایت موجود اثر بگذارد (یا اینکه چیزی عوض نمی‌شود).

## به‌طور پیش‌فرض خاموش است
- هر ویژگی که تا روشن نشود دیده نمی‌شود، و راه روشن کردنش.
```

Rules:

- The first line is `# نسخه …`; the page draws its own heading, so that line
  is dropped. Everything after it is Markdown (raw HTML is escaped).
- Claim only what the code does in the build that ships. Since v0.18.23 production
  builds the eight default features (leads, appointments, shop, licenses, journeys,
  redirects, seo, aliases; FD-60), so those may be announced. CAD is off: do not
  announce it as available. A module can be switched off for one site, so write
  "a site that has X" where a feature needs its module.
- No external links or images (no foreign assets on public pages).
- Keep it short: a handful of bullets per section; drop a section that is empty.
- The file must be exactly `vMAJOR.MINOR.PATCH.md`, or any `.md` in a folder
  named exactly `vMAJOR.MINOR.PATCH`; anything else is ignored by the page.

## A piece writes its own file

Pieces are merged one by one, and a version is what stands in `dev` when it is
tagged. So a piece puts its lines into a file of its own in the folder of the
version that comes next, `docs/releases/vX.Y.Z/<piece>.md`: no two pieces
change one file. It holds one or both of these headings, a list under each, and
no title:

```markdown
## چه چیزی برای صاحب سایت تغییر کرد

- What an owner notices. Nothing to see: leave the heading out.

## برای مدیر سرور

- What the server's manager should know before or after the upgrade.
```

The page puts what stands under one heading in several files under that heading
once, the files in the order of their names, the owner's heading first. A test
(`whats_new`) refuses a file of another form. A version that is tagged is
closed: a piece that comes later moves its file to the next version's folder.

## The guard

`scripts/check-release-note vX.Y.Z` exits non-zero when the note is missing or
has nothing but its heading. `scripts/check-release-note closed` exits non-zero
when the note of a tagged version is not as its tag has it (it needs the tags).
`scripts/test-check-release-note` tests both.

## Wiring into ship-karb.sh

`~/.local/share/karbaft-ops/ship-karb.sh` lives outside the repo, so it is
patched by hand. Add this just before the step that creates the tag (after the
version is known as `$tag`, with the repo root as the working directory):

```bash
# #456: no release without its note
"$REPO_ROOT/scripts/check-release-note" "$tag" || exit 1
```

If the script has no `$REPO_ROOT`, use the checkout it already `cd`s into
(for example `./scripts/check-release-note "$tag"`). The note must already be
merged to `dev`, since the page embeds it at build time.

## The brand's name

Write `{brand}` where a note means the product's name; the build of another
brand must not carry ours. A test (`brand_only`) refuses a note that spells it.
