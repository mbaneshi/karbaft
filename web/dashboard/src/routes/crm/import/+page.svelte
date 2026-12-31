<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import CrmImport from '$lib/view/CrmImport.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { CRM } from '../messages';

	const doc = SCREENS['crm-import'];
	const tree = useTree('crm-import') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<PageHeader title={CRM.importTitle} description={CRM.importIntro} />
	<CrmImport />
{/if}
