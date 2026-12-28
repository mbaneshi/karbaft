<script lang="ts">
	import Field from '$lib/components/Field.svelte';
	import type { FieldSchema } from '$lib/types';

	/** Prose on several lines (`x-widget: textarea`, or a long string field), on the kit's field. */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error,
		required = false
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string; required?: boolean } = $props();
</script>

<Field {id} {label} {required} hint={field.readOnly ? field['x-hint'] : undefined} {error}>
	{#snippet control(c)}
		<textarea
			id={c.id}
			class="kit-input"
			readonly={field.readOnly}
			dir="auto"
			rows="3"
			maxlength={field.maxLength}
			aria-describedby={c.describedby}
			aria-invalid={c.invalid || undefined}
			bind:value
		></textarea>
	{/snippet}
</Field>

<style>
	textarea.kit-input {
		padding-block: 0.5rem;
		resize: vertical;
		line-height: 1.7;
	}
	/* Filled by the system: all of it shows, however narrow the screen. */
	textarea.kit-input:read-only {
		field-sizing: content;
		min-block-size: 5rem;
	}
</style>
