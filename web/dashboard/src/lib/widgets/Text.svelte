<script lang="ts">
	import type { FieldSchema } from '$lib/types';

	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string } = $props();
</script>

<div class="field">
	<label for={id}>{label}</label>
	<input
		{id}
		type="text"
		bind:value
		maxlength={field.maxLength}
		pattern={field.pattern}
		aria-invalid={error ? 'true' : undefined}
	/>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
