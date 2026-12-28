# Who may call a command (proposed shape)

One value per command, from one list, declared next to `PERMISSION` (name to be agreed, e.g. `CALLERS`):
- `Permitted` (default): people, and agents as their autonomy allows, holding the permission. Visitors as today.
- `Visitors`: also what `VISITOR = true` says today. Left to `refactor/visitor-form-step`.
- `JobsOnly`: only the site's jobs; every other caller is refused, whatever rights they hold.
The permission is still checked first. The kernel's gate reads the value in one place; the body does not.
It is said per command, never inferred from the permission's name.
Today, on this branch: a module-local `job_only(ctx)` called first in the body (the form `content` has); no sdk name.
To become the value: one kernel field and one sdk name (needs a yes), then those calls go; the tests stay.
