# Packs by use: `karb pack` before and after `claude/files-step-packs`

**Verdict: no difference.** 47 scenarios, the old program and the new one,
same input, same output and the same database and files afterwards.

| | Commit | Build folder | sha256 of `karb` |
|---|---|---|---|
| old | f47975323 | its own | `dd12b82988c60a2c74126ddb568aba6c3805fb596362ee607b7ffcfd2fcb0224` |
| new | 626ba5e57 | its own | `dbad9a5a41ad8466279142f49d3433579b6c9ebb62613a122f7ab66081addd6a` |

**Ran:** all eleven packs (dry run, apply, apply again, over worked-on content,
another pack over it, `--demo`, `demo-remove` once and twice, `demo-remove`
after work), vars, direction and colours, a recipe, the two site packs, and the
refusals. Each scenario keeps the commands' output, a dump of every table and a
hash of every file written.

**Set aside as different in every run:** ids, times, long hashes, migrations'
`execution_time`, and the site's own `storage/signing.key`.

**The comparison does see a difference:** one character added to one page title
of a copy of the dental pack, given to the new side only, was reported
(`document_version`, `site_page`, `event_log`).

**Not covered:** the server's HTTP addresses, and `karb pack` from a packs
folder that is not the one in the source tree.

## Again, on the row as joined with `train/3`

**No difference in 47 scenarios.** Old: `train/3` 517e2ecf4. New: 0053dc994,
the Packs row joined to it. Built in two folders; sha256 of `karb`:
`f4f141151f8e00097dd0b1462383e09cc85da94936769fef5ebd3c2ae84bc46c` and
`6d00b19ed4bfc52b26178530e48bdb54f891ba3dd0cc4dba45c4885518ff125e`.
