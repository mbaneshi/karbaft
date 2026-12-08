<script lang="ts">
	import type { FieldSchema } from '$lib/types';

	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string; error?: string } = $props();

	const HEX = /^#[0-9a-fA-F]{6}$/;
	// The picker needs a valid colour: while a code is half-typed it shows black.
	let swatch = $derived(HEX.test(value) ? value.toLowerCase() : '#000000');
</script>

<div class="field">
	<label for={id}>{label}</label>
	<div class="color">
		<input
			id="{id}-pick"
			type="color"
			value={swatch}
			oninput={(e) => (value = e.currentTarget.value.toUpperCase())}
			aria-label={`انتخاب ${label}`}
		/>
		<input
			{id}
			type="text"
			dir="ltr"
			bind:value
			maxlength={field.maxLength ?? 7}
			pattern={field.pattern}
			spellcheck="false"
			aria-invalid={error ? 'true' : undefined}
		/>
	</div>
	{#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
