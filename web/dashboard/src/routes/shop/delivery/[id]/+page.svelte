<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { ORDERS } from '../../messages';

	const tree = useTree('shop-delivery-method');
	const id = $derived(page.params.id ?? '');
</script>

{#snippet hand()}
	<Editor type="shop_delivery_method" {id} list="/shop/delivery" listLabel={ORDERS.delivery} />
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws }}
		{#if draws(SCREENS['shop-delivery-method'])}
			{#await import('../../DrawnRecord.svelte')}
				<Skeleton lines={6} />
			{:then { default: DrawnRecord }}
				{#key id}
					<DrawnRecord screen="shop-delivery-method" type="shop_delivery_method" {id} list="/shop/delivery" />
				{/key}
			{:catch}
				{@render hand()}
			{/await}
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
