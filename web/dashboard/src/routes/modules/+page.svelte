<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { setContext } from 'svelte';
	import { MODULES } from '$lib/messages/modules';
	import { LEAVING, type Leaving } from '$lib/view/leaving';
	import ModulesList from '$lib/view/ModulesList.svelte';

	let props: Leaving = $props();
	setContext(LEAVING, props);

	const tree = useTree('modules-list');
</script>

{#snippet hand()}
	<PageHeader title={MODULES.title} description={MODULES.intro} />
	<ModulesList />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['modules-list'])}<ViewTree root={fill(SCREENS['modules-list'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
