<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { GUIDE } from '$lib/messages/guide';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import GuideLessons from '$lib/view/GuideLessons.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	const doc = SCREENS['guide'];
	const tree = useTree('guide') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<PageHeader title={GUIDE.title} description={GUIDE.description} />
	<GuideLessons />
{/if}
