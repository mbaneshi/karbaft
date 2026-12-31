<script lang="ts">
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Bookings from '../Bookings.svelte';

	/** The bookings ahead, soonest first. */
	const doc = SCREENS['appointments-all'];
	const tree = useTree('appointments-all') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<Bookings shows="ahead" />
{/if}
