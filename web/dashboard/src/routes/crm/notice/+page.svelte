<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { CRM } from '../messages';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import ClientNotice from '$lib/view/ClientNotice.svelte';

	const tree = useTree('crm-notice');
</script>

{#snippet hand()}
	<PageHeader title={CRM.noticeTitle} description={CRM.noticeIntro} />
	<ClientNotice />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['crm-notice'])}<ViewTree root={fill(SCREENS['crm-notice'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
