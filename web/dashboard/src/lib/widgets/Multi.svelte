<script lang="ts">
	import Checkbox from '$lib/components/Checkbox.svelte';
	import { enumOptions } from '$lib/schemaFields';
	import type { FieldSchema } from '$lib/types';

	/** An array of enum values (`items.enum`) as a group of checkboxes, each by its Persian label; the order follows the enum. */
	let {
		id,
		label,
		field,
		value = $bindable([]),
		error
	}: { id: string; label: string; field: FieldSchema; value: string[] | null; error?: string } = $props();

	const options = $derived(enumOptions(field.items ?? {}));
	const has = (v: string) => (value ?? []).includes(v);
	function toggle(v: string, on: boolean) {
		const next = new Set(value ?? []);
		if (on) next.add(v);
		else next.delete(v);
		value = options.map((o) => o.value).filter((o) => next.has(o));
	}
</script>

<fieldset class="multi" aria-describedby={error ? `${id}-err` : undefined}>
	<legend>{label}</legend>
	{#each options as o (o.value)}
		<Checkbox id="{id}-{o.value}" label={o.label} checked={has(o.value)} onchange={(e: boolean) => toggle(o.value, e)} />
	{/each}
	{#if field['x-hint']}<p class="hint">{field['x-hint']}</p>{/if}
	{#if error}<p class="err" id="{id}-err" role="alert">{error}</p>{/if}
</fieldset>

<style>
	.multi {
		border: 0;
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		font-weight: 600;
	}
	.hint,
	.err {
		margin: 0;
		font-size: var(--font-size-sm);
	}
	.hint {
		color: var(--color-text-muted);
	}
	.err {
		color: var(--color-state-danger);
	}
</style>
