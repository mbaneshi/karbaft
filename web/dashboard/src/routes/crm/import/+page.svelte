<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import CrmImport from '$lib/view/CrmImport.svelte';
	import { CRM } from '../messages';

	const tree = useTree('crm-import');
</script>

{#snippet hand()}
	<PageHeader title={CRM.importTitle} description={CRM.importIntro} />
	<CrmImport />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['crm-import'])}
			<ViewTree root={fill(SCREENS['crm-import'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
