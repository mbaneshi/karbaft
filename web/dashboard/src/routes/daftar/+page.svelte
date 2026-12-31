<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import DaftarTables from '$lib/view/DaftarTables.svelte';

	const tree = useTree('daftar');
</script>

{#snippet hand()}
	<DaftarTables />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['daftar'])}
			<ViewTree root={fill(SCREENS['daftar'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
