<script lang="ts">
	import { categoryRow } from '../logic';
	import { SHOP } from '../messages';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Records from '../Records.svelte';
	import { categoryReads, columns } from './columns';

	/** The shop's categories: name, how many attributes describe its products, published or not. */
	const doc = SCREENS['shop-categories'];
	const tree = useTree('shop-categories') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={categoryReads()} />
{:else}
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
{/if}
