# The row Files: 1,591 lines left. What stays, and the order of the rest

Measured on `claude/files-step-studio-last` `01a4cc10f`. For 5 and `F`. No code yet; new names are proposals.

| Lines | What | Where it ends |
|---:|---|---|
| 572 | kernel: the contract of a store of bytes (`blob.rs` 258), safe names and types (`content.rs` 174), `[storage]` in the config (131), `mod.rs` 9 | **stays for good**, in the kernel's row |
| ~180 | server: which store is built from the config, its folder, the holder `Files`, the hourly sweep | **stays for good**, the host's: it alone knows the disk and S3 |
| ~110 | `/blob/part`, `/blob/get`: the signed addresses of the disk store, both streams | **stays for good**, beside the disk: with S3 these addresses are S3's own |
| ~110 | `/media/{id}`, `/s/{token}`, their headers, the words of a refusal | leaves, step 2 |
| 593 | `/v1/storage`, 13 routes | leaves, steps 3 and 4 |

So about 860 lines are to be **counted elsewhere, by name**, and about 700 can go.

**Why the first stay.** `BlobStore` is what an adapter promises; `karb-provider-disk` and `s3` lie beside `karb-files`, not on it. `content.rs` guards the kernel's own answers too (`Answer::File`).

## The order

1. **The map (no code).** The three rows above go to "Stays: kernel" and "Stays: server". The row Files is then ~700.
2. **The two public addresses.** Missing: one answer, `Answer::Lent(url)`: a 302 to an address the files service signed, `no-referrer`, kept for no longer than it holds. `/s/{token}` spends one download on a GET, so it runs a command named in `writes_on_get`; `/media/{id}` only reads. About 25 lines in the kernel.
3. **The twelve routes with small bodies.** PUT, DELETE and raw bytes are there already. Missing: **who**. One address answers a person of the dashboard and a signed-in customer, and `X-Karb-As: member` says which. Proposal: `Who::Either { person: right, member: right }`, the module told only which of the two it is. Two addresses in its place would break every app that uses these.
4. **`POST /small`.** Two things a constant cannot say: the size limit is the site's config, and a customer whose body stalls is cut off (20 s without a byte, 2 minutes in all) with their one turn freed. Proposal: `Takes::Upload`, whose limit and times the host gives. Last, since it is the one that fills memory.

**`karb-files` itself** (2,007 lines) registers nothing yet, and names 12 things of the kernel that a module may not (`wallet`, `eventlog`, `begin_write_in`, `policy` ..). For step 2 it becomes a shared program with addresses of its own, as `notices` is, and those twelve are to be counted from that day. The wallet's `hold`, `capture`, `release` are the hard part: no door for them exists, and money is parked. I would leave them, by name.

## Questions

1. For `F`: `Who::Either`, or is a customer's use of these routes to get addresses of its own while no app outside uses them? I have not checked who does.
2. For `F`: may `karb-files` go on naming the wallet, as the exception by name?
3. For 5: step 1 alone now, and 2 to 4 after batch 10?

## What stops step 2 (1 January 2027), for `F`

`F` said: when `karb-files` becomes a shared program its kernel names are replaced, and if one has no replacement, write it down and stop. By reading, nothing tried:

| Name | Instead | |
|---|---|---|
| `policy` | `ctx.actor.can(..)` | can go now |
| `clock`, `ctx`, `auth`, `ids` | what `core::sdk` gives of them; the made-up context of a share link goes when its address has a real one | can go; I have not checked each one is there |
| `end_user::get` | a named read of the account | none exists that says only "still there" |
| `storage::*`, `capability::files`, `capability::Picture` | nothing: this is the contract the crate fulfils, and it stays in the kernel | **no replacement** |
| `db::begin_write_in` | `db.write` | **not for five writes.** `Tx::commit` refuses a change without an event, and these log none: a start, a small file's row, the spending of a share link, the sizes of a picture, the sweep. Only a whole side table can be declared unlogged. An event for each is new lines in a log that is never erased, one for every download of a shared link |
| `eventlog` | `Tx::audit_values` | **not for `storage.uploaded`:** it logs the file's `content_type`, a text the uploader declares, and that is refused as free text. Without it the stored event changes its shape |
| the pool | `Db` | `Storage` is built before the modules, since they are lent it (`db.files()`); a `Db` exists only after. Solvable, not nice |

**My proposal:** `karb-files` becomes a shared program with its exceptions by name, as the wallet is one: the contract, `begin_write_in` and `eventlog`, each a count that only falls. The others go in the same step. Nothing stored changes, and no table and no event is new.

**One question beside it:** the preview is kept by the browser for five minutes today (`private, max-age=300`). `F` wrote "not at all" for it. The Files screen would then ask for every small picture again at each look. As today, or not at all?

## Step 2, first half (1 January 2027): `karb-files` is a shared program

- It registers as one (`module.toml`, id `files`) and answers `/media/{id}` itself: 302 as before, kept for five minutes by anyone, `no-referrer`; the same refusals, as a problem. The same test is green on the program before and after. Only the problem's `type` says `about:blank` now, as the studio's does.
- `policy`, `auth`, `ctx` and `clock::to_db` are out of it. What it still names of the kernel stands in `sdk_boundary.rs` (`FILES_NAMES`), nine names, each with its lines and its reason; its SQL, its storage types and the actors it makes in `debt_guard.rs` (`FILES_HOLD`). All only fall. No number of the modules is raised: this crate was in none of them, and is counted apart.
- `clock::Clock` and `ids::UuidV7` stay for the sweep alone. `sweep-one-head` rewrites that function; after it both can go.

## What stops `/s/{token}` and step 3, for `F`

Every other address needs the caller: who it is, and the site's clock and ids, to write under a name (`Ctx`). `Request` does not give it: the sdk has no name for that, and it says "this address writes by commands". I found two ways, tried neither:

1. **Commands**, one for each of the eight writes (a start, a finish, an abort, a deletion, a share, its end, a quota, a spent link). Then each is also reachable at `/v1/commands`, and the guard of every command (`kernel_invariants`) asks that a failure leaves nothing behind. These do not promise that today: the wallet's hold is a transaction of its own. So it needs exceptions there, or a change of how money is held.
2. **`asked::Asked`**, the kernel's trait by which a `Request` gives its caller, as a tenth name in `FILES_NAMES`. The eight call the service directly, as the server does today. No new command, nothing new that an assistant could reach, no exception in the guard of the commands.

**My proposal: 2.** It names one thing more, and it is the smallest change of what can happen.

A third thing, for step 3: `end_users_only_reach_their_own_files` holds a customer without limits, who may share files and upload in parts. No site has one: `MemberSubjects` always sets limits. With `Who::Member` that caller is gone, and the test with it. May it go, or is such a customer meant for later?
