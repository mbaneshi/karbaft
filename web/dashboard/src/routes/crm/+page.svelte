<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import CrmPipeline from '$lib/view/CrmPipeline.svelte';

	const tree = useTree('crm-pipeline');
</script>

{#snippet hand()}<CrmPipeline />{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['crm-pipeline'])}<ViewTree root={fill(SCREENS['crm-pipeline'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
