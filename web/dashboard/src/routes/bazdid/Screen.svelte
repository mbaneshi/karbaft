<script lang="ts">
	import { draws, fill, SCREENS, type ScreenName } from '$lib/screens';
	import { READ } from '$lib/view/reads';
	import ScreenFrame from '$lib/view/ScreenFrame.svelte';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import type { Loaded } from './load.svelte';

	/** A visit page from its screen document: the read's state, the parts its panels name, the filled words. */
	let { screen, read, parts, args }: { screen: ScreenName; read: Loaded<unknown>; parts: object; args: Record<string, unknown> } = $props();

	const item = $derived({ ...parts, [READ]: { status: read.status, error: read.error, retry: read.retry } });
	const doc = $derived(fill(SCREENS[screen], args));
</script>

<ScreenRefused {screen} ok={draws(SCREENS[screen])}>
	<ScreenFrame root={doc} status={read.status} {item} error={read.error} onretry={read.retry} />
</ScreenRefused>
