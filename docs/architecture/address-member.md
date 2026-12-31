# The signed-in customer as a caller: names

Kernel step 8 (identity: member, key, session), on `claude/who-subject`, based on `aacf69d6e`. **Names only**, for F to read. Nothing about how people sign in changes, nothing stored changes, no session or cookie code moves.

## The names

| What | Name | Where |
|---|---|---|
| The third caller | `Who::Member(right)` | `address/who.rs` |
| What the module is given | `Request::member() -> Option<&str>`: the `end_user` id, nothing else | `address/mod.rs` |
| Nobody signed in | 401 `auth.unauthenticated` before the module's code, after the same order as a person's: signed in, module on | `server/src/addresses.rs` |
| Signed in, module off | 404, as every address | as now |
| What the call may run | only commands of the one right named, as `Who::Visitor(right)` does; the actor stays the visitor's | as now |
| The answer | kept by nobody (`no-store`), as a person's data | inside |
| Public pages | stay `Who::Anyone`: a `Member` address has no page | as now |
| A dashboard user's session | is not a customer's: 401 | inside |
| Customer sign-in off on the site | 401 | inside, the extractor there already |
| Later, not built | a machine's key, a paired device | |

"Member" is the word the code already has for this person (`MemberSubjects`, `karb_member`); `Subject` is the server's type for the id.

Until the inside is built, the start refuses a `Member` address.

## First use: tickets

```rust
// GET /v1/tickets/mine: my tickets.
fn who(&self) -> Who { Who::Member("ticket:own") }
async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
    let me = req.member().ok_or(Refuse::NotFound)?;
    // the module's own records where subject_id == me, through req.read()
}
// POST on the same path (mcp's POST): write a ticket. The address builds the
// input of a command holding `ticket:own`, with subject_id = me. The caller's
// data never names the subject.
```

## Questions for F

1. **The command is told whose.** The address passes `member()` into the command's input. Whoever holds `ticket:own` could pass another id; only this address holds it, but an owner (`*:*`) can too, and could as well edit the record. The other way is an actor that is the member, which changes what the event log stores: not proposed here.
2. **The log says "visitor"** for what a customer did, not which customer. Is that enough for now?
3. **A page for a member** ("my tickets" drawn in the site's frame) is not part of this. It needs a page whose loader knows the member.

## Lines

Names: about 20 in the kernel, 6 in the server. The inside: the server's `caller()` asks the extractor that exists (`MaybeSubject`), sets the id on the request, adds `no-store`; about 5 in the kernel, 15 in the server. Far under 160.
