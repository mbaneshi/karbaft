<script lang="ts">
	import { page } from '$app/state';
	import { overview, type Overview } from '$lib/api/bazdid';
	import { fill, draws, SCREENS } from '$lib/screens';
	import { reloadedFor } from '$lib/view/refused';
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
	// No hand-written page is left: a document that is refused is said so, never half drawn.
	const refused = !draws(SCREENS['bazdid-overview']);
	if (!refused) reloadedFor('bazdid-overview').clear();
	/** The screen document draws the page, its states included; the route keeps the read and the range. */
	const doc = $derived(fill(SCREENS['bazdid-overview'], { range: rangeText(range) }));
</script>

{#if refused}
	<ScreenRefused screen="bazdid-overview" />
{:else}
	<svelte:boundary>
		<ScreenFrame
			root={doc}
			states={SCREENS['bazdid-overview'].states}
			status={r.status}
			read={empty ? 'nothing-here' : 'data'}
			item={o ? bazdidItem(range.compare ? o : { ...o, previous: null }) : undefined}
			error={r.error}
			onretry={r.retry}
		/>
		{#snippet failed()}<ScreenRefused screen="bazdid-overview" />{/snippet}
	</svelte:boundary>
{/if}
