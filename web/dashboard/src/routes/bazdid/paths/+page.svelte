<script lang="ts">
	import { page } from '$app/state';
	import { pages, paths, type PageRow, type Paths, type Report } from '$lib/api/bazdid';
	import { StatCard } from '$lib/components/data';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import type { RankingData } from '$lib/components/patterns/ReportPanel.data';
	import { BAZDID } from '$lib/messages/bazdid';
	import { pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	/** Top entry pages → the most common flows → top exit pages. */
	const range = $derived(readRange(page.url.searchParams));
	const flows = new Loaded<Paths>();
	const ends = new Loaded<Report<PageRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void flows.run(() => paths(q));
		void ends.run(() => pages(q));
	});

	const byPage = (key: 'entries' | 'exits', label: string): RankingData | null =>
		ends.data && {
			shape: 'ranking',
			keyLabel: BAZDID.page,
			measures: [{ key, label }],
			rows: ends.data.rows.filter((p) => p[key] > 0).map((p) => ({ key: p.path, label: pathLabel(p.path), values: { [key]: p[key] } })),
			top: 5
		};
	const flowStep = ' ← ';
	const common = $derived({ caption: rangeText(range), emptyTitle: BAZDID.emptyTitle, emptyText: `${BAZDID.emptyPaths} ${BAZDID.emptyWhy}` });
</script>

{#if flows.data && flows.data.sessions > 0}
	<div class="totals">
		<StatCard label={BAZDID.sessionsTitle} value={flows.data.sessions} />
		<StatCard label={BAZDID.avgSession} value={flows.data.avg_session_seconds} format="duration" />
	</div>
{/if}

<ReportPanel title={BAZDID.entryPages} {...common} status={ends.status} error={ends.error} onretry={ends.retry} data={byPage('entries', BAZDID.entries)} />

<ReportPanel
	title={BAZDID.flows}
	{...common}
	note={BAZDID.flowsDesc}
	status={flows.status}
	error={flows.error}
	onretry={flows.retry}
	data={flows.data && {
		shape: 'ranking',
		chart: 'none',
		keyLabel: BAZDID.flow,
		measures: [{ key: 'sessions', label: BAZDID.sessions }],
		rows: flows.data.flows.map((f) => ({ key: f.steps.join('\n'), label: f.steps.map(pathLabel).join(flowStep), values: { sessions: f.sessions } }))
	}}
/>

<ReportPanel title={BAZDID.exitPages} {...common} status={ends.status} error={ends.error} onretry={ends.retry} data={byPage('exits', BAZDID.exits)} />

<style>
	.totals {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr));
		gap: var(--space-gap-stack);
	}
</style>
