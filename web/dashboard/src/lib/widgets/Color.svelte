<script lang="ts">
	import Field from '$lib/components/Field.svelte';
	import { SETTINGS } from '$lib/messages/settings';
	import type { FieldSchema } from '$lib/types';
	import { phrase } from '$lib/phrase';

	/** A colour: a swatch that opens the system picker beside the editable hex code. */
	let {
		id,
		label,
		field,
		value = $bindable(''),
		error
	}: { id: string; label: string; field: FieldSchema; value: string | null; error?: string } = $props();

	const HEX = /^#[0-9a-fA-F]{6}$/;
	// The picker needs a valid colour: while a code is half-typed it shows black.
	// A colour left out shows no colour at all, so six empty ones do not read as six blacks.
	let swatch = $derived(HEX.test(value ?? '') ? (value ?? '').toLowerCase() : '#000000');
	/** A colour that may be left out (its type allows null): emptied, it is sent as null. */
	const optional = $derived(Array.isArray(field.type) && field.type.includes('null'));
	function typed(text: string) {
		value = text === '' && optional ? null : text;
	}
</script>

<Field {id} {label} hint={field['x-hint']} {error}>
	{#snippet control(c)}
		<div class="color">
			<span class="swatch" style:background-color={value ? swatch : 'transparent'}>
				<input
					id="{id}-pick"
					type="color"
					value={swatch}
					oninput={(e) => (value = e.currentTarget.value.toUpperCase())}
					aria-label={phrase(SETTINGS.pickColor, { label })}
				/>
			</span>
			<input
				id={c.id}
				class="kit-input"
				type="text"
				dir="ltr"
				value={value ?? ''}
				oninput={(e) => typed(e.currentTarget.value)}
				maxlength={field.maxLength ?? 7}
				spellcheck="false"
				autocomplete="off"
				aria-describedby={c.describedby}
				aria-invalid={c.invalid || undefined}
			/>
		</div>
	{/snippet}
</Field>

<style>
	.color {
		display: flex;
		gap: var(--space-gap-inline);
		align-items: center;
	}
	.color .kit-input {
		font-family: ui-monospace, monospace;
	}
	/* The swatch shows the colour; the system picker sits over it, transparent. */
	.swatch {
		position: relative;
		flex: none;
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
		border: 1px solid var(--color-border-strong);
		border-radius: var(--radius-control);
	}
	.swatch input {
		position: absolute;
		inset: 0;
		inline-size: 100%;
		block-size: 100%;
		margin: 0;
		padding: 0;
		border: 0;
		opacity: 0;
		cursor: pointer;
	}
	.swatch:focus-within {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
