<script lang="ts">
	import { page } from '$app/state';
	import { SCREENS, type ScreenName } from '$lib/screens';
	import type { ViewNode } from '$lib/api/views';
	import { Loaded } from './load.svelte';
	import { readRange } from './range';
	import { REPORTS } from './reports';
	import Screen from './Screen.svelte';

	/** A report page that is its screen document alone: the document names the read, the address its range. */
	let { screen }: { screen: ScreenName } = $props();

	const bound = (n: ViewNode): string | undefined => n.bind?.from ?? n.children?.map(bound).find(Boolean);
	const report = $derived(REPORTS[bound(SCREENS[screen].root)!]);
	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<unknown>();
	$effect(() => {
		const now = range;
		const read = report.read;
		void r.run(() => read(now));
	});
</script>

<Screen {screen} read={r} parts={report.parts(r.data)} args={report.args(r.data, range)} />
