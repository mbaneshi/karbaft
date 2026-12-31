<script lang="ts">
	import type { ViewNode as Node } from '$lib/api/views';
	import type { ReadProvider } from './reads';
	import { provideScreen } from './screenState.svelte';
	import ViewNode from './ViewNode.svelte';

	/**
	 * One renderer for a view tree (UI primitives stage 6b-1): the root draws
	 * no element; each node finds its renderer by type and takes its facts
	 * from `reads` at render time.
	 */
	let { root, reads }: { root: Node; reads: ReadProvider } = $props();
	provideScreen();
</script>

{#each root.children ?? [] as c (c.id)}
	<ViewNode node={c} {reads} />
{/each}
