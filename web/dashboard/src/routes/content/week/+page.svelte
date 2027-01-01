<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import ContentWeek from '$lib/view/ContentWeek.svelte';

	const tree = useTree('content-week');
</script>

{#snippet hand()}<ContentWeek />{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['content-week'])}<ViewTree root={fill(SCREENS['content-week'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
