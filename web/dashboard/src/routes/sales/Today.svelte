<script lang="ts">
	import { Button } from '$lib/components';
	import { jalaliDay } from '$lib/jalali';
	import { SALES } from '$lib/messages/sales';
	import { dayIn } from '../crm/logic';
	import type { Deal, Today } from './logic';

	/** The few to work on today: who, the trade, one reason, and the way in. */
	let { items, tz, tradeName, onopen }: { items: Today[]; tz: string; tradeName: (c: string) => string; onopen: (d: Deal) => void } = $props();

	function reason({ deal, why }: Today): string {
		if (why === 'due') return deal.due === 'overdue' ? SALES.todayOverdue(jalaliDay(dayIn(new Date(deal.followUp), tz))) : SALES.todayDue;
		if (why === 'answered') return SALES.todayAnswered;
		return deal.found.finding || SALES.todayNew;
	}
</script>

<section class="today" data-testid="today" aria-labelledby="sales-today">
	<h2 id="sales-today">{SALES.todayTitle}</h2>
	{#if items.length === 0}
		<p class="quiet">{SALES.todayNone}</p>
	{:else}
		<ol>
			{#each items as item (item.deal.id)}
				<li data-why={item.why}>
					<div class="who">
						<strong>{item.deal.business || item.deal.title}</strong>
						{#if item.deal.category}<span class="quiet">{tradeName(item.deal.category)}</span>{/if}
						<p>{reason(item)}</p>
					</div>
					<span class="act"><Button aria-label="{SALES.todayOpen}: {item.deal.business || item.deal.title}" onclick={() => onopen(item.deal)}>{SALES.todayOpen}</Button></span>
				</li>
			{/each}
		</ol>
	{/if}
</section>

<style>
	.today {
		display: grid;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	h2,
	p {
		margin: 0;
	}
	ol {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-stack);
		padding-block: var(--space-gap-stack);
		border-block-end: 1px solid var(--color-border);
	}
	.act {
		flex-shrink: 0;
		white-space: nowrap;
	}
	.who {
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}
	.quiet {
		color: var(--color-text-muted);
	}
</style>
