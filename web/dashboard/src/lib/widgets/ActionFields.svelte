<script lang="ts">
	import { untrack } from 'svelte';
	import { UI } from '$lib/messages/ui';
	import { Ltr } from '$lib/components';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { ActionInfo, ObjectSchema } from '$lib/types';

	/**
	 * What a block that acts runs (UI primitives stage 4b) as a fold: the
	 * intake command of the form's own record, or the default (no `on`).
	 * Choosing the command writes `on.submit.command` and keeps an `input`
	 * the block already holds; choosing the default removes `on`. The input
	 * is shown, not edited: editing it waits for form fields as nodes (map
	 * stage 5). Opening and closing the fold changes nothing.
	 */
	let {
		idPrefix,
		actions,
		target,
		read,
		write
	}: {
		idPrefix: string;
		/** Every intake command (`x-actions`). */
		actions: ActionInfo[];
		/** The record the form's target prop names. */
		target: string;
		/** The block's `on` (absent: undefined). */
		read: () => Record<string, unknown> | undefined;
		/** Sets `on`, or removes it for `undefined`. */
		write: (on: Record<string, unknown> | undefined) => void;
	} = $props();

	type Submit = { command?: string; input?: Record<string, string> };
	const submit = () => read()?.submit as Submit | undefined;

	// svelte-ignore state_referenced_locally
	const mine = actions.filter((a) => a.command === `${target}.intake`);
	const schema: ObjectSchema = {
		type: 'object',
		'x-order': ['command'],
		properties: {
			command: {
				type: ['string', 'null'],
				enum: [...mine.map((a) => a.command), null],
				'x-labels': [...mine.map((a) => a.label), UI.actDefault],
				'x-label': UI.actCommand
			}
		}
	};

	// svelte-ignore state_referenced_locally
	let local = $state<Record<string, unknown>>({ command: submit()?.command ?? null });

	$effect(() => {
		const command = (local.command as string | null | undefined) ?? null;
		if (command === untrack(() => submit()?.command ?? null)) return;
		const input = untrack(() => submit()?.input);
		write(command ? { submit: { command, ...(input ? { input } : {}) } } : undefined);
	});

	const rows = $derived(Object.entries(submit()?.input ?? {}));
</script>

<details class="act">
	<summary>{UI.actForm}</summary>
	<SchemaForm bare {idPrefix} {schema} bind:value={local} />
	{#if rows.length}
		<ul class="input" aria-label={UI.actInput}>
			{#each rows as [field, path] (field)}
				<li><Ltr code text={field} /> ← <Ltr code text={path} /></li>
			{/each}
		</ul>
	{/if}
</details>

<style>
	.act {
		margin-block-end: var(--space-gap-inline);
	}
	.act > summary {
		min-block-size: var(--size-touch);
		padding-block: 0.6rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
		cursor: pointer;
	}
	.input {
		margin: 0;
		padding-inline-start: 0;
		list-style: none;
		font-size: var(--font-size-sm);
	}
</style>
