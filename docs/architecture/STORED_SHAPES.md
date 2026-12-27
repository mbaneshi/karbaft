# Stored shapes: what a way back can read

Proposed, not decided.

## The rule

1. A stored shape (a key, a value of a closed set, a bound, a record type, a config key) is a contract with one owner: the kernel, or the module that declares it.
2. The measure is the oldest release a site may go back to, not the newest tag. Today that is v0.18.35. It moves when sites move.
3. A release writes only what that release reads. "Reads" means reads it, and keeps it when the row is saved again. So a new shape is read one release before anything writes it: nothing writes it by hand, from a pack, through the API or through the assistant.
4. Where that cannot be done, the change records an otherwise empty migration. The older program then refuses the database. This does not give a step back: it takes it away openly, for every site, and going back means the copy made before the upgrade. It needs the founder's word and a line in the release note.
5. The other direction has no migration escape: data already stored is always read, or a migration rewrites it.

`crates/server/tests/names_list.rs` compares the shapes; its head says what it cannot see. A migration cannot help with a config file: an older program refuses a key it does not know before it opens the database.

## The five open cases (v0.18.35 to dev), for the founder to choose

| Shape | Choices: (a) next release reads, writes none; (b) empty migration | Cost | Does (a) take anything from dev today? |
|---|---|---|---|
| `span` | (a) or (b) | (a): refuse writing it for one release (checks, editor form, assistant's instructions). (b): no way back but the copy; later work is lost | Yes: the editor's control and the assistant's use of it. No pack, sample site or showcase in the repository uses it |
| `span_rows` | (a) or (b) | as `span` | as `span` |
| `stay` | (a) or (b) | as `span` | as `span` |
| `currency` | neither is needed while only IRR is open: v0.18.35 ignores the stored row and works in rial. Decide before a second currency opens | none now. Its config key makes v0.18.35 refuse to start; a rial site does not need the key | No |
| `backup_mark` | nothing to choose: v0.18.35 has the same table and the same code | none | No |

One migration answers (b) for all of them and for every other new shape at once. So if the next release carries a migration for any reason, (a) buys nothing in that release. Under (a), once a later release writes `span`, the step back is to the release that only read it, not to v0.18.35: a site has to pass through that release.

The comparison also lists, beside these: the channels module's records and commands (written only where the module is used; v0.18.35 does not see them), a `currency` field of a shop order (not written for a rial order), and the config keys `dashboard_languages` (`karb-provision` writes it when the program knows it), `stripe` and `ifthenpay`.
