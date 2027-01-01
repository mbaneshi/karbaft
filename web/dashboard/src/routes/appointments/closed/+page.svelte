<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import ClosedDays from './ClosedDays.svelte';

	/** The closed days: by hand, or from its document where that is switched on. */
	const tree = useTree('appointments-closed');
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['appointments-closed'])}
			<ViewTree root={fill(SCREENS['appointments-closed'])} reads={apiReads()} />
		{:else}
			<ClosedDays />
		{/if}
	{:catch}
		<ClosedDays />
	{/await}
{:else}
	<ClosedDays />
{/if}
