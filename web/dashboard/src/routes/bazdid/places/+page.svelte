<script lang="ts">
	import { page } from '$app/state';
	import { places, type PlaceRow, type Report } from '$lib/api/bazdid';
	import { EmptyState, ErrorPanel, Skeleton, Tabs } from '$lib/components';
	import IranMap from '$lib/components/data/IranMap.svelte';
	import WorldMap from '$lib/components/data/WorldMap.svelte';
	import { provinceName } from '$lib/components/data/choropleth';
	import ReportPanel from '$lib/components/patterns/ReportPanel.svelte';
	import { KIT } from '$lib/messages/kit';
	import { BAZDID } from '$lib/messages/bazdid';
	import { countryName, moreNote, placeLabel } from '../labels';
	import { Loaded } from '../load.svelte';
	import { query, rangeText, readRange } from '../range';

	const range = $derived(readRange(page.url.searchParams));
	const r = new Loaded<Report<PlaceRow>>();
	$effect(() => {
		const q = query(range, { limit: 200 });
		void r.run(() => places(q));
	});

	/** Province totals inside Iran (rows without a city), for the map. */
	const provinces = $derived(
		(r.data?.rows ?? []).filter((p) => p.country === 'IR' && p.province && p.city === null).map((p) => ({ key: p.province, value: p.views }))
	);
	/** Country totals (rows without a city; Iran's provinces sum up), for the world map. */
	const countries = $derived(
		(r.data?.rows ?? []).filter((p) => p.city === null).map((p) => ({ key: p.country, value: p.views }))
	);
	let view = $state('world');
</script>

<section class="map" aria-labelledby="bz-map" aria-busy={r.status === 'loading'}>
	<h2 id="bz-map">{BAZDID.map}</h2>
	{#if r.status === 'loading'}
		<p class="kit-visually-hidden">{KIT.loading}</p>
		<Skeleton lines={6} />
	{:else if r.status === 'error'}
		<ErrorPanel message={r.error} onretry={r.retry} />
	{:else if countries.length === 0}
		<EmptyState title={BAZDID.emptyTitle} text={BAZDID.emptyWhy} />
	{:else}
		<Tabs
			label={BAZDID.mapView}
			bind:value={view}
			items={[
				{ value: 'world', label: BAZDID.mapWorld },
				{ value: 'iran', label: BAZDID.mapIran }
			]}
		>
			{#snippet panel(v)}
				{#if v === 'world'}
					<WorldMap title={BAZDID.views} description={BAZDID.mapWorldDesc} data={countries} />
				{:else if provinces.length === 0}
					<EmptyState title={BAZDID.emptyTitle} text={BAZDID.mapIranNone} />
				{:else}
					<IranMap title={BAZDID.views} description={BAZDID.mapDesc} data={provinces} />
				{/if}
			{/snippet}
		</Tabs>
	{/if}
</section>

<ReportPanel
	title={BAZDID.placeList}
	caption={rangeText(range)}
	status={r.status}
	error={r.error}
	onretry={r.retry}
	emptyTitle={BAZDID.emptyTitle}
	emptyText={BAZDID.emptyWhy}
	note={moreNote(r.data?.more)}
	data={r.data && {
		shape: 'ranking',
		chart: 'none',
		keyLabel: BAZDID.place,
		dimensions: [
			{ key: 'province', label: BAZDID.province },
			{ key: 'country', label: BAZDID.country }
		],
		measures: [
			{ key: 'views', label: BAZDID.views },
			{ key: 'visitors', label: BAZDID.visitors }
		],
		rows: r.data.rows.map((p) => ({
			key: `${p.country}|${p.province}|${p.city ?? ''}`,
			label: placeLabel(p),
			values: { views: p.views, visitors: p.visitors },
			text: { province: p.province ? provinceName(p.province) : '', country: countryName(p.country) }
		}))
	}}
/>

<p class="attribution">{BAZDID.placeNote}</p>
<p class="attribution">{BAZDID.botNote}</p>
<p class="attribution">{BAZDID.attribution}</p>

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
	.attribution {
		margin: 0;
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
</style>
