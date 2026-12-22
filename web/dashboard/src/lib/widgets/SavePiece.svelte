<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import TextField from '$lib/components/TextField.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { savePiece } from '$lib/api/compositions';
	import { problemMessage } from '$lib/messages';
	import { UI } from '$lib/messages/ui';
	import { fieldsOf, newPieceType, toPiece, type Ticked } from './pieces';
	import type { Block } from './outline';
	import type { BlockDef } from '$lib/types';

	/**
	 * «ذخیره به‌عنوان قطعه» (UI primitives stage 5c-2, decision P17): a name, a
	 * hint, and the selection's text, link, image and list fields, each with
	 * «قابل تغییر در هر استفاده». Ticked fields become the piece's props; the
	 * rest stay as they are in every use. On save the selection is replaced by
	 * an instance of the new piece (`onsaved`), which the owner saves with the page.
	 */
	let {
		open = $bindable(false),
		block,
		defs,
		idPrefix,
		onsaved
	}: {
		open?: boolean;
		block: Block;
		defs: BlockDef[];
		idPrefix: string;
		onsaved: (instance: Block) => void;
	} = $props();

	let name = $state('');
	let hint = $state('');
	let ticked = $state<string[]>([]);
	let failure = $state('');
	let busy = $state(false);
	const fields = $derived(fieldsOf(block, defs));
	const keyOf = (f: { id: string; key: string }) => `${f.id}/${f.key}`;

	/** Each ticked field's prop name: its key, made unique (`title`, `title_2`; `image_2_src`). */
	function names(): Ticked[] {
		const used = new Set<string>();
		return fields
			.filter((f) => ticked.includes(keyOf(f)))
			.map((f) => {
				let n = 1;
				let prop = f.key;
				while (used.has(prop)) prop = f.key.replace(/(_src)?$/, `_${++n}$1`);
				used.add(prop);
				return { id: f.id, key: f.key, name: prop };
			});
	}

	async function save() {
		if (!name.trim()) return;
		busy = true;
		failure = '';
		try {
			const piece = toPiece(block, names(), defs, { type: newPieceType(), label: name.trim(), hint: hint.trim() });
			const out = await savePiece(piece, 0);
			open = false;
			onsaved({ id: block.id, type: out.type, version: out.version, props: piece.fixtures[0] });
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open title={UI.saveAsPiece} description={UI.saveAsPieceHint}>
	<div class="form">
		<TextField id="{idPrefix}-name" label={UI.pieceName} bind:value={name} required />
		<TextField id="{idPrefix}-hint" label={UI.pieceHintField} bind:value={hint} />
		{#if fields.length}
			<fieldset>
				<legend>{UI.perUse}</legend>
				{#each fields as f (keyOf(f))}
					<label class="field">
						<input
							type="checkbox"
							checked={ticked.includes(keyOf(f))}
							onchange={(e) => (ticked = e.currentTarget.checked ? [...ticked, keyOf(f)] : ticked.filter((k) => k !== keyOf(f)))}
						/>
						<span>{f.label} ({UI.perUse}): <span dir="auto">{typeof f.value === 'string' ? f.value : ''}</span></span>
					</label>
				{/each}
			</fieldset>
		{/if}
		<p class="note">{UI.pieceLiteralNote}</p>
		{#if failure}<p class="error" role="alert">{failure}</p>{/if}
	</div>
	{#snippet actions()}
		<Button variant="primary" disabled={busy || !name.trim()} onclick={save}>{UI.savePiece}</Button>
		<Button variant="quiet" onclick={() => (open = false)}>{UI.cancel}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: 0.35rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.field {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		min-block-size: var(--size-touch);
		font-size: var(--font-size-sm);
		cursor: pointer;
	}
	.field input {
		inline-size: 1.1rem;
		block-size: 1.1rem;
		flex: none;
	}
	.note {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
	.error {
		margin: 0;
		color: var(--color-state-danger);
	}
</style>
