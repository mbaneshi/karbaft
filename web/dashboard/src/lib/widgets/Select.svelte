<script lang="ts">
	import type { FieldSchema } from '$lib/types';

	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: {
		id: string;
		label: string;
		field: FieldSchema;
		value: string | number;
		error?: string;
	} = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	<select {id} bind:value aria-invalid={error ? 'true' : undefined}>
		{#each field.enum ?? [] as option (option)}
			<option value={option}>{option}</option>
		{/each}
	</select>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
