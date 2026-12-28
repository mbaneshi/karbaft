# Propose a change on somebody's behalf (a trial, not for merging)

For engine-spec and F. One name for both users of this door, the types and the
page: agreed by neither yet.

## What is built

`core::sdk::Changes`, over proposals, the records and the types agents may
propose to: `takes`, `schema`, `kept`, `propose(ctx, command, sent, why)`.
One name in the sdk, 130 kernel lines.

It guarantees:

- only an agent that acts for a person files; whose name comes from the
  caller's actor, never from an argument;
- it only files a proposal; a command that would run is refused;
- the right is the command's own, of the agent and of the person, when filed,
  and the approver's when accepted;
- only fields the caller may read are sent; a record changed since it was seen
  is a conflict.

"Keys and MCP" uses it for a change of a record. Five of its doors close: 17 to
12 in the map.
Other commands go on as before.

## The default, and what is not built

A record type's proposal is previewed by the dry run of its `<type>.update` and
applied by running that command on approval: there is no second way of saving.
A type saying its own preview and apply (`Proposable { preview, apply }`) is not
built: the page would be its first user.

## Open question to engine-spec and F

Does a change of a page fit "id, version seen, fields", or does it need a list
of operations? If it needs operations, what is the one name?

A module cannot get the door yet: only the server has the parts it is made of.
