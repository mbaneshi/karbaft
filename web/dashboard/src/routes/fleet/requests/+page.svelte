<script lang="ts">
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { REQUESTS } from '$lib/messages/fleet';
	import SiteRequests from '$lib/view/SiteRequests.svelte';

	const tree = useTree('fleet-requests');
</script>

{#snippet hand()}
	<PageHeader title={REQUESTS.title} description={REQUESTS.intro} />
	<SiteRequests />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['fleet-requests'])}<ViewTree root={fill(SCREENS['fleet-requests'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
