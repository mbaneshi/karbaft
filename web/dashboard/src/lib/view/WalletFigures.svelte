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
	<div class="grid" data-cards>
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
	/*
	 * As many cards across as fit, each at least 11rem so an amount in rial
	 * stays on one line; a card left alone on the last row takes the whole row.
	 */
	.grid {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-stack);
	}
	.grid > :global(*) {
		flex: 1 1 11rem;
	}
	.note {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
