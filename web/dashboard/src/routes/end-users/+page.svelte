<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { END_USERS } from '$lib/messages/end-users';
	import EndUsersList from '$lib/view/EndUsersList.svelte';

	const tree = useTree('end-users');
</script>

{#snippet hand()}
	<PageHeader title={END_USERS.title} description={END_USERS.intro} />
	<EndUsersList />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['end-users'])}<ViewTree root={fill(SCREENS['end-users'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
