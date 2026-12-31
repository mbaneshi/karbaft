<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Keys from './Keys.svelte';

	/** The access keys: by hand, or from the page's document where that is switched on. */
	const tree = useTree('mcp-keys');
</script>

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['mcp-keys'])}
			<ViewTree root={fill(SCREENS['mcp-keys'])} reads={apiReads()} />
		{:else}
			<Keys />
		{/if}
	{:catch}
		<Keys />
	{/await}
{:else}
	<Keys />
{/if}
