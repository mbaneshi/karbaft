<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { GUIDE } from '$lib/messages/guide';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import GuideLessons from '$lib/view/GuideLessons.svelte';

	const tree = useTree('guide');
</script>

{#snippet hand()}
	<PageHeader title={GUIDE.title} description={GUIDE.description} />
	<GuideLessons />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['guide'])}
			<ViewTree root={fill(SCREENS['guide'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
