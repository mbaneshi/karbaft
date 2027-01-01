<script lang="ts">
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import Button from '$lib/components/Button.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import ContentWeek from '$lib/view/ContentWeek.svelte';

	import { WEEK } from '../messages';

	let piece = $state<{ startNew: () => void }>();
	let off = $state(true);
	const tree = useTree('content-week');
</script>

{#snippet hand()}
	<PageHeader title={WEEK.title} description={WEEK.intro}>
		{#snippet actions()}
			<Button variant="primary" icon="plus" disabled={off} onclick={() => piece?.startNew()}>{WEEK.plan}</Button>
		{/snippet}
	</PageHeader>
	<ContentWeek bind:this={piece} bind:closed={off} />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['content-week'])}<ViewTree root={fill(SCREENS['content-week'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
