# The image build's download of zig: kept, continued, checked

Asked by 5 on 2026-12-30. The release build of v0.18.53 hung on one step of `deploy/Dockerfile` (server 3/18): `curl` fetched zig's archive, 52.9 MB, from ziglang.org at about 20 KB/s, after the layer that held it had gone from the build cache. The step had no limit for a slow line, no second try, and no copy that outlives the layer.

## What changed

The step now calls `deploy/fetch-kept.sh` with a BuildKit cache mount (`id=karb-zig`). The version, both sums and the one source are as they were.

1. **Kept.** The archive lies in the cache mount. When the layer is lost the step runs again and takes the kept copy without asking the network.
2. **Tried again, continued, limited.** A line that stands still (under 1 KB/s for 30 s) or breaks off is tried again after 5 s and goes on where it stopped (`curl -C -`); the part lies in the same cache mount, so it also survives the build. Every two minutes one line says how much has come ("N bytes of <file> have come, S s of 5400"), so that a crawling line can be told from a hanging one. After `ZIG_WAIT` seconds (5400, a build argument) the step ends red: "waited 5400 s for <url> and have N bytes of it after T tries. The part is kept; the next build goes on from there."
3. **Checked every time.** The kept copy's sum is checked at every build; a wrong sum is red, and the copy is removed so that the next build fetches it again. A fetched file with a wrong sum is red and nothing is kept.

**Why 90 minutes** (5, reading the first version, which waited 20): the line of 30 December gave 20 KB/s, the file needed about 45 minutes and did arrive. A build that ends red after 20 minutes is worse than one that waits: the release script makes the tag BEFORE this build and refuses a version whose tag exists, so a red step there leaves a tagged version nobody can build again without a hand. (Since 31 December the release builds first and tags afterwards, so a red step leaves no tag behind; the long wait stays, because a release that gives up has to be started again by hand.) A line that stands still is caught long before (under 1 KB/s for 30 s is tried again), so the long wait only covers a line that moves. 5400 s is twice what that day needed.

## What does not outlive

- `docker build --no-cache` gives the step an EMPTY cache mount on Docker 29 (seen here: a file written by one build was gone in the next `--no-cache` build, and there again without the flag only from the build after). `deploy/deploy.sh` and the `release-image` workflow do not pass it. `docker builder prune` empties it too.
- GitHub's runners start with an empty builder, so the `release-image` workflow fetches the archive every time; it gains the second try and the continuing, not the kept copy.

## The other steps of the file that fetch

| Step | From | A lost layer | A slow or broken line | Changed |
|---|---|---|---|---|
| `npm install -g pnpm@9.15.4` | registry.npmjs.org | fetched again (small) | npm tries again by itself | no |
| `pnpm install` | registry.npmjs.org | the store is in a cache mount | pnpm tries again by itself | no |
| `apt-get install rsync xz-utils` | deb.debian.org | fetched again | apt tries again; a pinned version is not asked for | no |
| zig's archive | ziglang.org | **was fetched again** | **was one bare `curl`** | **yes** |
| `rustup target add` | static.rust-lang.org | fetched again (about 40 MB) | rustup tries again and continues by itself | no |
| `cargo build` | crates.io | registry and git are in cache mounts | cargo tries again by itself | no |

Only zig's step had the fault as described (one `curl`, no second try, nothing kept). `rustup target add` shares one half of it, the download after a lost layer; it is not changed here.

## How it was checked

`bash deploy/test-fetch-kept.sh` (new; needs python3, not in CI): a made-up file of 3 MB from a server on the same machine that can cut the line, stand still or give another file; 17 checks, ok (added since the first version: it says meanwhile how much has come; and a sixth case, a fetch that ends at once does not wait for the watcher's sleep, red when the watcher's output is left on the pipe), with this machine's curl and, with `--docker`, in `buildpack-deps:bookworm-curl` (curl 7.88.1, the build image's).

The step alone under BuildKit, on Docker 29.9.3: the step's own lines from `deploy/Dockerfile` in a Dockerfile of their own, on `buildpack-deps:bookworm`, with the url and the sums replaced by a made-up archive on a local server (the only two things replaced), `--network host`:

| Run | Result |
|---|---|
| without the copy, the line cut every 400 kB | "fetched in 8 tries, 35 s, sum right, kept"; the server saw requests from byte 0, 400000, … 2800000; `zig version` ran |
| the step run again (another `ZIG_WAIT`, so its layer is not reused), the server stopped | "from the kept copy, sum right, nothing fetched"; no request |
| one byte added to the kept copy | red: "the kept copy … has the sum 5004c25…, not a175816…. It is removed; the next build fetches it again" |
| then nothing answers, `ZIG_WAIT=21` | red: "waited 21 s for … and have 0 bytes of it after 5 tries" |

**The real download**, in GitHub's `release-image` workflow on the pull request (commit `4b144d157`, the first version): the whole image built green in 6 minutes; the step's line was "zig-x86_64-linux-0.17.0.tar.xz fetched in 1 tries, 7 s, sum right, kept", then `zig version` said 0.17.0. A runner starts with an empty builder, so the kept copy was not seen there.

**Not checked on the machine this was written on:** the real download. ziglang.org is not reachable from this machine (its network allows only some hosts), so the real file, its real sums and the whole image were not built; `rust:1.99-bookworm` with `apt-get` could not be built here either (deb.debian.org is closed too). The `release-image` workflow on the pull request builds the real image.
