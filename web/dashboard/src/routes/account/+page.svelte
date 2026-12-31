<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { ACCOUNT } from '$lib/messages/account';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import AccountPanels from '$lib/view/AccountPanels.svelte';

	const tree = useTree('account');
</script>

{#snippet hand()}
	<PageHeader title={ACCOUNT.title} />
	<AccountPanels />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['account'])}<ViewTree root={fill(SCREENS['account'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
