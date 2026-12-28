# The proof that lets `karb-ctl rollback` keep the data: the release step

For session 1. Written by session accounts, 28 December. Not in the release script: a step done by hand.

## The step

After the release programs are built, on a Linux x86_64 machine with a checkout of the new tag
(tags fetched), with the two **release files themselves**, not rebuilt copies:

```bash
scripts/there-and-back --old=<the released program now on the sites> --new=<the new release program>
```

- **Minutes:** about 11 for the 11 packs, measured with debug builds in a cloud container. Not measured
  with release builds. It needs python3 and git, no network and no server.
- **What it writes:** only when every pack passed, `<new program>.proof-<sha256 of the old program>`,
  beside the new program. Three lines. The last line of the output names it; otherwise it says
  `no proof written` and why.
- **Where it goes:** attach it to the release beside the program, under that same name, and list it in
  `SHA256SUMS`. Whoever puts the program on a host puts the proof in the same folder; `karb-ctl
  provision`, `upgrade` and `deploy` then install it. Nothing else is needed.

One proof covers one pair. A site two releases behind needs a run with its own old program.

## What has not been tried

- Release builds. My run used debug builds of v0.18.35 and of the train, both with `mcp`. The check
  expects `mcp` on both; a release program built without it was not tried.
- Another old release. The script names v0.18.35 (`TAG`) and takes its packs from that tag; for a later
  old release that line has to move.

## Sites made by karb-host-ops

`karb-host-ops install-new-sites` copies one program from its staging folder and checks it against
`SHA256SUMS`; it copies no proof. Those sites therefore keep refusing a plain `rollback` (nothing is
changed, and the message names the file it wants). Until the wrapper learns to carry it, the founder can
copy the release's proof to the path the refusal prints, `/usr/local/lib/karb/proofs/<old>-<new>`. The
change in the wrapper is small (one more file, listed in `SHA256SUMS`) but it runs as root for the
agent, so it wants its own review.
