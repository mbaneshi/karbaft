<script lang="ts">
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { runCommand } from '$lib/api/commands';
	import { Button, Field, toasts } from '$lib/components';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { LEAD_NOTES as T } from '$lib/messages/leadNotes';

	/**
	 * Follow-up notes on one request (`lead.note.add`, `lead.note.list`): a
	 * dated line and who wrote it, newest first. Shows nothing when the person
	 * may not read them.
	 */
	let { id }: { id: string } = $props();

	type Note = { note: string; by: string; at: string };
	let notes = $state<Note[] | null>(null);
	let text = $state('');
	let busy = $state(false);

	$effect(() => {
		const lead = id;
		notes = null;
		runCommand<{ notes: Note[] }>('lead.note.list', { lead }).then(
			(r) => {
				if (lead === id) notes = r.notes;
			},
			() => {}
		);
	});

	async function add() {
		if (!text.trim()) return;
		busy = true;
		try {
			const added = await runCommand<Note>('lead.note.add', { lead: id, note: text });
			notes = [added, ...(notes ?? [])];
			text = '';
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger');
		} finally {
			busy = false;
		}
	}
</script>

{#if notes}
	<section aria-labelledby="lead-notes" class="notes">
		<h2 id="lead-notes">{T.title}</h2>
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void add();
			}}
		>
			<Field id="lead-note" label={T.label}>
				{#snippet control(c)}
					<textarea id={c.id} class="kit-input" rows="3" maxlength="1000" bind:value={text} aria-describedby={c.describedby}></textarea>
				{/snippet}
			</Field>
			<Button type="submit" variant="primary" disabled={busy || !text.trim()}>{T.add}</Button>
		</form>
		{#if notes.length === 0}
			<p class="none">{T.none}</p>
		{:else}
			<ul>
				{#each notes as n, i (i)}
					<li>
						<p class="body">{n.note}</p>
						<p class="meta">{n.by} · {jalali(n.at)}</p>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	.notes {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		margin-block-end: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	form {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-gap-inline);
	}
	form :global(.kit-field) {
		align-self: stretch;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		border-block-end: 1px solid var(--color-border-strong);
		padding-block: var(--space-gap-inline);
	}
	.body {
		margin: 0;
		white-space: pre-wrap;
	}
	.meta,
	.none {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
