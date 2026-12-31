<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { TRANSLATIONS as T } from '$lib/messages/translations';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import TranslationEditor from '$lib/view/TranslationEditor.svelte';

	const tree = useTree('translations');
</script>

{#snippet hand()}
	<PageHeader title={T.title} description={T.intro} />
	<TranslationEditor />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['translations'])}
			<ViewTree root={fill(SCREENS['translations'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
