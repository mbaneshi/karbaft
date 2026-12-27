<script lang="ts">
	import { LICENCES, bulkUpdateAssets, restoreAssets, type Licence, type Patch } from '$lib/api/assets';
	import { Button, Select, TextField, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { ASSETS } from '$lib/messages/assets';

	/** `ids` are the stored files' ids. */
	let { ids, ondone, onclear }: { ids: string[]; ondone: () => void; onclear: () => void } = $props();

	/** How long a change can be taken back. */
	const UNDO_MS = 10_000;

	let add = $state('');
	let remove = $state('');
	let group = $state('');
	let licence = $state('');
	let busy = $state(false);

	const licences = [{ value: '', label: ASSETS.keep }, ...LICENCES.map((value) => ({ value, label: ASSETS.licences[value] }))];
	const words = (s: string) => s.split(/[,،]/).map((t) => t.trim()).filter(Boolean);

	async function send(patch: Patch) {
		if (!Object.keys(patch).length) return;
		busy = true;
		try {
			const { changed, previous } = await bulkUpdateAssets(ids, patch);
			toasts.show(ASSETS.changed(faDigits(changed)), 'success', UNDO_MS, previous.length ? { label: ASSETS.undo, run: () => undo(previous) } : undefined);
			add = remove = group = licence = '';
			ondone();
		} catch {
			toasts.show(ASSETS.failed, 'danger');
		} finally {
			busy = false;
		}
	}

	async function undo(previous: Parameters<typeof restoreAssets>[0]) {
		try {
			await restoreAssets(previous);
			toasts.show(ASSETS.undone, 'success');
		} catch {
			toasts.show(ASSETS.failed, 'danger');
		}
		ondone();
	}

	function apply(e: SubmitEvent) {
		e.preventDefault();
		const patch: Patch = {};
		if (words(add).length) patch.tags_add = words(add);
		if (words(remove).length) patch.tags_remove = words(remove);
		if (group.trim()) patch.group = group.trim();
		if (licence) patch.licence_kind = licence as Licence;
		void send(patch);
	}
</script>

<form class="bulk" onsubmit={apply} data-testid="bulk">
	<p class="count" role="status">{ASSETS.selected(faDigits(ids.length))}</p>
	<TextField id="bulk-add" label={ASSETS.addTags} bind:value={add} />
	<TextField id="bulk-remove" label={ASSETS.removeTags} bind:value={remove} />
	<TextField id="bulk-group" label={ASSETS.group} bind:value={group} />
	<Select id="bulk-licence" label={ASSETS.licence} placeholder={ASSETS.keep} options={licences} bind:value={licence} />
	<div class="buttons">
		<Button variant="primary" type="submit" loading={busy}>{ASSETS.apply}</Button>
		<Button onclick={() => send({ archived: true })}>{ASSETS.archive}</Button>
		<Button onclick={() => send({ archived: false })}>{ASSETS.unarchive}</Button>
		<Button variant="quiet" onclick={onclear}>{ASSETS.clear}</Button>
	</div>
</form>

<style>
	.bulk {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
		align-items: end;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.75rem;
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	.count,
	.buttons {
		grid-column: 1 / -1;
	}
	.count {
		margin: 0;
		font-weight: 600;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
	}
</style>
