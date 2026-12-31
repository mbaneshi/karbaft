<script lang="ts">
	import { page } from '$app/state';
	import { pages, type PageRow, type Report } from '$lib/api/bazdid';
	import { BAZDID } from '$lib/messages/bazdid';
	import { pathLabel, moreNote } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';
	import Screen from '../Screen.svelte';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<PageRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => pages(q));
	});

	const rows = $derived(r.data && {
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
	});
</script>

<Screen screen="bazdid-pages" read={r} parts={{ rows }} args={{ caption: rangeText(range), note: moreNote(r.data?.more) }} />
