<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import DaftarQuery from '$lib/view/DaftarQuery.svelte';

	const tree = useTree('daftar-query');
</script>

{#snippet hand()}
	<DaftarQuery />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['daftar-query'])}
			<ViewTree root={fill(SCREENS['daftar-query'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
