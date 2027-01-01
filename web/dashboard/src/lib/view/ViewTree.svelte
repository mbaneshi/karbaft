<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { ViewNode as Node } from '$lib/api/views';
	import { onceRows, type ReadProvider } from './reads';
	import { VIEWS } from './registry';
	import { provideScreen } from './screenState.svelte';
	import ViewNode from './ViewNode.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { KIT } from '$lib/messages/kit';

	/**
	 * One renderer for a view tree (UI primitives stage 6b-1): the root draws
	 * no element; each node finds its renderer by type and takes its facts
	 * from `reads` at render time.
	 */
	let {
		root,
		reads,
		refusals,
		choices
	}: {
		root: Node;
		reads: ReadProvider;
		/** A screen that says a refusal in the refused part's own place, as it did before the screen said it once. */
		refusals?: 'in-place';
		/** What the person chooses for the whole screen, drawn by its route under the head. */
		choices?: Snippet;
	} = $props();
	const screen = provideScreen();
	// Said before anything is drawn: the part that releases the buttons may arrive after the head.
	// svelte-ignore state_referenced_locally
	screen.held = !!root.children?.some((c) => VIEWS[c.type]?.holds);
	$effect.pre(() => {
		screen.inPlace = refusals === 'in-place';
	});
	const shared = $derived(onceRows(reads));
	// The head stays; the line about hidden parts stands under it.
	const head = $derived(root.children?.[0]?.type === 'view-head' ? root.children[0] : undefined);
	const rest = $derived((root.children ?? []).filter((c) => c !== head));
</script>

{#if head}<ViewNode node={head} reads={shared} />{/if}{@render choices?.()}{#if screen.denied}<!-- The way to the neighbouring screens stays. -->{#each rest.filter((c) => c.type === 'view-tabs') as c (c.id)}<ViewNode node={c} reads={shared} />{/each}<EmptyState title={KIT.noAccess} text={KIT.noAccessText} icon="user" />{:else}{#if screen.refused.size}<p class="hidden-parts" role="status">{KIT.partsHidden}</p>{/if}{#each rest as c (c.id)}<ViewNode node={c} reads={shared} />{/each}{/if}

<style>
	.hidden-parts {
		color: var(--color-text-muted);
	}
</style>
