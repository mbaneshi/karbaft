# karb-words: the public side's words

`wording`, `wording_pt`, `dates` and the four sample lines, moved from the server
to `crates/words`. No word changed. `translation.rs` stays.

**One open point:** `karb-words` sits on `karb-core`, so it is under the server
and not under the kernel. All it still takes from there is `Lang` and the
Portuguese days; a module's own words are handed in by the server as a function
`(key, language) -> text`. To put it under the kernel, those two would move too.

Run by hand on the commit before the merge of `dev` (same tree as its base): the
crate's five tests, `wording_same_words`, `end_users`, `fleet_demos`,
`sample_site`, `language_public`, `boundary_ratchet`, `docker_embeds`, the core
guards, clippy on `karb-words` and `karb-server`. Not run: the server's other
tests, the 22 parts.
