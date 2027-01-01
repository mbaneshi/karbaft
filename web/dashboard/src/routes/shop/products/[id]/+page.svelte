<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const tree = useTree('shop-product');
	const id = $derived(page.params.id ?? '');
</script>

{#snippet hand()}
	<Editor type="shop_product" {id} list="/shop" listLabel={SHOP.products} />
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws }}
		{#if draws(SCREENS['shop-product'])}
			{#await import('../../DrawnRecord.svelte')}
				<Skeleton lines={6} />
			{:then { default: DrawnRecord }}
				{#key id}
					<DrawnRecord screen="shop-product" type="shop_product" {id} list="/shop" />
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
