<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import CrmQueue from '$lib/view/CrmQueue.svelte';
	import { CRM } from '../messages';

	const tree = useTree('crm-queue');
</script>

{#snippet hand()}
	<PageHeader title={CRM.queueTitle} description={CRM.queueIntro} />
	<CrmQueue />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['crm-queue'])}<ViewTree root={fill(SCREENS['crm-queue'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
