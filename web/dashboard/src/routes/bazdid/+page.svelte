<script lang="ts">
	import { page } from '$app/state';
	import { overview, type Overview } from '$lib/api/bazdid';
	import { EmptyState, ErrorPanel, Skeleton } from '$lib/components';
	import { StatCard } from '$lib/components/data';
	import { axisLabel } from '$lib/components/data/format';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { KIT } from '$lib/messages/kit';
	import { BAZDID } from '$lib/messages/bazdid';
	import { fill, frameErrors, SCREENS, useTree } from '$lib/screens';
	import { bazdidItem, givenReads } from '$lib/view/reads';
	import ScreenFrame from '$lib/view/ScreenFrame.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { Loaded } from './load.svelte';
	import { query, rangeText, readRange } from './range';

	/** Overview: visitors, views, average visible time, bounce, the daily trend; previous period on request. */
	const uid = $props.id();
	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Overview>();

	$effect(() => {
		const q = query(range, { compare: range.compare });
		void r.run(() => overview(q));
	});

	const o = $derived(r.data);
	const prev = (k: keyof Overview['totals']) => (range.compare && o?.previous ? o.previous[k] : null);
	const empty = $derived(!!o && o.totals.views === 0 && o.totals.visitors === 0);
	/** The trend's first and last day, under the stat cards' trend strips. */
	const ends = $derived<[string, string] | undefined>(
		o && o.trend.length > 1 ? [axisLabel(o.trend[0].day), axisLabel(o.trend[o.trend.length - 1].day)] : undefined
	);

	/**
	 * The overview from its screen document (UI primitives stage 6b-2), behind
	 * a switch that is off: once the read has answered with data, the document
	 * draws the totals and the trend from that answer through `ViewTree`. The
	 * route keeps the read, the range and the waiting, failed and empty states.
	 */
	const tree = useTree('bazdid-overview');
	// The previous period shows only when the address asks to compare, as on the cards below.
	const reads = $derived(o && !empty ? givenReads({ item: bazdidItem(range.compare ? o : { ...o, previous: null }) }) : null);
	const filled = $derived(fill(SCREENS['bazdid-overview'], { range: rangeText(range) }));
	// The tabs and the note are the area's frame: the layout draws them.
	const doc = $derived({ ...filled, children: filled.children!.filter((n) => n.type !== 'view-tabs' && n.type !== 'view-footnote') });
	// Trial: a document of the new form draws waiting, failed and empty through the tree too.
	const framed = tree && !frameErrors(SCREENS['bazdid-overview']).length;
</script>

{#if tree && framed}
	<ScreenFrame
		root={doc}
		states={SCREENS['bazdid-overview'].states}
		status={r.status}
		read={empty ? 'nothing-here' : 'data'}
		item={o ? bazdidItem(range.compare ? o : { ...o, previous: null }) : undefined}
		error={r.error}
		onretry={r.retry}
	/>
{:else if tree && r.status === 'ready' && reads}
	<ViewTree root={doc} {reads} />
{:else}
<section aria-labelledby="{uid}-label" aria-busy={r.status === 'loading'}>
	<h2 id="{uid}-label" class="kit-visually-hidden">{BAZDID.section.overview}</h2>
	{#if r.status === 'loading'}
		<p class="kit-visually-hidden">{KIT.loading}</p>
		<Skeleton lines={3} />
	{:else if r.status === 'error'}
		<ErrorPanel message={r.error} onretry={r.retry} />
	{:else if o && empty}
		<EmptyState title={BAZDID.emptyTitle} text={BAZDID.emptyWhy} />
	{:else if o}
		<div class="totals" data-testid="totals">
			<StatCard label={BAZDID.visitorsTitle} value={o.totals.visitors} previous={prev('visitors')} series={o.trend.map((d) => d.visitors)} {ends} />
			<StatCard label={BAZDID.views} value={o.totals.views} previous={prev('views')} series={o.trend.map((d) => d.views)} {ends} />
			<StatCard label={BAZDID.avgTime} value={o.totals.avg_seconds} previous={prev('avg_seconds')} format="duration" />
			<StatCard label={BAZDID.bounce} value={o.totals.bounce_rate} previous={prev('bounce_rate')} format="percent" better="down" />
		</div>
	{/if}
</section>

{#if !empty}
	<ReportPanel
		title={BAZDID.trend}
		caption={rangeText(range)}
		status={r.status}
		error={r.error}
		onretry={r.retry}
		emptyTitle={BAZDID.emptyTitle}
		emptyText={BAZDID.emptyWhy}
		data={o && {
			shape: 'series',
			label: BAZDID.trendDesc,
			series: [
				{ id: 'visitors', label: BAZDID.visitors, points: o.trend.map((d) => ({ x: d.day, y: d.visitors })) },
				{ id: 'views', label: BAZDID.views, points: o.trend.map((d) => ({ x: d.day, y: d.views })) }
			]
		}}
	/>
{/if}
{/if}

<style>
	.totals {
		display: grid;
		/* two per row on a phone, four on a wide screen */
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
		gap: var(--space-gap-stack);
	}
</style>
