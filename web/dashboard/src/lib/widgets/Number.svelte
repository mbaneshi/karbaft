<script lang="ts">
	import type { FieldSchema } from '$lib/types';

	let {
		id,
		label,
		field,
		value = $bindable(0),
		error
	}: { id: string; label: string; field: FieldSchema; value: number; error?: string } = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	<input
		{id}
		type="number"
		bind:value
		min={field.minimum}
		max={field.maximum}
		step={field.type === 'integer' ? 1 : 'any'}
		aria-invalid={error ? 'true' : undefined}
	/>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
