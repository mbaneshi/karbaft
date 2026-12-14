<script lang="ts">
	import NumberField from '$lib/components/NumberField.svelte';
	import type { FieldSchema } from '$lib/types';

	/** A schema number on the kit's number field (any digit script, 44 px steppers). */
	let {
		id,
		label,
		field,
		value = $bindable(0),
		error
	}: { id: string; label: string; field: FieldSchema; value: number | null; error?: string } = $props();
</script>

<NumberField {id} {label} bind:value {error} min={field.minimum} max={field.maximum} hint={field['x-hint']} />
