<script lang="ts">
	import TextField from '$lib/components/TextField.svelte';
	import type { FieldSchema } from '$lib/types';

	/** A schema string field on the kit's text field; the server validates the pattern. */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string } = $props();
</script>

<TextField {id} {label} bind:value {error} maxlength={field.maxLength} />
