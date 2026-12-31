<script lang="ts">
	import { page } from '$app/state';
	import { draws, SCREENS, useTree } from '$lib/screens';
	import DrawnRecord from '../../DrawnRecord.svelte';
	import Editor from '../../Editor.svelte';
	import { ORDERS } from '../../messages';

	const tree = useTree('shop-delivery-method') && draws(SCREENS['shop-delivery-method']);
	const id = $derived(page.params.id ?? '');
</script>

{#if tree}
	{#key id}
		<DrawnRecord screen="shop-delivery-method" type="shop_delivery_method" {id} list="/shop/delivery" />
	{/key}
{:else}
	<Editor type="shop_delivery_method" {id} list="/shop/delivery" listLabel={ORDERS.delivery} />
{/if}
