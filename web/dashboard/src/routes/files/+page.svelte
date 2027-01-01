<script lang="ts">
	import Button from '$lib/components/Button.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { FILES } from '$lib/messages/files';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import FilesGrid from '$lib/view/FilesGrid.svelte';

	const tree = $derived(useTree('files'));
	let grid = $state<{ pick: () => void }>();
	let uploading = $state(false);
</script>

{#snippet hand()}
	<PageHeader title={FILES.title} description={FILES.intro}>
		{#snippet actions()}
			<Button variant="primary" icon="plus" loading={uploading} onclick={() => grid?.pick()}>{FILES.upload}</Button>
		{/snippet}
	</PageHeader>
	<FilesGrid bind:this={grid} bind:busy={uploading} />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['files'])}<ViewTree root={fill(SCREENS['files'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
