<script lang="ts">
	import { page } from '$app/state';
	import { sources, type Report, type SourceKind, type SourceRow } from '$lib/api/bazdid';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { BAZDID } from '$lib/messages/bazdid';
	import { moreNote, pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<SourceRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => sources(q));
	});

	/** Views and visitors per kind of source, summed over the rows returned. */
	const kinds = $derived.by(() => {
		const m = new Map<SourceKind, { views: number; visitors: number }>();
		for (const s of r.data?.rows ?? []) {
			const k = m.get(s.kind) ?? { views: 0, visitors: 0 };
			m.set(s.kind, { views: k.views + s.views, visitors: k.visitors + s.visitors });
		}
		return [...m].map(([key, v]) => ({ key, label: BAZDID.sourceKind[key], values: v }));
	});
	const common = $derived({
		caption: rangeText(range),
		status: r.status,
		error: r.error,
		onretry: r.retry,
		emptyTitle: BAZDID.emptyTitle,
		emptyText: BAZDID.emptyWhy
	});
</script>

<ReportPanel
	title={BAZDID.sourceKinds}
	{...common}
	data={r.data && {
		shape: 'ranking',
		chart: 'donut',
		keyLabel: BAZDID.kind,
		measures: [
			{ key: 'views', label: BAZDID.views },
			{ key: 'visitors', label: BAZDID.visitors }
		],
		rows: kinds
	}}
/>

<ReportPanel
	title={BAZDID.sourceHosts}
	{...common}
	note={moreNote(r.data?.more)}
	data={r.data && {
		shape: 'ranking',
		keyLabel: BAZDID.source,
		dimensions: [{ key: 'kind', label: BAZDID.kind }],
		measures: [
			{ key: 'views', label: BAZDID.views },
			{ key: 'visitors', label: BAZDID.visitors }
		],
		rows: r.data.rows.map((s) => ({
			key: `${s.kind}|${s.host}`,
			label: s.host ? pathLabel(s.host) : BAZDID.direct,
			values: { views: s.views, visitors: s.visitors },
			text: { kind: BAZDID.sourceKind[s.kind] }
		}))
	}}
/>
