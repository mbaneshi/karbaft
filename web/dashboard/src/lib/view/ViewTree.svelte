<script lang="ts">
	import type { ViewNode as Node } from '$lib/api/views';
	import { onceRows, type ReadProvider } from './reads';
	import { provideScreen } from './screenState.svelte';
	import ViewNode from './ViewNode.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * One renderer for a view tree (UI primitives stage 6b-1): the root draws
	 * no element; each node finds its renderer by type and takes its facts
	 * from `reads` at render time.
	 */
	let { root, reads }: { root: Node; reads: ReadProvider } = $props();
	const screen = provideScreen();
	const shared = $derived(onceRows(reads));
	// The head stays; the line about hidden parts stands under it.
	const head = $derived(root.children?.[0]?.type === 'view-head' ? root.children[0] : undefined);
	const rest = $derived((root.children ?? []).filter((c) => c !== head));
</script>

{#if head}<ViewNode node={head} reads={shared} />{/if}{#if screen.denied}<EmptyState title={KIT.noAccess} text={KIT.noAccessText} icon="user" />{:else}{#if screen.refused.size}<p class="hidden-parts" role="status">{KIT.partsHidden}</p>{/if}{#each rest as c (c.id)}<ViewNode node={c} reads={shared} />{/each}{/if}

<style>
	.hidden-parts {
		color: var(--color-text-muted);
	}
</style>
