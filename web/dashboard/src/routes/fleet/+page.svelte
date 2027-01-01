<script lang="ts">
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { FLEET } from '$lib/messages/fleet';
	import SiteFleet from '$lib/view/SiteFleet.svelte';

	const tree = useTree('fleet-sites');
</script>

{#snippet hand()}
	<PageHeader title={FLEET.title} description={FLEET.intro} />
	<SiteFleet />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['fleet-sites'])}<ViewTree root={fill(SCREENS['fleet-sites'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
