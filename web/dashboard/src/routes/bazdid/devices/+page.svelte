<script lang="ts">
	import { page } from '$app/state';
	import { devices, type Count, type Devices } from '$lib/api/bazdid';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import type { RankingData } from '$lib/components/patterns/ReportPanel.data';
	import { BAZDID } from '$lib/messages/bazdid';
	import { browserLabel, deviceLabel, osLabel, screenLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Devices>();
	$effect(() => {
		const q = query(range);
		void r.run(() => devices(q));
	});

	const ranking = (rows: Count[], keyLabel: string, label: (k: string) => string, chart: 'bar' | 'donut' = 'bar'): RankingData => ({
		shape: 'ranking',
		chart,
		keyLabel,
		measures: [
			{ key: 'views', label: BAZDID.views },
			{ key: 'visitors', label: BAZDID.visitors }
		],
		rows: rows.map((c) => ({ key: c.key, label: label(c.key), values: { views: c.views, visitors: c.visitors } }))
	});

	const panels = $derived(
		r.data
			? [
					{ title: BAZDID.deviceClasses, data: ranking(r.data.classes, BAZDID.deviceClasses, deviceLabel, 'donut') },
					{ title: BAZDID.os, data: ranking(r.data.os, BAZDID.os, osLabel) },
					{ title: BAZDID.browsers, data: ranking(r.data.browsers, BAZDID.browsers, browserLabel) },
					{ title: BAZDID.screens, data: ranking(r.data.screens, BAZDID.screens, screenLabel) }
				]
			: [BAZDID.deviceClasses, BAZDID.os, BAZDID.browsers, BAZDID.screens].map((title) => ({ title, data: null }))
	);
</script>

<div class="grid">
	{#each panels as p (p.title)}
		<ReportPanel
			title={p.title}
			caption={rangeText(range)}
			data={p.data}
			status={r.status}
			error={r.error}
			onretry={r.retry}
			emptyTitle={BAZDID.emptyTitle}
			emptyText={BAZDID.emptyWhy}
		/>
	{/each}
</div>

<style>
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		gap: calc(var(--space-gap-stack) * 2);
	}
</style>
