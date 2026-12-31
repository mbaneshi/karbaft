<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Hand from './Hand.svelte';

	/** The wallet's top-up: by hand, or from the page's document where that is switched on. */
	const tree = useTree('wallet');
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['wallet'])}
			<ViewTree root={fill(SCREENS['wallet'])} reads={apiReads()} />
		{:else}
			<Hand />
		{/if}
	{:catch}
		<Hand />
	{/await}
{:else}
	<Hand />
{/if}
