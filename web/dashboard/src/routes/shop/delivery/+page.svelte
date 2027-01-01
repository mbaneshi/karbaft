<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import type { TableColumn } from '$lib/components/data';
	import { methodRow } from '../logic';
	import { ORDERS } from '../messages';
	import Records from '../Records.svelte';

	/** The ways an order reaches its buyer: name, price (in rials, as the form takes it) and whether it is offered. */
	const columns: TableColumn[] = [
		{ key: 'name', label: ORDERS.colMethod, kind: 'text' },
		{ key: 'price', label: ORDERS.colPrice, kind: 'money-form' },
		{ key: 'position', label: ORDERS.colPosition, kind: 'integer' },
		{ key: 'status', label: ORDERS.colActive, kind: 'text' }
	];

	const tree = useTree('shop-delivery');
</script>

{#snippet hand()}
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
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-delivery'])}
			<ViewTree root={fill(SCREENS['shop-delivery'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
