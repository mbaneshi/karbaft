# The content writer's engine files

The owner asks for a post about one product or service. A draft waits in the
inbox for seven days; one approval publishes it on the site. Sending it to the
channel is a second act by a person.

**Not ready to install.** The engine refuses a config that names a command the
server does not have: `content.draft.brief`, `content.post.publish_new`,
`faq_item.find` and `service.find` must be there first.

The workflows ask each read for public rows (`rows = "public"`), which needs
record types that say which rows are public (#997). Before that is on the
server, do not install them.

## Going back a version

`approval_ttl_hours` is a new workflow key, and an older program refuses the
whole engine configuration that holds it. Before going back, remove the two
`content_post_*.toml` workflow files from `<data_dir>/engine/workflows/`.

## The files

| File | What it holds |
| --- | --- |
| `workflows/content_post_product.toml`, `content_post_service.toml` | the fixed reads, the model step, the turn limit, the budget and the seven-day wait |
| `prompts/content_post.toml` | the model's instructions |
| `agents/content_writer.toml` | the role: its reads and one filing command |
| `policy.toml` | the risk tier of each tool |

## Installing it on a site

The engine reads `<data_dir>/engine/`.

1. Copy the files under `workflows/`, `prompts/` and `agents/` into the same
   folders under `<data_dir>/engine/`.
2. Add the lines under `[tiers]` in `policy.toml` to the `[tiers]` table of the
   site's `<data_dir>/engine/policy.toml`.
3. Check that the site's `routing.toml` routes the model class `writer` on the
   node `hub`, and that `nodes.toml` names `hub` as `this_node`.
4. A site without the shop or the bookings module drops that workflow, and its
   read from the role.
5. Restart the server and read the log: a refused config leaves the engine off.

## Turning it on

Both workflows are off after installing. Each runs only after a signed-in
person turns it on with `engine.workflow.set`; runs act for that person.
Turning it on for a real site is the founder's step.
