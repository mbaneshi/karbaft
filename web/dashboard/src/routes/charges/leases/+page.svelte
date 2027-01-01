<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Lists from '../Lists.svelte';
	import Rent from '../Rent.svelte';

	/** The building's leases. */
	const tree = $derived(useTree('charges-leases'));
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['charges-leases'])}
			<Lists>
				{#snippet drawn({ query, chosen, choices })}
					<ViewTree root={fill(SCREENS['charges-leases'], { query })} reads={apiReads({ chosen })} {choices} />
				{/snippet}
			</Lists>
		{:else}
			<Rent shows="leases" />
		{/if}
	{:catch}
		<Rent shows="leases" />
	{/await}
{:else}
	<Rent shows="leases" />
{/if}
