# The end test with the toolshed module: handover

Ruled not passed on 1 January (F, docs/answers.md on claude/f-answers). This branch is not to be joined.
Material for the guide on how a new module comes in. State: dev 0988a658e merged in.

Held: no line in the `src` of the kernel or the server; the reminder and its cancel, tried with the
testkit's clock; F2 took the module out, a site with its data started, and it all came back with the module.

Not green:

- The CI leg with `mcp`, `charges`, `content` and `channels`, test `names_list`:
  - `names.txt` has no `entity` and `permission` lines for the module (on F's list; not added here);
  - the stored shapes of the module are new against `tests/shapes.txt`, the release a site goes back to.
    Neither `shapes_allowed.txt` nor leaving the module out of the default build was allowed.
- The build without default features, test `staff`: `web/dashboard/src/lib/roles.json` lists the module's
  rights (`tool:read`, `tool:write`, ...) though that build has no module.

Not run after the last commits: the whole suite, and the lists for the build without default features
after `staff` and for the release build.

Two rows the guide's table lacked (Portuguese server names, pack preview pictures): #1677.
