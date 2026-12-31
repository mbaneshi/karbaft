<script lang="ts" module>
	import type { Loaded } from './load.svelte';

	/** One read of a visit page: its state, and the parts the document's views name. */
	export interface Asked {
		read: Loaded<unknown>;
		parts: object;
	}
</script>

<script lang="ts">
	import { draws, fill, SCREENS, type ScreenName } from '$lib/screens';
	import { READ, type ReadProvider } from '$lib/view/reads';
	import ScreenRefused from '$lib/view/ScreenRefused.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	/**
	 * A visit page from its screen document: each view gets the read its `bind`
	 * names, with that read's own waiting and failure, and the filled words.
	 */
	let { screen, asked, args }: { screen: ScreenName; asked: Record<string, Asked>; args: Record<string, unknown> } = $props();

	const reads: ReadProvider = {
		item: ({ from }) => {
			const { read, parts } = asked[from];
			return { ...parts, [READ]: { status: read.status, error: read.error, retry: read.retry } };
		},
		records: () => {
			throw new Error('a visit page lists no records');
		},
		items: () => []
	};
	const doc = $derived(fill(SCREENS[screen], args));
</script>

<ScreenRefused {screen} ok={draws(SCREENS[screen])}>
	<ViewTree root={doc} {reads} />
</ScreenRefused>
