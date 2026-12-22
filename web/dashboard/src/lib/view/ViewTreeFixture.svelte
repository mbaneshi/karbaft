<script lang="ts">
	import type { ViewNode } from '$lib/api/views';
	import { galleryReads } from './galleryReads';
	import ViewTree from './ViewTree.svelte';

	/** A layout view's gallery drawing: its Definition fixture's node through `ViewTree` (Y4). */
	let { node }: { node: ViewNode } = $props();
</script>

<ViewTree root={{ id: '', type: 'view', children: [node] }} reads={galleryReads} />
