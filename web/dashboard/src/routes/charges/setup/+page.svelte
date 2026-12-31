<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import ChargesSetup from '$lib/view/ChargesSetup.svelte';
	import { CHARGES } from '../messages';

	const tree = useTree('charges-setup');
</script>

{#snippet hand()}
	<PageHeader title={CHARGES.setup} />
	<ChargesSetup />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['charges-setup'])}
			<ViewTree root={fill(SCREENS['charges-setup'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
