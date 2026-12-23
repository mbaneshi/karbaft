<script lang="ts">
	import { ToggleGroup } from 'bits-ui';

	/**
	 * A group of toggle buttons (Bits UI toggle group): one pressed at a time,
	 * or several with `multiple`. For a quick filter over what is on the page;
	 * a view of one thing is `Tabs`, an on/off setting is `Toggle`.
	 */
	interface Item {
		value: string;
		label: string;
		/** A short note after the label, e.g. a count; read as part of the name. */
		note?: string;
		disabled?: boolean;
	}

	let {
		label,
		items,
		value = $bindable(''),
		values = $bindable([]),
		multiple = false,
		disabled = false,
		onchange
	}: {
		label: string;
		items: Item[];
		/** The pressed item when one may be pressed; '' when none is. */
		value?: string;
		/** The pressed items with `multiple`. */
		values?: string[];
		multiple?: boolean;
		disabled?: boolean;
		onchange?: (v: string | string[]) => void;
	} = $props();

	const pressed = $derived(multiple ? values : value ? [value] : []);

	function change(next: string[]) {
		if (multiple) {
			values = next;
			onchange?.(next);
			return;
		}
		// One at a time: the newly pressed one wins; pressing the pressed one again releases it.
		value = next.find((v) => v !== value) ?? '';
		onchange?.(value);
	}
</script>

<!-- Always the "several" kind underneath, so every button carries aria-pressed in both modes. -->
<ToggleGroup.Root type="multiple" bind:value={() => pressed, change} {disabled} aria-label={label} class="kit-toggle-group">
	{#each items as t (t.value)}
		<ToggleGroup.Item value={t.value} disabled={t.disabled} class="kit-toggle-item">
			<span>{t.label}</span>{#if t.note}{' '}<span class="kit-toggle-note">{t.note}</span>{/if}
		</ToggleGroup.Item>
	{/each}
</ToggleGroup.Root>

<style>
	:global(.kit-toggle-group) {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
	}
	:global(.kit-toggle-item) {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		min-block-size: var(--size-touch);
		padding: 0.3rem 0.9rem;
		font: inherit;
		font-size: var(--font-size-sm);
		color: var(--color-text-default);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-pill);
		cursor: pointer;
		white-space: nowrap;
	}
	:global(.kit-toggle-item:hover:not([data-disabled])) {
		background: var(--color-surface-hover);
	}
	:global(.kit-toggle-item[data-state='on']) {
		background: var(--color-surface-selected);
		border-color: var(--color-text-brand);
		color: var(--color-text-brand);
		/* A thicker edge, not a heavier weight: a bolder label would widen the button and move its neighbours. */
		box-shadow: inset 0 0 0 1px var(--color-text-brand);
	}
	:global(.kit-toggle-item[data-disabled]) {
		color: var(--color-text-muted);
		cursor: not-allowed;
	}
	:global(.kit-toggle-item:focus-visible) {
		outline: var(--size-focus-ring) solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	:global(.kit-toggle-note) {
		color: var(--color-text-muted);
		font-weight: 400;
	}
</style>
