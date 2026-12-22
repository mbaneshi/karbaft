<script lang="ts">
	import { untrack } from 'svelte';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import ResponsiveStep from './ResponsiveStep.svelte';
	import type { FieldSchema, ObjectSchema } from '$lib/types';

	/**
	 * A node's style (UI primitives stage 3b) as a fold of step choices. It
	 * edits a copy and writes back only what changed: a chosen step is set,
	 * a cleared one removed, so opening and closing it changes nothing. A key
	 * that may change by screen (an `anyOf` with an object arm, UI primitives
	 * stage 5b) gets its own three choices.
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

	/** A key whose value may be `{base, tablet, desktop}`. */
	const byScreen = (f: FieldSchema | undefined) => (f?.anyOf ?? []).some((a) => a.type === 'object');
	// svelte-ignore state_referenced_locally
	const all = schema.properties ?? {};
	// svelte-ignore state_referenced_locally
	const responsive = (schema['x-order'] ?? Object.keys(all)).filter((k) => byScreen(all[k]));
	const keys = Object.keys(all).filter((k) => !responsive.includes(k));
	// svelte-ignore state_referenced_locally
	const plain: ObjectSchema = responsive.length
		? { ...schema, properties: Object.fromEntries(keys.map((k) => [k, all[k]])), 'x-order': (schema['x-order'] ?? []).filter((k) => keys.includes(k)) }
		: schema;
	let local = $state<Record<string, unknown>>(Object.fromEntries(keys.map((k) => [k, read(k) ?? null])));
	// Open at first only when the node holds a style.
	const open = [...keys, ...responsive].some((k) => read(k) != null);

	$effect(() => {
		for (const k of keys) {
			const v = local[k] === '' || local[k] === undefined ? null : local[k];
			if (v !== untrack(() => read(k) ?? null)) write(k, v ?? undefined);
		}
	});
</script>

<details class="style" {open}>
	<summary>{label}</summary>
	<SchemaForm bare {idPrefix} schema={plain} bind:value={local} />
	{#each responsive as k (k)}
		<ResponsiveStep {idPrefix} name={k} schema={all[k]} value={read(k)} write={(v) => write(k, v)} />
	{/each}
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
