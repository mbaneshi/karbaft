<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { COLLEAGUES as T } from '$lib/messages/colleagues';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import ColleagueList from '$lib/view/ColleagueList.svelte';

	const tree = useTree('colleagues');
</script>

{#snippet hand()}
	<PageHeader title={T.title} description={T.intro} />
	<ColleagueList />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['colleagues'])}<ViewTree root={fill(SCREENS['colleagues'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
