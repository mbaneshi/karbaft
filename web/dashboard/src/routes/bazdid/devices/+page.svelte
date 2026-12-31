<script lang="ts">
	import { page } from '$app/state';
	import { devices, type Count, type Devices } from '$lib/api/bazdid';
	import type { RankingData } from '$lib/components/patterns/ReportPanel.data';
	import { BAZDID } from '$lib/messages/bazdid';
	import { browserLabel, deviceLabel, osLabel, screenLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';
	import Screen from '../Screen.svelte';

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

	const parts = $derived(
		r.data && {
			classes: ranking(r.data.classes, BAZDID.deviceClasses, deviceLabel, 'donut'),
			os: ranking(r.data.os, BAZDID.os, osLabel),
			browsers: ranking(r.data.browsers, BAZDID.browsers, browserLabel),
			screens: ranking(r.data.screens, BAZDID.screens, screenLabel)
		}
	);
	const caption = $derived(rangeText(range));
</script>

<Screen
	screen="bazdid-devices"
	read={r}
	parts={parts ?? { classes: null, os: null, browsers: null, screens: null }}
	args={{ classesCaption: caption, osCaption: caption, browsersCaption: caption, screensCaption: caption }}
/>
