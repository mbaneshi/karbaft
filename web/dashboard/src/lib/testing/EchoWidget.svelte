<script lang="ts">
	import type { FieldSchema } from '$lib/types';

	/** A stand-in widget for the registry tests: a range input that shows the field's maximum. */
	let {
		id,
		label,
		field,
		value = $bindable(0),
		error
	}: { id: string; label: string; field: FieldSchema; value: number; error?: string } = $props();
</script>

<label for={id}>{label}</label>
<input {id} type="range" min="0" max={field.maximum ?? 5} bind:value data-widget="echo" />
{#if error}<p>{error}</p>{/if}
