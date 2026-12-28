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

## To ask about the setup link

«می‌خواهی پیوند راه‌اندازیِ استفاده‌نشدهٔ صاحب سایت دوباره ساخته شود (بدون هیچ تغییری در پایگاه داده و فقط تا وقتی که او هنوز راهی برای ورود ندارد) و وارد dev شود؟»

In English: "Shall an owner's unused setup link be issued again (no database change, and only while they have no way in yet),
and may that go into `dev`?"
