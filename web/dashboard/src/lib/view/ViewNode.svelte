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
	import { NETWORK_ERROR } from '$lib/api';
	import type { ReadAnswer } from './adapters';
	import { type Item, type ReadProvider } from './reads';
	import { VIEWS, type ViewRenderer } from './registry';
	import LazyView from './LazyView.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { KIT } from '$lib/messages/kit';
	import Self from './ViewNode.svelte';
	import { isForbidden, isOff, useScreen } from './screenState.svelte';

	/** One node of a view tree: its renderer, its read's answer, its children (UI primitives stage 6b-1). */
	interface Props {
		node: Node;
		reads: ReadProvider;
		item?: Item;
	}

	let { node, reads, item }: Props = $props();
	const screen = useScreen();

	const r: ViewRenderer | undefined = $derived(VIEWS[node.type]);

	$effect(() => {
		if (!r) warn(node.type);
	});

	/** Raised by «تلاش دوباره» to read again. */
	const asks = $derived(JSON.stringify(node.bind));

	/** The answer as the provider gives it: at once, or a promise (Y13). */
	const asked = $derived.by((): ReadAnswer | Promise<ReadAnswer> => {
		screen.again.get(asks);
		if (!r) return { state: 'none' };
		const b = node.bind;
		if (!b) return item ? { state: 'item', item } : { state: 'none' };
		if (r.takes === 'records') return wrap(reads.records(b), (source) => ({ state: 'records', source }));
		if (r.container) return wrap(reads.items(b), (items) => ({ state: 'items', items }));
		return wrap(reads.item(b), (it) => (it ? { state: 'item', item: it } : { state: 'pending' }));
	});

	let late = $state<ReadAnswer>({ state: 'pending' });
	/** The route said «no right»: this part is not drawn, and the screen says so. A head never goes. */
	let forbidden = $state(false);

	$effect(() => {
		const a = asked;
		if (!(a instanceof Promise)) return;
		let live = true;
		late = { state: 'pending' };
		forbidden = false;
		// A head is not one of the parts: it stays and says its own words.
		const part = !!node.bind && node.type !== 'view-head';
		if (part) screen.reading.add(node.id);
		/** The refusal itself, at the read or at a list's page. */
		const refuse = (e: unknown) => {
			if (!live || screen.inPlace || !isForbidden(e)) return;
			forbidden = true;
			if (part) screen.refused.add(node.id);
		};
		const watched = (v: ReadAnswer): ReadAnswer => {
			if (v.state !== 'records') return v;
			const { source } = v;
			const load = (...args: Parameters<typeof source.load>) =>
				source.load(...args).catch((e: unknown) => {
					refuse(e);
					throw e;
				});
			return { ...v, source: { ...source, load } };
		};
		a.then(
			(v) => {
				if (!live) return;
				screen.refused.delete(node.id);
				late = watched(v);
			},
			(e: unknown) => {
				if (!live) return;
				screen.refused.delete(node.id);
				refuse(e);
				const off = !!(e as { off?: boolean }).off || isOff(e);
				if (off) screen.off = true;
				late = { state: 'error', message: e instanceof Error && e.message ? e.message : NETWORK_ERROR, off };
			}
		);
		return () => {
			live = false;
		};
	});

	const answer = $derived<ReadAnswer>(forbidden && node.type === 'view-head' ? { state: 'none' } : asked instanceof Promise ? late : asked);
	const shown = $derived(r ? r.adapt(node, answer) : null);
	const kids = $derived(node.children ?? []);
	// A frame whose every reading part was refused goes with them: its title would name the part.
	const boundBelow = (n: Node): string[] => (n.children ?? []).flatMap((c) => (c.bind ? [c.id] : boundBelow(c)));
	const emptied = $derived.by(() => {
		const ids = node.bind ? [] : boundBelow(node);
		return ids.length > 0 && ids.every((id) => screen.refused.has(id));
	});
</script>

{#if (forbidden && node.type !== 'view-head') || emptied}
	<!-- Said once by the screen; a head keeps its words. -->
{:else if r && answer.state === 'error' && answer.off && !shown}
	<EmptyState title={String(node.props?.offText ?? answer.message)} icon="power" />
{:else if r && answer.state === 'error' && !shown}
	<!-- Records only: a container's and an item's reads may be kept by their provider. -->
	<ErrorPanel message={answer.message} onretry={r.takes === 'records' && !r.container ? () => void screen.again.set(asks, (screen.again.get(asks) ?? 0) + 1) : undefined} />
{:else if r && answer.state === 'pending' && !shown}
	<div class="view-pending" aria-busy="true" role="status">
		<span class="kit-visually-hidden">{KIT.loading}</span>
		<Skeleton lines={3} />
	</div>
{:else if r && shown}
	{@const load = r.acting && (shown.actions || shown.emptyTitle || shown.search || shown.filter) ? r.acting : r.load}
	{@const C = r.component}
	{#if load}
		<LazyView {load} props={shown} />
	{:else if r.container && C && (kids.length || !r.slotless)}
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
	{:else if C}
		<C {...shown} />
	{/if}
{/if}
