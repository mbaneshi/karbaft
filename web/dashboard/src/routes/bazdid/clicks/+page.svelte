<script lang="ts">
	import { page } from '$app/state';
	import { clicks, type ClickRow, type Report } from '$lib/api/bazdid';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { BAZDID } from '$lib/messages/bazdid';
	import { moreNote, pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<ClickRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => clicks(q));
	});
</script>

<ReportPanel
	title={BAZDID.clickList}
	caption={rangeText(range)}
	status={r.status}
	error={r.error}
	onretry={r.retry}
	emptyTitle={BAZDID.emptyTitle}
	emptyText={`${BAZDID.emptyClicks} ${BAZDID.emptyWhy}`}
	note={moreNote(r.data?.more)}
	data={r.data && {
		shape: 'ranking',
		keyLabel: BAZDID.target,
		dimensions: [
			{ key: 'kind', label: BAZDID.kind },
			{ key: 'path', label: BAZDID.page }
		],
		measures: [{ key: 'clicks', label: BAZDID.clicks }],
		rows: r.data.rows.map((c) => ({
			key: `${c.kind}|${c.path}|${c.target}`,
			label: c.kind === 'link' ? pathLabel(c.target) : c.target,
			values: { clicks: c.clicks },
			text: { kind: BAZDID.clickKind[c.kind], path: pathLabel(c.path) }
		}))
	}}
/>
