<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { STUDIO } from './messages';
	import StudioList from '$lib/view/StudioList.svelte';

	let piece = $state<{ startNew: () => void }>();
	let off = $state(false);
	const tree = useTree('studio-list');
</script>

{#snippet hand()}
	<PageHeader title={STUDIO.title} description={STUDIO.intro}>
		{#snippet actions()}
			<Button variant="primary" icon="plus" disabled={off} onclick={() => piece?.startNew()}>{STUDIO.newCarousel}</Button>
		{/snippet}
	</PageHeader>
	<StudioList bind:this={piece} bind:closed={off} />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['studio-list'])}<ViewTree root={fill(SCREENS['studio-list'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
