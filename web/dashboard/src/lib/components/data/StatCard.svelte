<script lang="ts">
	import Badge from '../Badge.svelte';
	import Sparkline from './Sparkline.svelte';
	import { faPercent, formatValue, type ValueFormat } from './format';
	import { trend } from './trend';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * One headline number with its change against the previous period. The
	 * change reads as words and an arrow, not colour alone; `better` says
	 * which direction is good (bounce rate: `down`). How tall it is, the row says
	 * (`data-cards` on what holds the row): low when no card of it has anything to
	 * compare, one height for all. A card in no row is the page's own number: tall.
	 */
	let {
		label,
		value,
		previous = null,
		format = 'number',
		better = 'up',
		series,
		hint,
		compare = true,
		ends
	}: {
		label: string;
		/** `null`: a number nobody could count, said so and never shown as zero. */
		value: number | null;
		previous?: number | null;
		format?: ValueFormat;
		better?: 'up' | 'down';
		/** Optional daily values, oldest first: a trend strip under the number. */
		series?: number[];
		/** What the first and last points are (e.g. their Jalali days), printed under the strip's ends. */
		ends?: [string, string];
		hint?: string;
		/** The change against the previous period; off for figures that have none (a balance). */
		compare?: boolean;
	} = $props();

	/** It has more to show than its number: then its whole row is tall. */
	const full = $derived(compare || (!!series && series.length > 1));
	let stripW = $state(0);
	const t = $derived(trend(value ?? 0, value === null ? null : previous));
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

<article class={["stat", { full }]} aria-label={label}>
	<p class="label" aria-hidden="true">{label}</p>
	<p class="value">{value === null ? KIT_DATA.unknown : formatValue(value, format)}</p>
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
	{#if series && series.length > 1}
		<div class="strip" bind:clientWidth={stripW}>
			<Sparkline values={series} {label} {format} width={stripW || 200} height={36} axis />
			<p class="ends" aria-hidden="true">
				<span dir="rtl">{ends?.[0] ?? ''}</span>
				<span dir="rtl" class="last">{ends ? `${ends[1]}: ` : ''}<b>{formatValue(series[series.length - 1], format)}</b></span>
			</p>
		</div>
	{/if}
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
	:global([data-cards]:not(:has(.stat.full))) .stat {
		gap: 0;
		padding-block: 0.6rem;
	}
	:global([data-cards]:not(:has(.stat.full))) .value {
		font-size: var(--font-size-lg);
		font-weight: 600;
		line-height: inherit;
	}
	.label {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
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
	.strip {
		margin-block-start: 0.25rem;
		min-inline-size: 0;
	}
	.strip :global(svg) {
		display: block;
	}
	/* time runs left to right: the oldest day under the left end, the newest (with its value) under the right */
	.ends {
		direction: ltr;
		display: flex;
		justify-content: space-between;
		gap: 0.5rem;
		margin: 0.2rem 0 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.ends span {
		unicode-bidi: isolate;
	}
	.ends b {
		color: var(--color-text-default);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
</style>
