<script lang="ts" module>
	/** How often a followed screen (`follow`) is asked again. The same after a failure: never faster. */
	export const POLL_MS = 15_000;
	/** A confirmation somebody has open: the screen under it does not change meanwhile. */
	const CONFIRMING = '[role="alertdialog"], dialog[open]';
</script>

<script lang="ts">
	import { page } from '$app/state';
	import { untrack } from 'svelte';
	import type { ViewNode } from '$lib/api/views';
	import { SCREENS, type ScreenName } from '$lib/screens';
	import { Loaded } from './load.svelte';
	import { readRange } from './range';
	import { REPORTS } from './reports';
	import Screen from './Screen.svelte';

	/** A report page that is its screen document alone: the document names its reads, the address their range. */
	let { screen }: { screen: ScreenName } = $props();

	const bound = (n: ViewNode): string[] => [...(n.bind ? [n.bind.from] : []), ...(n.children ?? []).flatMap(bound)];
	const document_ = $derived(SCREENS[screen]);
	const names = $derived([...new Set(bound(document_.root))]);
	const range = $derived(readRange(page.url.searchParams));
	const loaded = $derived(names.map((name) => ({ name, report: REPORTS[name], read: new Loaded<unknown>() })));
	let hidden = $state(typeof document !== 'undefined' && document.visibilityState === 'hidden');

	$effect(() => {
		const onVisibility = () => (hidden = document.visibilityState === 'hidden');
		document.addEventListener('visibilitychange', onVisibility);
		return () => document.removeEventListener('visibilitychange', onVisibility);
	});

	$effect(() => {
		const all = loaded;
		if (!document_.follow) {
			const now = range;
			for (const { report, read } of all) void read.run(() => report.read(now));
			return;
		}
		if (hidden) return;
		const now = range;
		// The first answer is always asked; after it, not under an open confirmation (also on returning to the tab).
		const ask = () => {
			const confirming = document.querySelector(CONFIRMING);
			for (const { report, read } of all) if (!confirming || untrack(() => read.data) === null) void read.run(() => report.read(now), true);
		};
		ask();
		const t = setInterval(ask, POLL_MS);
		return () => clearInterval(t);
	});

	const asked = $derived(Object.fromEntries(loaded.map(({ name, report, read }) => [name, { read, parts: report.parts(read.data) }])));
	/** The words of all its reads, those the document declares. */
	const args = $derived(
		Object.fromEntries(loaded.flatMap(({ report, read }) => Object.entries(report.args(read.data, range, !hidden))).filter(([name]) => Object.hasOwn(document_.arguments, name)))
	);
</script>

<Screen {screen} {asked} {args} />
