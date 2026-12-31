# The signed-in customer as a caller

Kernel step 8 (identity: member, key, session), on `claude/who-subject`. F said
yes to the names (`38db121de`): at most 40 kernel lines and 40 in the server.
Nothing about how people sign in changes, nothing stored changes, no session or
cookie code moves.

| What | Name or rule |
|---|---|
| The third caller | `Who::Member(right)` |
| What the module is given | `Request::member() -> Option<&str>`: the `end_user` id, nothing else; from the session, never from what the caller sent |
| Nobody signed in, a dashboard user's session only, or customer sign-in off | 401 before the module's code |
| Signed in, module off | 404, as every address |
| What the call may run | what the one right named allows; the actor is a visitor |
| The answer | private on every `Member` address, refusals too: `no-store`, no referrer, no index |
| Public pages | stay `Who::Anyone`: the start refuses a `Member` address with a page |
| Another customer's record | answers "not there", never "not allowed" |
| A `Member` address with `writes_on_get` | the start refuses it: a customer writes by POST |
| Later, not built | a machine's key, a paired device, a page for a member |

## For a module

The address passes `req.member()` into the command's input, and the command
says `CALLERS = &[Caller::Visitor]`. Then the dashboard's people are refused
whatever their rights, so nobody writes in a customer's name
(`a_customers_address_knows_who_they_are_and_nobody_else`).

The history says "visitor", not which customer (F: enough for now; the id
stands in the record).

## Before the first write (F2)

- `h0_safety`'s reviewed list accepts only `Visitor` as the caller of a command
  that takes the customer's id.
- An account erased between reading the session and the command leaves a record
  under an erased id: it goes with the decision on deletion.

## Lines

Kernel 18 net, server 16 net.
