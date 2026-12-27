# The contract file

The contract is one JSON document that says what a client of a cell may send and draw: the dashboard, the desktop app, the Android app or any other tool. It was built as part 1 of a target architecture that is itself not in `dev`: its text waits for the founder in pull request 815 (§5.1). Box: engine.

## Export

```
karb contract export --out karb-contract.json
```

It needs no config: it reads a fresh empty site in a temporary folder, with every module of the build, and removes the folder. Two runs of one build give the same file. Without `--out` it prints to standard output.

| Key | Holds | Same data on a running site |
|---|---|---|
| `format` | The shape of this document (now `1`) | — |
| `karb` | The version of the build | `GET /v1/version` |
| `commands` | Every command: `name`, `description`, `permission`, `autonomy`, `visitor`, `input_schema` | `GET /v1/commands` (there, only what the caller may run) |
| `records` | Every record type: its Definition with `schema`, and the `module` that owns it | `GET /v1/modules` |
| `settings` | Every settings group with its `schema` | `GET /v1/schema` |
| `views`, `reads` | Every view Definition and every dashboard read | `GET /v1/views` |
| `sources` | Every public source a page or view may repeat | inside `x-sources` |

Nothing in it belongs to one site: no module's on/off state, no permission filter, no time.

## Check

```
karb contract check --against karb-contract-old.json
```

It compares this build with an older export and prints what a client built for the older one would lose, one line each. It exits 0 when nothing is lost and 1 otherwise. It reports:

- a command, record type, settings group, view, read or source that is gone;
- a field that is gone from a command's input, a record or a settings group;
- a command input that now requires a field it did not;
- a command that a visitor or an agent could run and no longer can.

Adding a command, a record type or an optional field is not reported.

Not checked: a changed field type, a removed enum value, a nested field removed or newly required, a changed autonomy or permission, a record field newly required. No release is gated on the check until these are covered.

## Not in the file yet

Event names with their payloads, the plain HTTP routes outside `/v1/commands`, and a generated client. They are the next steps of the same part.
