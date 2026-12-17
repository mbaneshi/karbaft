# Mounting a browser app from a module

A module can serve a separately built browser app to signed-in members, such as a CAD editor.
Decision record: [ADR 0027](../adr/0027-app-mounts.md). Design: `docs/superpowers/specs/2026-12-17-webcad-in-karbaft-design.md`.

## In the module
Declare the first path segment in `register`:

```rust
m.app_mount(AppMount { prefix: "cad" });
```

The segment is reserved like a public-page prefix. A clash with a page, another module or a kernel address stops the boot.

## In the site config
```toml
[end_users]                 # members sign in by SMS code; needs an [[sms]] provider
[apps]
cad = "/srv/karb/apps/cad"  # the built app's directory
```

Nothing is served unless the module is compiled in and enabled, the key is set and the directory is valid.
The directory must not be, contain or overlap `data_dir` or the local storage directory. A mount that does is refused.
Never point it at a backup directory.

## What visitors get
- Signed out: a redirect to `/u/sign-in?next=...`. No file content is sent before sign-in.
- Signed in: the files under the directory; an address without a dot that matches no file gets `index.html`.
- The app talks to the normal `/v1` API. For file storage it sends `X-Karb-As: member`, so a browser that is also signed in to the dashboard is still treated as the member.

## Member storage limits
Private files only. Up to 10 MiB each, 100 MiB in total, 1000 files, 120 uploads an hour, no empty files, no share links, no images served publicly. One upload at a time per member.
Erasing an account deletes its files. Accounts that still hold files are not removed for inactivity.
Uploads are charged to the site's wallet like any storage; there is no site-wide total yet.

## Private data under a mount
Every signed-in member can download everything under the mounted directory, so it must hold only the built app. At boot Karbaft logs a loud warning (never refusing to start, never changing what is served) naming the mount, its path and the reason when:
- the directory is, holds, or sits inside `/etc/karb` or `/var/lib/private/karb-backups` (the standard config and backup locations; the server never sees the backup directory you pass to `karb backup`, so a backup directory elsewhere is only caught by the next rule);
- the top level of the directory (the first 2000 entries; subdirectories are not scanned) has names like `*.toml`, `*.key`, `*.sql`, `*.dump`, `*.sqlite`, `*.db`, `*.age`, `*.tar*` or `.env*`.

A directory that is or holds `data_dir`, or overlaps the local storage directory, is refused outright, not just warned about (see above). A refused mount is logged once at boot, not once per request.

## Before a public deployment
Serve files in streams with ETags, put a timeout on upload bodies, cap total site storage, and add CI with `--features cad`.
