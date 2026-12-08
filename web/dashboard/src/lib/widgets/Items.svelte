<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import { UI } from '$lib/messages/ui';
	import { under } from '$lib/pointers';
	import SchemaForm from '$lib/SchemaForm.svelte';
	import type { Errors, ObjectSchema } from '$lib/types';

	let {
		id,
		label,
		itemSchema,
		value = $bindable([]),
		errorCodes = {},
		error
	}: {
		id: string;
		label: string;
		itemSchema: ObjectSchema;
		value: Record<string, unknown>[];
		/** Pointers relative to the list: `/0/title`. */
		errorCodes?: Errors;
		error?: string;
	} = $props();
</script>

<fieldset class="items">
	<legend id="{id}-l">{label}</legend>
	{#each value as _, i (i)}
		<div class="item">
			<SchemaForm bare idPrefix="{id}-{i}-" schema={itemSchema} bind:value={value[i]} errorCodes={under(errorCodes, `/${i}`)} />
			<div><Button variant="quiet" onclick={() => value.splice(i, 1)}>{UI.removeItem}</Button></div>
		</div>
	{/each}
	<div><Button id={value.length ? undefined : id} icon="plus" onclick={() => value.push({})}>{UI.addItem}</Button></div>
	{#if error}<p class="err" role="alert">{error}</p>{/if}
</fieldset>

<style>
	.items {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}
	legend {
		padding: 0;
		margin-block-end: var(--space-gap-inline);
		font-size: var(--font-size-sm);
		font-weight: 600;
	}
	.item {
		padding: var(--space-inset-card);
		padding-block-end: 0.5rem;
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		background: var(--color-surface-raised);
	}
	.item > div {
		display: flex;
		justify-content: flex-end;
	}
	.err {
		margin: 0;
		color: var(--color-state-danger);
		font-size: var(--font-size-sm);
	}
</style>
