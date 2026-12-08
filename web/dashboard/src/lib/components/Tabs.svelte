<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Tabs } from 'bits-ui';

	/** Tabs (Bits UI; arrows follow the reading direction). `panel` renders one tab's content. */
	let {
		items,
		value = $bindable(items[0]?.value ?? ''),
		label,
		panel
	}: {
		items: { value: string; label: string; disabled?: boolean }[];
		value?: string;
		label: string;
		panel: Snippet<[string]>;
	} = $props();
</script>

<Tabs.Root bind:value class="kit-tabs">
	<Tabs.List class="kit-tablist" aria-label={label}>
		{#each items as t (t.value)}
			<Tabs.Trigger value={t.value} disabled={t.disabled} class="kit-tab">{t.label}</Tabs.Trigger>
		{/each}
	</Tabs.List>
	{#each items as t (t.value)}
		<Tabs.Content value={t.value} class="kit-tabpanel">{@render panel(t.value)}</Tabs.Content>
	{/each}
</Tabs.Root>

<style>
	:global(.kit-tablist) {
		display: flex;
		gap: 0.25rem;
		border-block-end: 1px solid var(--color-border-default);
		overflow-x: auto;
		scrollbar-width: thin;
	}
	:global(.kit-tab) {
		min-block-size: var(--kit-size-touch);
		padding-inline: 1rem;
		border: 0;
		border-block-end: 3px solid transparent;
		background: none;
		color: var(--kit-color-text-muted);
		font: inherit;
		cursor: pointer;
		white-space: nowrap;
	}
	:global(.kit-tab:hover) {
		color: var(--color-text-default);
	}
	:global(.kit-tab[data-state='active']) {
		color: var(--color-text-brand);
		border-block-end-color: var(--color-text-brand);
		font-weight: 600;
	}
	:global(.kit-tab:focus-visible) {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
		outline-offset: -3px;
	}
	:global(.kit-tabpanel) {
		padding-block: var(--space-gap-stack);
	}
	:global(.kit-tabpanel:focus-visible) {
		outline: var(--kit-focus-ring-width) solid var(--color-focus-ring);
	}
</style>
