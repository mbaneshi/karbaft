<script lang="ts">
	import type { TableColumn } from '$lib/components/data';
	import { ENTITIES } from '$lib/messages/entities';
	import { categoryRow } from '../logic';
	import { SHOP } from '../messages';
	import Records from '../Records.svelte';

	/** The shop's categories: name, how many attributes describe its products, published or not. */
	const columns: TableColumn[] = [
		{ key: 'name', label: SHOP.colName, kind: 'text' },
		{ key: 'attributes', label: SHOP.colAttributes, kind: 'text' },
		{ key: 'status', label: ENTITIES.colStatus, kind: 'text' },
		{ key: 'updated_at', label: ENTITIES.colUpdated, kind: 'datetime', sortable: true }
	];
</script>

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
