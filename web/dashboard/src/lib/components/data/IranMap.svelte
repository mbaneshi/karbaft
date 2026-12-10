<script lang="ts">
	import ChoroplethMap from './ChoroplethMap.svelte';
	import { provinceName } from './choropleth';
	import type { ValueFormat } from './format';
	import { IRAN_VIEWBOX, PROVINCES } from './iranProvinces';
	import type { Rank } from './types';
	import { KIT_DATA } from '$lib/messages/kit-data';

	/**
	 * Iran by province, shaded by a ranking keyed by ISO 3166-2 code (Bazdid's
	 * `PlaceRow.province`, e.g. `IR-23`). Five sequential steps of one hue,
	 * light to dark; provinces without data get the neutral "no data" fill.
	 * Rows with an empty or foreign key are not drawn but stay in the table.
	 * The paths are vendored (Natural Earth, public domain; see NOTICE).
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
	shapes={PROVINCES}
	viewBox={IRAN_VIEWBOX}
	name={provinceName}
	keyLabel={KIT_DATA.province}
/>
