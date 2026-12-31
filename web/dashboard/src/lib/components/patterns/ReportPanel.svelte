<script lang="ts">
	import EmptyState from '../EmptyState.svelte';
	import ErrorPanel from '../ErrorPanel.svelte';
	import Skeleton from '../Skeleton.svelte';
	import BarChart from '../data/BarChart.svelte';
	import DataTable from '../data/DataTable.svelte';
	import DonutChart from '../data/DonutChart.svelte';
	import LineChart from '../data/LineChart.svelte';
	import PlainTable from '../data/PlainTable.svelte';
	import StatCard from '../data/StatCard.svelte';
	import { KIT } from '$lib/messages/kit';
	import { chartRanks, isEmpty, rankingTable, viewsFor, type ReportData } from './ReportPanel.data';

	/**
	 * A report panel (FD-27 pattern): title, range caption, then the view the
	 * data's shape calls for (see `viewsFor`): a stat card for a scalar, a
	 * line chart for a series, a bar or donut chart plus a table for a
	 * ranking, a plain table for rows with an order of their own. Loading, error and empty states are part of the pattern, so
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
		emptyIcon,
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
		/** The empty state's icon (default: the kit's empty box). */
		emptyIcon?: string;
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
	{:else if data?.shape === 'table' && empty}
		<!-- A few rows' place: one line, not a box. -->
		<p class="note">{emptyTitle}</p>
		{#if emptyText}<p class="note">{emptyText}</p>{/if}
	{:else if !data || empty}
		<EmptyState title={emptyTitle} text={emptyText} icon={emptyIcon} />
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
	{:else if data.shape === 'table'}
		<PlainTable label={title} keyLabel={data.keyLabel} measures={data.measures} dimensions={data.dimensions} rows={data.rows} />
	{:else}
		{@const m = data.measures[0]}
		{@const donut = views.includes('donut-chart')}
		<div class="body" class:pair={donut && !!table}>
			{#if views.includes('bar-chart')}
				<BarChart title={m?.label ?? title} data={chartRanks(data)} format={m?.format} />
			{:else if donut}
				<div class="donut"><DonutChart title={m?.label ?? title} data={chartRanks(data)} format={m?.format} /></div>
			{/if}
			{#if table}
				{#key table}
					<div class="table"><DataTable label={title} columns={table.columns} load={table.load} pageSize={10} /></div>
				{/key}
			{/if}
		</div>
	{/if}
	{#if note && status === 'ready' && !empty}<p class="note">{note}</p>{/if}
</section>

<style>
	.report {
		container-type: inline-size;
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
		font-size: var(--font-size-lg);
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
		min-inline-size: 0;
	}
	.table {
		min-inline-size: 0;
	}
	/*
	 * A donut and its table sit side by side when the table still gets its
	 * full-table width (the data table turns into cards under 40rem): the
	 * donut with its shares in a narrow column, the numbers beside it.
	 */
	@container (min-width: 58rem) {
		.body.pair {
			display: grid;
			grid-template-columns: 16rem minmax(0, 1fr);
			column-gap: 2rem;
			align-items: start;
		}
	}
	.caption,
	.note {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
