# Decisions of session 13

Rules: `docs/operations/CONTEXT_13.md` on `ops/context-13`. Newest on top. A: decided alone. B: decided, session 5 told at once.
`time (Tehran, 28 December) | letter | what | why, and the case it follows | evidence | how to undo`

- 02:03 | session 5's, not mine | A pass line that rests on a script is set only after a second reading made in another way, or a compiler | the kernel's circle was counted 16 references short; 51 % was 18 % | `docs/notes-from-13.md`, 02:03 | session 5
- 01:12 | session 5's, not mine | Case for section 4: a check that uses the sample data proves the sample, not the order | `day-one-check` builds with `--recipe` (24 sample hours); an order without hours gives 0 | 309c97dc, `docs/notes-from-13.md` | session 5
- 01:12 | session 5's, not mine | Home files: read by the next release, written by a later one. Alerts: the setup link's number. Order without hours: built, hours named as left to enter | FD-72 rule 3; whoever holds that number can already open the site; sample hours are not the business's | 309c97dc | session 5
- 00:55 | A | `contract-file`'s version of `names_list.rs` and `names.txt` waits until session 3's is in `dev`, then is put on top of it | both branches change the same two files and conflict; session 3's is the base the other was built from. Case: who waits for whom (section 5 A); NEW for section 4 | trial merge: 9a7cff317 clean on bundle 4, e37b36082 conflicts after it in 4 files | let the other go first
- 00:55 | A | Pictures: the home names them, the backup carries them. The question between `accounts` and `provision-fixes` is closed | both wrote the same answer on their own, and it is session 5's lean. Case: which of two equal ways (section 5 A) | bb00654ee, 1fe73994f | a new commit in either lane
- 00:55 | A | Session 15 runs the rehearsal at 1fe73994f, not at 7ccb4472 or a2fb2428d | the older two lack the test image or fail a rebuild once the home change is in. Case: a second session asked to run something (section 5 A) | commit text of 1fe73994f | name another commit
