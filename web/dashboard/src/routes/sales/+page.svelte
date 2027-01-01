<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { may } from '$lib/session.svelte';
	import { Button, PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import SalesBoard from '$lib/view/SalesBoard.svelte';
	import { SALES } from './messages';

	const tree = useTree('sales');
</script>

{#snippet hand()}
	<PageHeader title={SALES.title} description={SALES.intro}>
		{#snippet actions()}
			<Button icon="chart" onclick={() => goto(`${base}/sales/numbers`)}>{SALES.numbersAction}</Button>
			<Button icon="columns" onclick={() => goto(`${base}/crm`)}>{SALES.pipelineAction}</Button>
			{#if may('crm:manage')}<Button icon="table" onclick={() => goto(`${base}/crm/import`)}>{SALES.importAction}</Button>{/if}
		{/snippet}
	</PageHeader>
	<SalesBoard />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['sales'])}<ViewTree root={fill(SCREENS['sales'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
