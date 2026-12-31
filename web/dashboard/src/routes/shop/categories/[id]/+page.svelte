<script lang="ts">
	import { page } from '$app/state';
	import { draws, SCREENS, useTree } from '$lib/screens';
	import DrawnRecord from '../../DrawnRecord.svelte';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const tree = useTree('shop-category') && draws(SCREENS['shop-category']);
	const id = $derived(page.params.id ?? '');
</script>

{#if tree}
	{#key id}
		<DrawnRecord screen="shop-category" type="shop_category" {id} list="/shop/categories" />
	{/key}
{:else}
	<Editor type="shop_category" {id} list="/shop/categories" listLabel={SHOP.categories} />
{/if}
