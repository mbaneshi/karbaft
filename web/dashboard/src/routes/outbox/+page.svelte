<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { OUTBOX } from '$lib/messages/outbox';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import OutboxCards from '$lib/view/OutboxCards.svelte';

	const tree = useTree('outbox');
</script>

{#snippet hand()}
	<PageHeader title={OUTBOX.title} description={OUTBOX.intro} />
	<OutboxCards />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['outbox'])}
			<ViewTree root={fill(SCREENS['outbox'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
