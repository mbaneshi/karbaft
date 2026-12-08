<script lang="ts">
	import Badge from '../Badge.svelte';
	import Sparkline from './Sparkline.svelte';
	import { faPercent, formatValue, type ValueFormat } from './format';
	import { trend } from './trend';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * One headline number with its change against the previous period. The
	 * change reads as words and an arrow, not colour alone; `better` says
	 * which direction is good (bounce rate: `down`).
	 */
	let {
		label,
		value,
		previous = null,
		format = 'number',
		better = 'up',
		series,
		hint,
		compare = true
	}: {
		label: string;
		value: number;
		previous?: number | null;
		format?: ValueFormat;
		better?: 'up' | 'down';
		/** Optional daily values for a sparkline. */
		series?: number[];
		hint?: string;
		/** The change against the previous period; off for figures that have none (a balance). */
		compare?: boolean;
	} = $props();

	const t = $derived(trend(value, previous));
	const moved = $derived(t.direction === 'up' || t.direction === 'down');
	const tone = $derived(moved ? (t.direction === better ? 'success' : 'danger') : 'neutral');
	const pct = $derived(t.ratio === null ? '' : faPercent(t.ratio));
	const words = $derived(
		t.direction === 'none'
			? KIT_DATA.noPrevious
			: t.direction === 'same'
				? KIT_DATA.same
				: t.direction === 'up'
					? KIT_DATA.more(pct)
					: KIT_DATA.less(pct)
	);
</script>

<article class="stat" aria-label={label}>
	<p class="label" aria-hidden="true">{label}</p>
	<div class="main">
		<p class="value">{formatValue(value, format)}</p>
		{#if series && series.length > 1}<Sparkline values={series} {label} {format} />{/if}
	</div>
	{#if compare}
	<p class="trend" data-direction={t.direction}>
		{#if moved}
			<Badge tone={tone as 'success' | 'danger'}>
				<svg class="arrow" class:down={t.direction === 'down'} viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
					<path d="M6 2.5 10 8H2Z" />
				</svg>
				<span class="kit-visually-hidden">{words}</span>
				<span aria-hidden="true">{pct || '—'}</span>
			</Badge>
			<span class="words" aria-hidden="true">{KIT_DATA.previous}: {previous === null ? '' : formatValue(previous, format)}</span>
		{:else}
			<span class="words">{words}</span>
		{/if}
	</p>
	{/if}
	{#if hint}<p class="hint">{hint}</p>{/if}
</article>

<style>
	.stat {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		color: var(--color-text-default);
		min-inline-size: 0;
	}
	.label {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.main {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}
	.value {
		margin: 0;
		font-size: var(--font-size-xl);
		font-weight: 700;
		line-height: 1.2;
		font-variant-numeric: tabular-nums;
	}
	.trend {
		margin: 0;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
		font-size: var(--font-size-sm);
	}
	.words {
		color: var(--color-text-muted);
	}
	.trend :global(.badge) {
		gap: 0.25rem;
	}
	.arrow {
		fill: currentColor;
	}
	.arrow.down {
		transform: rotate(180deg);
	}
	.hint {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	@container (max-width: 14rem) {
		.main {
			flex-direction: column;
			align-items: flex-start;
		}
	}
</style>
