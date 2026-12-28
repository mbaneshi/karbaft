# Waiting, failed, empty: one way

Two parts in `$lib/components`, made of the skeleton, the error panel and the empty state that were there. Each is in the gallery: `/dev-kit/catalog/load-state` and `/dev-kit/catalog/error-line`.

| today, by hand | use |
|---|---|
| `{#if failure} … {:else if !list} … {:else if list.length === 0} … {:else} … {/if}` | `<LoadState value={list} error={failure} onretry={load} emptyTitle="…">…</LoadState>` |
| the same inside a card, a dialog or a side list | the same with `small` |
| `{#if error}<p class="error" role="alert">{error}</p>{/if}` | `<ErrorLine message={error} />`, and take the `.error` style out |
| a field's own message | nothing new: the kit's fields have `error` |

- The order is fixed: failed, waiting, empty, content. `null` or `undefined` is waiting; `0`, `false` and `''` are values.
- A page with a separate flag: `value={loaded ? items : null}`. Where the list is never empty: `value={loaded || null}`.
- A value that is not a plain list: `isEmpty={(v) => v.items.length === 0}`.
- Inside, `{#snippet children(list)}` gives the loaded value, without `null` in its type.
- A list that is only empty because of a filter needs its own words in `emptyTitle`, as before.
- `emptyAction` is a snippet for the one thing to do about it.
- Progress of an upload is not waiting for data: keep its own line.

Examples: `routes/plans/+page.svelte` (two lists, a form), `routes/agent/PastConversations.svelte` (`small`, with the snippet), `routes/modules/+page.svelte`.

What changes for people: a screen reader hears that a list is loading, which the skeleton alone does not say. In `small`, "try again" stands beside the message.

## Checks

At `1de1f91ea`, on `train/v0.18.39` `927426c56`: 1,970 unit tests passed, svelte-check 0 errors; browser suite in the official image 1,050 passed and 6 failed, the six that the untouched base fails (repaired on the train by `05900866`). No existing picture changed; eight new ones, for the two gallery pages.

| planted fault | red |
|---|---|
| the error shown only when there is no value | the "failure wins" test, both sizes |
| `!value` for waiting | the test for `0` and `false` |
| the hidden "loading" words taken out | the waiting test |
| the line drawn without a message | the "draws nothing" test |
