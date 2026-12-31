<script lang="ts">
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorPanel from '$lib/components/ErrorPanel.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import Tabs from '$lib/components/Tabs.svelte';
	import type { Rank } from '$lib/components/data/types';
	import { siteInfo } from '$lib/api/site';
	import { BAZDID } from '$lib/messages/bazdid';
	import { KIT } from '$lib/messages/kit';
	import { INSIDE } from './insideMaps';

	/**
	 * Numbers by country on a map of the world and, where there is a map of the
	 * site's own country (`insideMaps.ts`), by province in a second tab. The
	 * country is the site's, never the document's. The maps' shapes are loaded
	 * only when they are drawn. `inside` may hold any country's provinces.
	 */
	let {
		title,
		measure,
		data,
		inside,
		status = 'ready',
		error = '',
		emptyTitle,
		emptyText,
		note,
		onretry
	}: {
		title: string;
		/** What is counted: the name of the number. */
		measure: string;
		/** By ISO 3166-1 country. */
		data: Rank[] | null;
		/** By ISO 3166-2 province. */
		inside?: Rank[] | null;
		status?: 'loading' | 'ready' | 'error';
		error?: string;
		emptyTitle?: string;
		emptyText?: string;
		note?: string;
		onretry?: () => unknown;
	} = $props();

	const uid = $props.id();
	let view = $state('world');
	// Unknown (it could not be asked, or an older server): the world alone.
	let country = $state<string | null>(null);
	siteInfo().then(
		(s) => (country = s.country ?? ''),
		() => (country = '')
	);

	const own = $derived(country ? INSIDE[country] : undefined);
	const provinces = $derived((inside ?? []).filter((p) => p.key.startsWith(`${country}-`)));
	const waiting = $derived(status === 'loading' || (status === 'ready' && (data === null || country === null)));
</script>

{#snippet world()}
	{#await import('$lib/components/data/WorldMap.svelte')}
		<Skeleton lines={6} />
	{:then { default: WorldMap }}
		<WorldMap title={measure} description={BAZDID.mapWorldDesc} data={data ?? []} />
	{/await}
{/snippet}

<section class="map" aria-labelledby="{uid}-title" aria-busy={waiting}>
	<h2 id="{uid}-title">{title}</h2>
	{#if waiting}
		<p class="kit-visually-hidden">{KIT.loading}</p>
		<Skeleton lines={6} />
	{:else if status === 'error'}
		<ErrorPanel message={error} onretry={onretry as () => void} />
	{:else if !data?.length}
		<EmptyState title={emptyTitle} text={emptyText} />
	{:else if !own}
		{@render world()}
	{:else}
		<Tabs
			label={BAZDID.mapView}
			bind:value={view}
			items={[
				{ value: 'world', label: BAZDID.mapWorld },
				{ value: 'inside', label: own.label }
			]}
		>
			{#snippet panel(v)}
				{#if v === 'world'}
					{@render world()}
				{:else if provinces.length === 0}
					<EmptyState title={emptyTitle} text={own.none} />
				{:else}
					{#await own.load()}
						<Skeleton lines={6} />
					{:then { default: Inside }}
						<Inside title={measure} description={own.description} data={provinces} />
					{/await}
				{/if}
			{/snippet}
		</Tabs>
	{/if}
	{#if note && data?.length}<p class="note">{note}</p>{/if}
</section>

<style>
	.map {
		display: flex;
		flex-direction: column;
		gap: var(--space-gap-stack);
	}
	h2 {
		margin: 0;
		font-size: var(--font-size-lg);
	}
	.note {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
