<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { TRANSLATIONS as T } from '$lib/messages/translations';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import TranslationEditor from '$lib/view/TranslationEditor.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	const doc = SCREENS['translations'];
	const tree = useTree('translations') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<PageHeader title={T.title} description={T.intro} />
	<TranslationEditor />
{/if}
