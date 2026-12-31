<script lang="ts">
	import { page } from '$app/state';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const doc = SCREENS['shop-request'];
	const tree = useTree('shop-request') && draws(doc);
	const id = $derived(page.params.id ?? '');
</script>

{#if tree}
	{#key id}
		<ViewTree root={fill(doc, { headKey: id, recordKey: id })} reads={apiReads()} />
	{/key}
{:else}
	<Editor type="shop_request" {id} list="/shop/requests" listLabel={SHOP.requests} />
{/if}
