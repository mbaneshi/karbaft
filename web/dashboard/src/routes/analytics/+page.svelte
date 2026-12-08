<script lang="ts">
	import { analytics, type AnalyticsReport } from '$lib/api/analytics';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { jalaliDay } from '$lib/jalali';
	import { ANALYTICS } from '$lib/messages/analytics';
	import { problemMessage } from '$lib/messages';

	const WINDOWS = [7, 30, 90] as const;
	let days = $state<(typeof WINDOWS)[number]>(30);
	let report = $state<AnalyticsReport | null>(null);
	let error = $state('');

	$effect(() => {
		const d = days;
		error = '';
		analytics(d).then(
			(r) => (report = r),
			(e) => (error = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR)
		);
	});

	const peak = $derived(Math.max(1, ...(report?.per_day.map((d) => d.views) ?? [])));
	const fmt = new Intl.NumberFormat('fa-IR');
</script>

<h1>{ANALYTICS.title}</h1>

<div class="field">
	<label for="window">{ANALYTICS.window}</label>
	<select id="window" bind:value={days}>
		{#each WINDOWS as w (w)}<option value={w}>{ANALYTICS.days(w)}</option>{/each}
	</select>
</div>

{#if error}
	<p class="error" role="alert">{error}</p>
{:else if report}
	<section class="card">
		<h2>{ANALYTICS.total}: <span data-testid="total">{fmt.format(report.total)}</span></h2>
		{#if report.total === 0}
			<p>{ANALYTICS.none}</p>
		{/if}
		<h3>{ANALYTICS.perDay}</h3>
		<svg
			class="bars"
			role="img"
			aria-label={ANALYTICS.perDay}
			viewBox="0 0 {report.per_day.length * 10} 100"
			preserveAspectRatio="none"
		>
			{#each report.per_day as d, i (d.day)}
				{@const h = (d.views / peak) * 100}
				<rect x={i * 10 + 1} y={100 - h} width="8" height={h}>
					<title>{jalaliDay(d.day)}: {fmt.format(d.views)}</title>
				</rect>
			{/each}
		</svg>
		<p class="range">
			<span>{jalaliDay(report.per_day[0].day)}</span>
			<span>{jalaliDay(report.per_day[report.per_day.length - 1].day)}</span>
		</p>
	</section>

	<section class="card">
		<h2>{ANALYTICS.topPages}</h2>
		<ol class="top">
			{#each report.top_pages as p (p.path)}
				<li>
					<bdi dir="ltr">{p.path}</bdi>
					<span class="bar" style="inline-size:{(p.views / (report.top_pages[0]?.views || 1)) * 100}%"></span>
					<span>{fmt.format(p.views)}</span>
				</li>
			{/each}
		</ol>
	</section>

	<section class="card">
		<h2>{ANALYTICS.topReferrers}</h2>
		<ol class="top">
			{#each report.top_referrers as r (r.host)}
				<li>
					<bdi dir="ltr">{r.host}</bdi>
					<span class="bar" style="inline-size:{(r.views / (report.top_referrers[0]?.views || 1)) * 100}%"></span>
					<span>{fmt.format(r.views)}</span>
				</li>
			{/each}
		</ol>
	</section>
	<p class="range">{ANALYTICS.privacy}</p>
{/if}

<style>
	.bars {
		inline-size: 100%;
		block-size: 8rem;
		fill: var(--color-text-brand);
	}
	.range {
		display: flex;
		justify-content: space-between;
		font-size: var(--font-size-sm);
		opacity: 0.75;
	}
	.top {
		list-style: none;
		padding: 0;
		display: grid;
		gap: 0.4rem;
	}
	.top li {
		display: grid;
		grid-template-columns: minmax(8rem, 1fr) 2fr auto;
		gap: 0.75rem;
		align-items: center;
	}
	.bar {
		block-size: 0.6rem;
		background: var(--color-text-brand);
		border-radius: var(--radius-control);
	}
</style>
