<script lang="ts">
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

<div class="items" role="group" aria-labelledby="{id}-l">
	<span id="{id}-l">{label}</span>
	{#each value as _, i (i)}
		<div class="item">
			<SchemaForm bare idPrefix="{id}-{i}-" schema={itemSchema} bind:value={value[i]} errorCodes={under(errorCodes, `/${i}`)} />
			<button type="button" onclick={() => value.splice(i, 1)}>{UI.removeItem}</button>
		</div>
	{/each}
	<button type="button" onclick={() => value.push({})}>{UI.addItem}</button>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
