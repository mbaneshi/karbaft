<script lang="ts">
	import { untrack } from 'svelte';
	import Field from './Field.svelte';
	import Icon from './Icon.svelte';
	import { faDigits, parseNumber } from './digits';
	import { KIT } from '$lib/messages/kit';

	/**
	 * A number typed in any digit script (Persian, Arabic or Latin). The
	 * value is a number or null; out-of-range and non-numbers show an error
	 * on blur. The steppers are 44 px buttons, left out with `steppers={false}`.
	 */
	let {
		id,
		label,
		value = $bindable(null),
		min,
		max,
		step = 1,
		hint,
		error,
		required = false,
		disabled = false,
		steppers = true
	}: {
		id: string;
		label: string;
		value?: number | null;
		min?: number;
		max?: number;
		step?: number;
		hint?: string;
		error?: string;
		required?: boolean;
		disabled?: boolean;
		/** The −/+ buttons; off for a value nobody steps through, such as money. */
		steppers?: boolean;
	} = $props();

	let text = $state(untrack(() => (value == null ? '' : faDigits(value))));
	let ownError = $state('');

	$effect(() => {
		// follow outside changes without clobbering what is being typed
		if (parseNumber(untrack(() => text)) !== value) text = value == null ? '' : faDigits(value);
	});

	function check(n: number | null): string {
		if (n == null) return text.trim() === '' ? '' : KIT.notANumber;
		if (min != null && n < min) return KIT.min(faDigits(min));
		if (max != null && n > max) return KIT.max(faDigits(max));
		return '';
	}

	function oninput() {
		const n = parseNumber(text);
		value = n;
		if (ownError) ownError = check(n);
	}

	function onblur() {
		ownError = check(parseNumber(text));
	}

	function bump(dir: 1 | -1) {
		let n = (typeof value === 'number' ? value : (min ?? 0)) + dir * step;
		if (min != null) n = Math.max(min, n);
		if (max != null) n = Math.min(max, n);
		value = n;
		text = faDigits(n);
		ownError = '';
	}
</script>

<Field {id} {label} {hint} error={error || ownError} {required}>
	{#snippet control(c)}
		<div class="num">
			{#if steppers}
				<button type="button" class="step" aria-label={KIT.decrease} {disabled} onclick={() => bump(-1)}><span aria-hidden="true">−</span></button>
			{/if}
			<input
				id={c.id}
				class="kit-input"
				type="text"
				inputmode="decimal"
				dir="ltr"
				{required}
				{disabled}
				bind:value={text}
				{oninput}
				{onblur}
				aria-describedby={c.describedby}
				aria-invalid={c.invalid || undefined}
			/>
			{#if steppers}
				<button type="button" class="step" aria-label={KIT.increase} {disabled} onclick={() => bump(1)}><Icon name="plus" size={18} /></button>
			{/if}
		</div>
	{/snippet}
</Field>

<style>
	.num {
		display: flex;
		gap: 0.25rem;
	}
	.num :global(.kit-input) {
		text-align: center;
		min-inline-size: 0;
	}
	.step {
		flex: none;
		display: grid;
		place-items: center;
		inline-size: var(--size-touch);
		block-size: var(--size-touch);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-control);
		background: var(--color-surface-raised);
		color: var(--color-text-brand);
		font: inherit;
		font-size: var(--font-size-lg);
		cursor: pointer;
	}
	.step:hover:not(:disabled) {
		background: var(--color-surface-hover);
	}
	.step:focus-visible {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
</style>
