# Who the ledger calls "system": a count

Read from the code of `train/v0.18.39`. Nothing was changed and nothing was run.

A ledger row stores `actor = "system"` and `actor_kind = "system"` for all of
the following. One other name can have the same kind: `operator:cli`, in one
command-line place (data import). Three other command-line places use that name
with the kind of a person.

| What runs | How many | What the row's cause says |
|---|---|---|
| Timed jobs declared by modules | 7 | `job:<name>` |
| Timed jobs declared by the server | 11 | `job:<name>` |
| Event subscriptions, modules | 10 | `once:<id>` |
| Event subscriptions, server | 1 | `once:<id>` |
| Other places in the code that make a system actor | 41 | differs by place |

The 41 other places: kernel 14, engine 1, running server 13, command-line tools
13. A first count said 46: it took in five places that record a person. A place is where the actor is made; not every one was checked to reach the
ledger. Test code is left out.

## Can one tell which job did it?

- A timed job: yes, from the cause and the command.
- A subscription: yes, in two steps. `once:<id>` leads to the row
  `job_once.scheduled` of that id, whose key is `sub:<name>:<event number>`, and
  that event number is the change that set it off, with its own actor.

## Not done here

No example rows from a run, and nothing about what a named actor would change in
storage.
