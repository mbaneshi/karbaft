<script lang="ts">
	import { page } from '$app/state';
	import { sources, type Report, type SourceKind, type SourceRow } from '$lib/api/bazdid';
	import { BAZDID } from '$lib/messages/bazdid';
	import { moreNote, pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';
	import Screen from '../Screen.svelte';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<SourceRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => sources(q));
	});

	const measures = [
		{ key: 'views', label: BAZDID.views },
		{ key: 'visitors', label: BAZDID.visitors }
	];

	/**
	 * The answer as the parts the screen document names. The totals per kind are
	 * summed over the rows returned, at most 200: a known fault, kept until it is
	 * repaired on its own.
	 */
	function parts(d: Report<SourceRow> | null) {
		if (!d) return { kinds: null, rows: null };
		const m = new Map<SourceKind, { views: number; visitors: number }>();
		for (const s of d.rows) {
			const k = m.get(s.kind) ?? { views: 0, visitors: 0 };
			m.set(s.kind, { views: k.views + s.views, visitors: k.visitors + s.visitors });
		}
		return {
			kinds: { shape: 'ranking', chart: 'donut', keyLabel: BAZDID.kind, measures, rows: [...m].map(([key, v]) => ({ key, label: BAZDID.sourceKind[key], values: v })) },
			rows: {
				shape: 'ranking',
				keyLabel: BAZDID.source,
				dimensions: [{ key: 'kind', label: BAZDID.kind }],
				measures,
				rows: d.rows.map((s) => ({
					key: `${s.kind}|${s.host}`,
					label: s.host ? pathLabel(s.host) : BAZDID.direct,
					values: { views: s.views, visitors: s.visitors },
					text: { kind: BAZDID.sourceKind[s.kind] }
				}))
			},
			more: d.more
		};
	}

</script>

<Screen
	screen="bazdid-sources"
	asked={{ 'bazdid.sources': { read: r, parts: parts(r.data) } }}
	args={{ kindsCaption: rangeText(range), hostsCaption: rangeText(range), hostsNote: moreNote(r.data?.more) }}
/>
