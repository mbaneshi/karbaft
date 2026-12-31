<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { LANGUAGES as T } from '$lib/messages/languages';
	import LanguageSwitches from '$lib/view/LanguageSwitches.svelte';

	const tree = useTree('languages');
</script>

{#snippet hand()}
	<PageHeader title={T.title} description={T.intro} />
	<LanguageSwitches />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['languages'])}<ViewTree root={fill(SCREENS['languages'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
