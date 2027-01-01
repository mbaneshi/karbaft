<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Lists from './Lists.svelte';
	import Rent from './Rent.svelte';

	/** The month: expected, received, who still owes. */
	const tree = $derived(useTree('charges-overview'));
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['charges-overview'])}
			<Lists>
				{#snippet drawn({ query, chosen, choices })}
					<ViewTree root={fill(SCREENS['charges-overview'], { query })} reads={apiReads({ chosen })} {choices} />
				{/snippet}
			</Lists>
		{:else}
			<Rent shows="month" />
		{/if}
	{:catch}
		<Rent shows="month" />
	{/await}
{:else}
	<Rent shows="month" />
{/if}
