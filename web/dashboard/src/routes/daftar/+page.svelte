<script lang="ts">
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import DaftarTables from '$lib/view/DaftarTables.svelte';
	import ViewTree from '$lib/view/ViewTree.svelte';

	const doc = SCREENS['daftar'];
	const tree = useTree('daftar') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
	<DaftarTables />
{/if}
