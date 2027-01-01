<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { PLANS } from '$lib/messages/plans';
	import PlansBoard from '$lib/view/PlansBoard.svelte';

	let piece = $state<{ startNew: () => void }>();
	const tree = useTree('plans');
</script>

{#snippet hand()}
	<PageHeader title={PLANS.title} description={PLANS.intro}>
		{#snippet actions()}
			<Button variant="primary" icon="plus" onclick={() => piece?.startNew()}>{PLANS.add}</Button>
		{/snippet}
	</PageHeader>
	<PlansBoard bind:this={piece} />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['plans'])}<ViewTree root={fill(SCREENS['plans'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
