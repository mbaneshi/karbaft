<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Lists from '../Lists.svelte';
	import Rent from '../Rent.svelte';

	/** The building's expenses. */
	const tree = $derived(useTree('charges-expenses'));
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['charges-expenses'])}
			<Lists>
				{#snippet drawn({ query, chosen, choices })}
					<ViewTree root={fill(SCREENS['charges-expenses'], { query })} reads={apiReads({ chosen })} {choices} />
				{/snippet}
			</Lists>
		{:else}
			<Rent shows="expenses" />
		{/if}
	{:catch}
		<Rent shows="expenses" />
	{/await}
{:else}
	<Rent shows="expenses" />
{/if}
