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

	/** A report page that is its screen document alone: the document names the read, the address its range. */
	let { screen }: { screen: ScreenName } = $props();

	const bound = (n: ViewNode): string | undefined => n.bind?.from ?? n.children?.map(bound).find(Boolean);
	const document_ = $derived(SCREENS[screen]);
	const report = $derived(REPORTS[bound(document_.root)!]);
	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<unknown>();
	let hidden = $state(typeof document !== 'undefined' && document.visibilityState === 'hidden');

	$effect(() => {
		const onVisibility = () => (hidden = document.visibilityState === 'hidden');
		document.addEventListener('visibilitychange', onVisibility);
		return () => document.removeEventListener('visibilitychange', onVisibility);
	});

	$effect(() => {
		const read = report.read;
		if (!document_.follow) {
			const now = range;
			void r.run(() => read(now));
			return;
		}
		if (hidden) return;
		const now = range;
		// The first answer is always asked; after it, not under an open confirmation (also on returning to the tab).
		const ask = () => (document.querySelector(CONFIRMING) && untrack(() => r.data) !== null) || void r.run(() => read(now), true);
		ask();
		const t = setInterval(ask, POLL_MS);
		return () => clearInterval(t);
	});
</script>

<Screen {screen} read={r} parts={report.parts(r.data)} args={report.args(r.data, range, !hidden)} />
