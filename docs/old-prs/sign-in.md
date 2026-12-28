# Old pull requests: sign-in and setup link

Session `provision-fixes`, 28 December. Base `train/v0.18.36` `9ca369a13`. Closing stays with the founder.

| Pull request | Verdict |
|---|---|
| #933 (at most two password checks at a time) | `take` |
| #797 (setup link reissued, with a new database column) | `replaced by claude/setup-link-for-dev` |
| #801 (send the link again from the demo page) | `founder:` may the site request keep two new things, the state `relinking` and the field `link_error`, knowing that one step back cannot read a request that is in that state? |

## Why

- **#933.** `train/v0.18.36` already limits password checks (`PasswordGate`, up to 4, by the number of cores), so only part of
  this is new: two instead of four, one limit shared by the command line's calls, the setup link inside the site's own limit and
  signing in within the same turn, and its own "server is busy" message. It conflicts in `crates/core/src/auth.rs` only. It
  touches none of the four shared files. `core-change` label needed.
- **#797.** The new branch does the same job without the column or the migration, and joins the train with no conflict. The one
  thing it does not keep: a used link leaves no row, so "the owner already got in" is read from the password, the phone and the
  event log. Needs the founder's yes before `dev`.
- **#801.** The host side (#799, the runner's `relink`) is in the train and needs `karb user setup-link`, which only the branch
  above brings. The control room side is not in the train at all, so this is not a little to finish: 17 files, 15 of them in
  conflict, and a new command (`fleet.site.relink`), a new state and new fields on the site request. v0.18.35 does not know the
  state `relinking`. Until the founder answers, nothing is rebuilt. It does not use the dropped column.

## Where the taken piece stands

Base `train/v0.18.37` `a76d408cc`. This branch holds #933 and the setup link without a column, each as its own merge. Joining
#933 moved the password queue, its error and the password rules into `crates/core/src/password.rs`, which uses nothing else of
the kernel; the paths in `karb_core::auth` are unchanged. `app.rs`, `public.rs`, `module.rs` and `sdk.rs` are not touched.

`karb-core` and `karb-server`, joined with `c9c625b8a`: 3141 passed, 2 failed; clippy and fmt clean; the dashboard's message
tests (293) and type check pass. The train then fixed those 2 (`a76d408cc`): joined in, `binding_snapshots`, `proof_site` and
`blocks_catalogue` pass (23). The full run was not repeated after that join. CI not run. Both pieces change `crates/core`
(`core-change`).

## #933 alone, for the `core-change` label

`claude/password-queue-on-train` `515c5d5c7`, on `train/v0.18.37` `a76d408cc`: `karb-core` and `karb-server` 3132 passed, 0 failed;
clippy and fmt clean; no migration; CI not run. The circle in the kernel shrank, so its limit goes from 17915 to 17813.

`claude/setup-link-for-dev` stays a separate question. After #933 it conflicts in `crates/core/src/auth.rs`; this branch
(`claude/old-prs-sign-in`) shows it resolved. It also adds about 100 lines inside the circle, so joined after #933 that limit
has to go back up, or the setup-link code moves to a file of its own.

## To ask about the setup link

«می‌خواهی پیوند راه‌اندازیِ استفاده‌نشدهٔ صاحب سایت دوباره ساخته شود (بدون هیچ تغییری در پایگاه داده و فقط تا وقتی که او هنوز راهی برای ورود ندارد) و وارد dev شود؟»

In English: "Shall an owner's unused setup link be issued again (no database change, and only while they have no way in yet),
and may that go into `dev`?"

## People, kept in four places (read from `train/v0.18.37`; for session 6 and `engine-spec`)

1. Works there: `users`, `kind='human'`. Id `users.id`; phone optional, one account per phone.
2. Member of the site: `end_user`. Id `end_user.id`, made to be opaque; keyed by a phone, one row per phone.
3. Assistant: an `mcp_key` (id `mcp_key.id`) acting for one person (`user_id`); `users.kind` also allows `'agent'`.
4. Linked chat: `chat_link`, id `chat_link.id`, to a `users` row, with `external_ref` such as `bale:<chat user>`.
5. Linked phone: not a record of its own; it is the `phone` column of 1 or of 2.
6. One human can be 1 and 2 at once (same phone, nothing joins the two rows), and 1 with any number of 3 and one 4.
7. A chat link never points at a member. A member has no assistant.
8. A module's command may be told `end_user.id` for a signed-in member, never the phone. `users.id` is not the same id.
9. Today public commands run as `Visitor` with no member id; plans and file storage already get `end_user.id` only.
10. Passing it is not storing it. Joining 1 to 4 changes a stored shape and waits.
11. One booking today leaves a `booking` record (name, phone, answers; 730 days), its taken slot cells, a code hash until confirmed or
    expired, the queued messages and events with ids only; no `end_user`, no account. It already sends its code through the members' sender.
    After the change, if booking simply used member sign-in, it would also leave an `end_user` row (kept until 365 idle days) and a session
    (30 days). That is the lasting member the founder ruled out, so the change must check the code without making one.
