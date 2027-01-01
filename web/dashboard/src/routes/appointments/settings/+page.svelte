<script lang="ts">
	import { base } from '$app/paths';
	import { Link, PageHeader } from '$lib/components';
	import { SWITCHES } from '../messages';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import BookingSwitches from '$lib/view/BookingSwitches.svelte';

	const tree = useTree('appointments-settings');
</script>

{#snippet hand()}
	<PageHeader title={SWITCHES.title} description={SWITCHES.intro}>
		{#snippet actions()}
			<Link href="{base}/appointments">{SWITCHES.back}</Link>
		{/snippet}
	</PageHeader>
	<BookingSwitches />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['appointments-settings'])}<ViewTree root={fill(SCREENS['appointments-settings'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
