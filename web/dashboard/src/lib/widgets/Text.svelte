<script lang="ts">
	import TextField from '$lib/components/TextField.svelte';
	import type { FieldSchema } from '$lib/types';

	/** A schema string field on the kit's text field; the server validates the pattern. */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string; required?: boolean } = $props();
</script>

<!-- Trailing spaces never mean anything in a one-line field (alt="Tasvir Banesh "): drop them on leaving it. -->
<TextField
	{id}
	{label}
	{required}
	bind:value
	{error}
	hint={field['x-hint']}
	maxlength={field.maxLength}
	onblur={() => {
		if (typeof value === 'string' && value !== value.trimEnd()) value = value.trimEnd();
	}}
/>
