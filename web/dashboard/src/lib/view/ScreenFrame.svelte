<script lang="ts">
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { KIT } from '$lib/messages/kit';
	import type { ScreenStates } from '$lib/screens';
	import type { ViewNode } from '$lib/api/views';
	import { givenReads, type Item } from './reads';
	import ViewTree from './ViewTree.svelte';

	/**
	 * A screen's tree with the whole screen's states (a trial). Waiting, failed
	 * and empty: a container draws one of them for all it holds; a report panel
	 * draws its own waiting and failed under its title, and is left out when the
	 * screen is empty. One container per screen for now (one label id).
	 */
	let {
		root,
		states,
		status,
		item,
		error = '',
		onretry
	}: {
		root: ViewNode;
		states: ScreenStates;
		status: 'loading' | 'ready' | 'error';
		item?: Item;
		error?: string;
		onretry?: () => void | Promise<void>;
	} = $props();

	const uid = $props.id();
	const empty = $derived(!!item && !!states.emptyWhenZero?.every((f) => item[f] === 0));
	const word = (n: ViewNode, k: string) => n.props?.[k] as string | undefined;
</script>

{#if status === 'ready' && item && !empty}
	<ViewTree {root} reads={givenReads({ item })} />
{:else}
	{#each root.children ?? [] as n (n.id)}
		{#if n.type !== 'report-panel'}
			<section aria-labelledby="{uid}-label" aria-busy={status === 'loading'}>
				<h2 id="{uid}-label" class="kit-visually-hidden">{word(n, 'label')}</h2>
				{#if status === 'loading'}
					<p class="kit-visually-hidden">{KIT.loading}</p>
					<Skeleton lines={3} />
				{:else if status === 'error'}
					<ErrorPanel message={error} {onretry} />
				{:else}
					<EmptyState title={states.emptyTitle} text={states.emptyText} />
				{/if}
			</section>{' '}
		{:else if !empty}
			<ReportPanel title={word(n, 'title') ?? ''} caption={word(n, 'caption')} data={null} status={status === 'error' ? 'error' : 'loading'} {error} {onretry} />
		{/if}
	{/each}
{/if}
