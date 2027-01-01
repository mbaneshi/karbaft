<script lang="ts">
	import { page } from '$app/state';
	import { overview, type Overview } from '$lib/api/bazdid';
	import { fill, draws, SCREENS } from '$lib/screens';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import { bazdidItem } from '$lib/view/reads';
	import ScreenFrame from '$lib/view/ScreenFrame.svelte';
	import { Loaded } from './load.svelte';
	import { query, rangeText, readRange } from './range';

	/** Overview: visitors, views, average visible time, bounce, the daily trend; previous period on request. */
	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Overview>();

	$effect(() => {
		const q = query(range, { compare: range.compare });
		void r.run(() => overview(q));
	});

	const o = $derived(r.data);
	const empty = $derived(!!o && o.totals.views === 0 && o.totals.visitors === 0);
	/** The screen document draws the page, its states included; the route keeps the read and the range. */
	const filled = $derived(fill(SCREENS['bazdid-overview'], { range: rangeText(range) }));
	// The tabs and the note are the area's frame: the layout draws them.
	const doc = $derived({ ...filled, children: filled.children!.filter((n) => !['view-tabs', 'view-range', 'view-footnote'].includes(n.type)) });
</script>

<ScreenRefused screen="bazdid-overview" ok={draws(SCREENS['bazdid-overview'])}>
	<ScreenFrame
		root={doc}
		states={SCREENS['bazdid-overview'].states}
		status={r.status}
		read={empty ? 'nothing-here' : 'data'}
		item={o ? bazdidItem(range.compare ? o : { ...o, previous: null }) : undefined}
		error={r.error}
		onretry={r.retry}
	/>
</ScreenRefused>
