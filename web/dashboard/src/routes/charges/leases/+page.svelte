<script lang="ts">
	import { draws, SCREENS, useTree } from '$lib/screens';
	import Lists from '../Lists.svelte';
	import Rent from '../Rent.svelte';

	/** The building's leases. */
	const tree = useTree('charges-leases') && draws(SCREENS['charges-leases']);
</script>

{#if tree}
	<Lists screen="charges-leases" />
{:else}
	<Rent shows="leases" />
{/if}
