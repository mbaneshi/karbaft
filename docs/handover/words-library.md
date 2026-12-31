# karb-words: the public side's words

`wording`, `wording_pt`, `dates` and the four sample lines, moved from the server
to `crates/words`. No word changed. `translation.rs` stays.

**One open point:** `karb-words` sits on `karb-core` (`Lang`, the modules' words,
the Portuguese days), so it is under the server and not under the kernel. To put
it under the kernel, `Lang` and the Portuguese days would move too: a change, not
a move.

Run by hand on the commit before the merge of `dev` (same tree as its base): the
crate's five tests, `wording_same_words`, `end_users`, `fleet_demos`,
`sample_site`, `language_public`, `boundary_ratchet`, `docker_embeds`, the core
guards, clippy on `karb-words` and `karb-server`. Not run: the server's other
tests, the 22 parts.
