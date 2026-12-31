<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { OUTBOX } from '$lib/messages/outbox';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import OutboxCards from '$lib/view/OutboxCards.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	const doc = SCREENS['outbox'];
	const tree = useTree('outbox') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<PageHeader title={OUTBOX.title} description={OUTBOX.intro} />
	<OutboxCards />
{/if}
