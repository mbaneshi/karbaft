<script lang="ts">
	import { page } from '$app/state';
	import { pages, type PageRow, type Report } from '$lib/api/bazdid';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { BAZDID } from '$lib/messages/bazdid';
	import { pathLabel, moreNote } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<PageRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => pages(q));
	});
</script>

<ReportPanel
	title={BAZDID.topPages}
	caption={rangeText(range)}
	status={r.status}
	error={r.error}
	onretry={r.retry}
	emptyTitle={BAZDID.emptyTitle}
	emptyText={BAZDID.emptyWhy}
	note={moreNote(r.data?.more)}
	data={r.data && {
		shape: 'ranking',
		keyLabel: BAZDID.page,
		measures: [
			{ key: 'views', label: BAZDID.views },
			{ key: 'visitors', label: BAZDID.visitors },
			{ key: 'avg_seconds', label: BAZDID.avgTime, format: 'duration' },
			{ key: 'entries', label: BAZDID.entries },
			{ key: 'exits', label: BAZDID.exits }
		],
		rows: r.data.rows.map((p) => ({
			key: p.path,
			label: pathLabel(p.path),
			values: { views: p.views, visitors: p.visitors, avg_seconds: p.avg_seconds, entries: p.entries, exits: p.exits }
		}))
	}}
/>
