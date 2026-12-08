<script lang="ts">
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Skeleton from '../Skeleton.svelte';
	import BarChart from '../data/BarChart.svelte';
	import DataTable from '../data/DataTable.svelte';
	import DonutChart from '../data/DonutChart.svelte';
	import LineChart from '../data/LineChart.svelte';
	import StatCard from '../data/StatCard.svelte';
	import { KIT } from '$lib/messages/kit';
	import { chartRanks, isEmpty, rankingTable, viewsFor, type ReportData } from './ReportPanel.data';

	/**
	 * A report panel (FD-27 pattern): title, range caption, then the view the
	 * data's shape calls for (see `viewsFor`): a stat card for a scalar, a
	 * line chart for a series, a bar or donut chart plus a table for a
	 * ranking. Loading, error and empty states are part of the pattern, so
	 * every report says the same thing the same way.
	 */
	let {
		title,
		caption,
		data,
		status = 'ready',
		error = '',
		onretry,
		emptyTitle = KIT.emptyTitle,
		emptyText,
		note,
		level = 2
	}: {
		title: string;
		/** The range in words, e.g. «از ۱ آذر تا ۱۷ آذر». */
		caption?: string;
		data: ReportData | null;
		status?: 'loading' | 'ready' | 'error';
		error?: string;
		onretry?: () => void | Promise<void>;
		emptyTitle?: string;
		/** Why this report may be empty. */
		emptyText?: string;
		/** One line under the view, e.g. rows left out. */
		note?: string;
		/** Heading level of the title. */
		level?: 2 | 3;
	} = $props();

	const uid = $props.id();
	const views = $derived(data ? viewsFor(data) : []);
	const empty = $derived(!data || isEmpty(data));
	const table = $derived(data?.shape === 'ranking' ? rankingTable(data) : null);
</script>

<section class="report" aria-labelledby="{uid}-title" aria-busy={status === 'loading'} data-views={views.join(' ')}>
	<header>
		<svelte:element this={`h${level}`} id="{uid}-title" class="title">{title}</svelte:element>
		{#if caption}<p class="caption">{caption}</p>{/if}
	</header>

	{#if status === 'loading'}
		<p class="kit-visually-hidden">{KIT.loading}</p>
		<Skeleton lines={4} />
	{:else if status === 'error'}
		<ErrorPanel message={error} {onretry} />
	{:else if !data || empty}
		<EmptyState title={emptyTitle} text={emptyText} />
	{:else if data.shape === 'scalar'}
		<StatCard
			label={data.label}
			value={data.value}
			previous={data.previous ?? null}
			format={data.format}
			better={data.better}
			series={data.series}
		/>
	{:else if data.shape === 'series'}
		<LineChart title={data.label ?? title} series={data.series} format={data.format} area={data.series.length === 1} />
	{:else}
		{@const m = data.measures[0]}
		{#if views.includes('bar-chart')}
			<BarChart title={m?.label ?? title} data={chartRanks(data)} format={m?.format} />
		{:else if views.includes('donut-chart')}
			<DonutChart title={m?.label ?? title} data={chartRanks(data)} format={m?.format} />
		{/if}
		{#if table}
			{#key table}
				<DataTable label={title} columns={table.columns} load={table.load} pageSize={10} />
			{/key}
		{/if}
	{/if}
	{#if note && status === 'ready' && !empty}<p class="note">{note}</p>{/if}
</section>

<style>
	.report {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.25rem 1rem;
	}
	.title {
		margin: 0;
		font-size: var(--kit-font-size-lg);
	}
	.caption,
	.note {
		margin: 0;
		font-size: var(--kit-font-size-sm);
		color: var(--kit-color-text-muted);
	}
</style>
