<script lang="ts">
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Bookings from '../Bookings.svelte';

	/** The past bookings, newest first: the neighbour of `/appointments/all`. */
	const doc = SCREENS['appointments-past'];
	const tree = useTree('appointments-past') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<Bookings shows="past" />
{/if}
