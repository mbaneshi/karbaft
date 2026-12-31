<script lang="ts">
	import type { TableColumn } from '$lib/components/data';
	import { methodRow } from '../logic';
	import { ORDERS } from '../messages';
	import Records from '../Records.svelte';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';

	/** The ways an order reaches its buyer: name, price (in rials, as the form takes it) and whether it is offered. */
	const columns: TableColumn[] = [
		{ key: 'name', label: ORDERS.colMethod, kind: 'text' },
		{ key: 'price', label: ORDERS.colPrice, kind: 'money-form' },
		{ key: 'position', label: ORDERS.colPosition, kind: 'integer' },
		{ key: 'status', label: ORDERS.colActive, kind: 'text' }
	];

	const doc = SCREENS['shop-delivery'];
	const tree = useTree('shop-delivery') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}
<Records
	type="shop_delivery_method"
	title={ORDERS.delivery}
	path="/shop/delivery"
	{columns}
	toRow={(r) => methodRow(r)}
	rowLabel={ORDERS.editMethod}
	empty={{ title: ORDERS.methodsEmptyTitle, text: ORDERS.methodsEmptyText, icon: 'map-pin' }}
	create={{ label: ORDERS.newMethod, first: ORDERS.firstMethod }}
/>
{/if}
