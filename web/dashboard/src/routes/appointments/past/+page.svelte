<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Bookings from '../Bookings.svelte';

	/** The past bookings, newest first: the neighbour of `/appointments/all`. */
	const tree = useTree('appointments-past');
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['appointments-past'])}
			<ViewTree root={fill(SCREENS['appointments-past'])} reads={apiReads()} />
		{:else}
			<Bookings shows="past" />
		{/if}
	{:catch}
		<Bookings shows="past" />
	{/await}
{:else}
	<Bookings shows="past" />
{/if}
