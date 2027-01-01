<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Bookings from '../Bookings.svelte';

	/** The bookings ahead, soonest first. */
	const tree = useTree('appointments-all');
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['appointments-all'])}
			<ViewTree root={fill(SCREENS['appointments-all'])} reads={apiReads()} />
		{:else}
			<Bookings shows="ahead" />
		{/if}
	{:catch}
		<Bookings shows="ahead" />
	{/await}
{:else}
	<Bookings shows="ahead" />
{/if}
