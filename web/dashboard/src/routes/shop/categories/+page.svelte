<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { categoryRow } from '../logic';
	import { SHOP } from '../messages';
	import Records from '../Records.svelte';
	import { ENTITIES } from '$lib/messages/entities';
	import type { TableColumn } from '$lib/components/data';

	/** The shop's categories: name, how many attributes describe its products, published or not. */
	const columns: TableColumn[] = [
		{ key: 'name', label: SHOP.colName, kind: 'text' },
		{ key: 'attributes', label: SHOP.colAttributes, kind: 'text' },
		{ key: 'status', label: ENTITIES.colStatus, kind: 'text' },
		{ key: 'updated_at', label: ENTITIES.colUpdated, kind: 'datetime', sortable: true }
	];
	const tree = useTree('shop-categories');
</script>

{#snippet hand()}
	<Records
		type="shop_category"
		title={SHOP.categories}
		path="/shop/categories"
		{columns}
		toRow={(r) => categoryRow(r)}
		rowLabel={SHOP.editCategory}
		empty={{ title: SHOP.categoriesEmptyTitle, text: SHOP.categoriesEmptyText, icon: 'folder' }}
		create={{ label: SHOP.newCategory, first: SHOP.firstCategory }}
	/>
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-categories'])}
			<ViewTree root={fill(SCREENS['shop-categories'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
