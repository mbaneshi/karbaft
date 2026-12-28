# Old pull requests: a site from its home (28 December, `cell-spec`)

Base: `train/v0.18.36` `9ca369a13`. Branch: `claude/old-prs-home`, no pull request. Closing stays with the founder.

| Pull request | Verdict |
|---|---|
| #892 (`karb pack apply` reads a site export) | **replaced by #1177**, which contains all of it (its head `e2c67b30f` is an ancestor of #1177's). |
| #1177 (an empty site built from its home repository) | **founder:** the question below. Taken on the branch; `dev` waits for the word. |
| #1024 (a data folder made by the released program) | **replaced by `scripts/there-and-back`**, which makes the data with the old program, upgrades and goes back. The one thing it lacked, money in the wallet, is added there. |

## The question to ask

> May a business's site be rebuilt on an empty machine from its saved "home": its pages, services, products and
> look come back, while its accounts, its customers' records and its pictures do not (those come only from the
> full backup)?

## What a home holds

- **In it:** pages and saved pieces; blog posts; FAQ; SEO, old addresses and redirects; services, places,
  rooms and booking settings; shop categories, products and delivery methods; the settings for the site's
  name and contacts, header, phone view, look, layout and languages; translations; which modules are on.
  Published rows only.
- **Not in it:** accounts and passwords; drafts; enquiries, bookings, orders, payment claims; staff and their
  working hours; the shop's settings (bank card); SMS, AI and payment settings; the wallet; the history of
  events; picture and file contents (the command says how many are missing); **the currency and country**,
  so a restored site counts in rial unless its config says otherwise.

So a rebuilt salon shows its site, but takes no booking until staff and hours are entered, and a shop takes no
card payment until the card is entered again.

## What is taken, and whether it fits `claude/cut-proof-rollback` 0545e50a1

It fits. Order on the branch: the train, `cut-proof-rollback` 0545e50a1, `c396d435` (#892 already brought up
to `dev`, with the header and phone export), then #1177's own commit.

- `deploy/karb-ctl`: one conflict, two new subcommands side by side (`home off`, `home restore`); both stay.
  `test-ctl.sh`, `test-cut.sh` (14 cuts, 0 failures), `test-home.sh` and `test-home-restore.sh` with a real
  program pass.
- Three small conflicts from #892: one function renamed on one side and changed on the other; two entries
  added to the same list; one stale paragraph.
- Fixed while joining: every new database now holds a currency row, so `home restore` refused an empty site as
  "already has content"; the settings group `proactive`, added since, is listed as not exported.
- It touches `crates/server/src/{pack,home,home_apply,lib,main}.rs`, none of session 3's four shared files.
- Not run: real systemd for `home restore`, a real git remote, a site with a currency other than rial.

## Tested on the branch

`cargo test -p karb-server` (all files pass; `admin` and `showcases` needed a real dashboard build and a clean
`showcases/` folder), clippy with `-D warnings`, the `leads`-only build, `cargo fmt`, the four `deploy/test-*`
scripts above, and `scripts/there-and-back --pack=restaurant` with money in the wallet (102 passed, 0 failed,
2 not tried). Not run: the other workspace crates' tests, the other ten packs.
