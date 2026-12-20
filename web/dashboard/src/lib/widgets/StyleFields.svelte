<script lang="ts">
	import { untrack } from 'svelte';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { ObjectSchema } from '$lib/types';

	/**
	 * A node's style (UI primitives stage 3b) as a fold of step choices. It
	 * edits a copy and writes back only what changed: a chosen step is set,
	 * a cleared one removed, so opening and closing it changes nothing.
	 */
	let {
		idPrefix,
		label,
		schema,
		read,
		write
	}: {
		idPrefix: string;
		label: string;
		schema: ObjectSchema;
		/** The node's value of a style key (absent: undefined). */
		read: (key: string) => unknown;
		/** Sets a key, or removes it for `undefined`. */
		write: (key: string, value: unknown) => void;
	} = $props();

	// svelte-ignore state_referenced_locally
	const keys = Object.keys(schema.properties ?? {});
	let local = $state<Record<string, unknown>>(Object.fromEntries(keys.map((k) => [k, read(k) ?? null])));
	// Open at first only when the node holds a style.
	const open = keys.some((k) => read(k) != null);

	$effect(() => {
		for (const k of keys) {
			const v = local[k] === '' || local[k] === undefined ? null : local[k];
			if (v !== untrack(() => read(k) ?? null)) write(k, v ?? undefined);
		}
	});
</script>

<details class="style" {open}>
	<summary>{label}</summary>
	<SchemaForm bare {idPrefix} {schema} bind:value={local} />
</details>

<style>
	.style {
		margin-block-end: var(--space-gap-inline);
	}
	.style > summary {
		min-block-size: var(--size-touch);
		padding-block: 0.6rem;
		font-size: var(--font-size-sm);
		font-weight: 600;
		cursor: pointer;
	}
</style>
