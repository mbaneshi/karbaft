<script lang="ts">
	import { page } from '$app/state';
	import { clicks, type ClickRow, type Report } from '$lib/api/bazdid';
	import { BAZDID } from '$lib/messages/bazdid';
	import { moreNote, pathLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';
	import Screen from '../Screen.svelte';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<ClickRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => clicks(q));
	});

	const rows = $derived(r.data && {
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
	});
</script>

<Screen screen="bazdid-clicks" read={r} parts={{ rows }} args={{ caption: rangeText(range), note: moreNote(r.data?.more), emptyText: `${BAZDID.emptyClicks} ${BAZDID.emptyWhy}` }} />
