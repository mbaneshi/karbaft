<script module lang="ts">
	import type { ReadAnswer as Answer } from './adapters';
	function wrap<T>(v: T | Promise<T>, f: (x: T) => Answer): Answer | Promise<Answer> {
		return v instanceof Promise ? v.then(f) : f(v);
	}

	const warned = new Set<string>();
	function warn(type: string) {
		if (warned.has(type)) return;
		warned.add(type);
		console.warn('view: unknown type', type);
	}
</script>

<script lang="ts">
	import type { ViewNode as Node } from '$lib/api/views';
	import { getContext } from 'svelte';
	import { NETWORK_ERROR } from '$lib/api';
	import type { ReadAnswer } from './adapters';
	import { OFF_TYPES, RouteOff, type Item, type ReadProvider } from './reads';
	import { VIEWS, type ViewRenderer } from './registry';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { KIT } from '$lib/messages/kit';
	import Self from './ViewNode.svelte';

	/** One node of a view tree: its renderer, its read's answer, its children (UI primitives stage 6b-1). */
	interface Props {
		node: Node;
		reads: ReadProvider;
		item?: Item;
	}

	let { node, reads, item }: Props = $props();

	const r: ViewRenderer | undefined = $derived(VIEWS[node.type]);

	$effect(() => {
		if (!r) warn(node.type);
	});

	/** Raised by «تلاش دوباره» to read again. */
	let tries = $state(0);

	/** The answer as the provider gives it: at once, or a promise (Y13). */
	const asked = $derived.by((): ReadAnswer | Promise<ReadAnswer> => {
		void tries;
		if (!r) return { state: 'none' };
		const b = node.bind;
		if (!b) return item ? { state: 'item', item } : { state: 'none' };
		if (r.container) return wrap(reads.items(b), (items) => ({ state: 'items', items }));
		if (r.takes === 'records') return wrap(reads.records(b), (source) => ({ state: 'records', source }));
		return wrap(reads.item(b), (it) => (it ? { state: 'item', item: it } : { state: 'pending' }));
	});

	let late = $state<ReadAnswer>({ state: 'pending' });

	$effect(() => {
		const a = asked;
		if (!(a instanceof Promise)) return;
		let live = true;
		late = { state: 'pending' };
		a.then(
			(v) => live && (late = v),
			(e: unknown) => live && (late = { state: 'error', message: e instanceof Error && e.message ? e.message : NETWORK_ERROR, off: e instanceof RouteOff })
		);
		return () => {
			live = false;
		};
	});

	const answer = $derived(asked instanceof Promise ? late : asked);
	const shown = $derived(r ? r.adapt(node, answer) : null);
	const kids = $derived(node.children ?? []);

	const offTypes = getContext<Set<string> | undefined>(OFF_TYPES);
	const off = $derived(answer.state === 'error' && !!answer.off);
	$effect(() => {
		const type = node.bind?.where?.type;
		if (off && typeof type === 'string') offTypes?.add(type);
	});
</script>

{#if r && answer.state === 'error' && off && !shown}
	<EmptyState title={String(node.props?.offText ?? answer.message)} icon="power" />
{:else if r && answer.state === 'error' && !shown}
	<!-- Records only: a container's and an item's reads may be kept by their provider. -->
	<ErrorPanel message={answer.message} onretry={r.takes === 'records' && !r.container ? () => void tries++ : undefined} />
{:else if r && answer.state === 'pending' && !shown}
	<div class="view-pending" aria-busy="true" role="status">
		<span class="kit-visually-hidden">{KIT.loading}</span>
		<Skeleton lines={3} />
	</div>
{:else if r && shown}
	{@const C = shown.actions || shown.emptyTitle ? (r.acting ?? r.component) : r.component}
	{#if r.container}
		<C {...shown}>
			{#if answer.state === 'items'}
				{#each answer.items as it, i (i)}
					{#each kids as c (c.id)}
						<Self node={c} {reads} item={it} />
					{/each}
				{/each}
			{:else}
				{#each kids as c (c.id)}
					<Self node={c} {reads} {item} />
				{/each}
			{/if}
		</C>
	{:else}
		<C {...shown} />
	{/if}
{/if}
