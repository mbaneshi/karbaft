<script lang="ts">
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import DaftarQuery from '$lib/view/DaftarQuery.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	const doc = SCREENS['daftar-query'];
	const tree = useTree('daftar-query') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<DaftarQuery />
{/if}
