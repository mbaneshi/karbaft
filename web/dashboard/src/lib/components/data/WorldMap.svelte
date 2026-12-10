<script lang="ts">
	import ChoroplethMap from './ChoroplethMap.svelte';
	import { countryName } from './choropleth';
	import type { ValueFormat } from './format';
	import type { Rank } from './types';
	import { COUNTRIES, WORLD_VIEWBOX } from './worldCountries';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * The world by country, shaded by a ranking keyed by ISO 3166-1 alpha-2
	 * (Bazdid's `PlaceRow.country`, e.g. `IR`). Same five steps and "no data"
	 * fill as `IranMap`; countries are named in Persian by the browser
	 * (`Intl.DisplayNames`). The paths are vendored (Natural Earth 1:110m,
	 * public domain; see NOTICE): no map tiles, nothing loaded from abroad.
	 */
	let {
		title,
		description,
		data,
		format = 'number'
	}: {
		title: string;
		description?: string;
		data: Rank[];
		format?: ValueFormat;
	} = $props();
</script>

<ChoroplethMap
	{title}
	{description}
	{data}
	{format}
	shapes={COUNTRIES}
	viewBox={WORLD_VIEWBOX}
	name={countryName}
	keyLabel={KIT_DATA.country}
	maxWidth={880}
/>
