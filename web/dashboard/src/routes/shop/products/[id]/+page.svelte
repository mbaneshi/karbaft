<script lang="ts">
	import { page } from '$app/state';
	import { draws, SCREENS, useTree } from '$lib/screens';
	import DrawnRecord from '../../DrawnRecord.svelte';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const tree = useTree('shop-product') && draws(SCREENS['shop-product']);
	const id = $derived(page.params.id ?? '');
</script>

{#if tree}
	{#key id}
		<DrawnRecord screen="shop-product" type="shop_product" {id} list="/shop" />
	{/key}
{:else}
	<Editor type="shop_product" {id} list="/shop" listLabel={SHOP.products} />
{/if}
