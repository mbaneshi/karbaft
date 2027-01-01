<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { USAGE } from '$lib/messages/usage';
	import UsageFigures from '$lib/view/UsageFigures.svelte';

	const tree = useTree('usage');
</script>

{#snippet hand()}
	<PageHeader title={USAGE.title} />
	<UsageFigures />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['usage'])}<ViewTree root={fill(SCREENS['usage'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
