<script lang="ts">
	import { StatCard } from '$lib/components/data';
	import type { Figure } from './operatorItems';

	/**
	 * A few headline figures as stat cards in a grid (#804): the wallet's
	 * available and held amounts and what has been spent so far. A balance
	 * has no previous period, so no card carries a comparison. The note under
	 * them says what the figures cannot (the wallet is not active yet).
	 */
	let { figures, note = null }: { figures: Figure[]; note?: string | null } = $props();
</script>

<div class="wallet-figures">
	<div class="grid">
		{#each figures as f (f.key)}
			<StatCard label={f.label} value={f.value} format={f.format ?? 'number'} hint={f.hint} compare={false} />
		{/each}
	</div>
	{#if note}<p class="note" role="status">{note}</p>{/if}
</div>

<style>
	.wallet-figures {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-inline);
		min-inline-size: 0;
	}
	/* The columns `ViewGrid` gives its cards: as many as fit, each at least 9.5rem. */
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
		gap: var(--space-gap-stack);
	}
	.note {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
