# Where the way-back proof is made: what was measured, and a proposal

For session 5. Written by session accounts. A proposal: nothing here is built, and the key stays as it is
(the sha256 of both programs).

## Measured: what changes the bytes

v0.18.37, production features, release builds, one after another on one cloud machine.

| changed since the build before | same bytes? |
|---|---|
| nothing | yes |
| the time of every source and dashboard file | **no** |
| the target folder | yes (same as the build before) |
| the source folder | yes (same as the build before) |

- The variable is **file times**: `rust-embed` wrote them into the program.
  [mbaneshi/karbaft#1453](https://github.com/mbaneshi/karbaft/pull/1453) zeroes them; two builds with
  different file times are then byte for byte the same.
- The dashboard had its own clock, the build's time:
  [mbaneshi/karbaft#1432](https://github.com/mbaneshi/karbaft/pull/1432).
- **Not tried:** two machines, a cross build from a Mac, another toolchain or Node. So do not expect a
  cloud build to equal session 1's.

## A limit on every comparison of two builds

`crates/server/build.rs` writes the commit (`KARB_BUILD`) and the version (`KARB_VERSION`, else
`git describe`) into the program. Two commits always differ, even if only a document changed, and a clone
without tags differs from one with tags. Whoever compares sets both to the same value on both sides.
`scripts/test-same-program` builds twice in one folder on one machine; before a comparison across two
machines is trusted, one commit is built on both and compared once. (Read by session 7, sent by session 5.)

## Found on the way: no proof can be made for a production program today

`there-and-back` on two production builds stops at step 1: it switches on the `mcp` module to make a key,
and production has no such module (`module.unknown`). `release-check` passes because it builds its own
programs with `mcp`, whose bytes are never the installed ones. So on a server, plain `rollback` would
refuse every time, and only `--with-backup` would work.

## Proposal

1. **Make the proof on the two files themselves**, not on a rebuild. After session 1 builds, run
   `scripts/there-and-back --old=<the program installed now> --new=<the one to install>` on a Linux x86_64
   machine, and install the proof beside the program as today. The programs are static Linux ones: a Mac
   needs a Linux machine or VM for this. No privileged container: the script uses a stand-in systemd.
2. **First, `there-and-back` must run on a build without `mcp`.** When both programs lack the module, the
   key steps are a named result ("not in these programs"), as the read-only style keys are. A module in one
   program and not the other stays a failure. A proof is still written only when every pack passes.
3. Unchanged: the key, and that no proof means no plain `rollback`.

Step 2 is a change to the lock's check; I build it on your word.
