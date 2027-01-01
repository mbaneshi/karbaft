<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const tree = useTree('shop-category');
	const id = $derived(page.params.id ?? '');
</script>

{#snippet hand()}
	<Editor type="shop_category" {id} list="/shop/categories" listLabel={SHOP.categories} />
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws }}
		{#if draws(SCREENS['shop-category'])}
			{#await import('../../DrawnRecord.svelte')}
				<Skeleton lines={6} />
			{:then { default: DrawnRecord }}
				{#key id}
					<DrawnRecord screen="shop-category" type="shop_category" {id} list="/shop/categories" />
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
