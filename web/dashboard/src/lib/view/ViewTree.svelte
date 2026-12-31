<script lang="ts">
	import { setContext } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import type { ViewNode as Node } from '$lib/api/views';
	import { OFF_TYPES, type ReadProvider } from './reads';
	import ViewNode from './ViewNode.svelte';

	/**
	 * One renderer for a view tree (UI primitives stage 6b-1): the root draws
	 * no element; each node finds its renderer by type and takes its facts
	 * from `reads` at render time.
	 */
	let { root, reads }: { root: Node; reads: ReadProvider } = $props();

	setContext(OFF_TYPES, new SvelteSet<string>());
</script>

{#each root.children ?? [] as c (c.id)}
	<ViewNode node={c} {reads} />
{/each}
