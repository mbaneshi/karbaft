<script lang="ts">
	import { PageHeader } from '$lib/components';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { guideFor } from '$lib/messages/guides';
	import ShopOrders from '$lib/view/ShopOrders.svelte';
	import { ORDERS } from '../messages';

	const intro = guideFor('/shop/orders')?.why;
	let shut = $state(false);

	const tree = useTree('shop-orders');
</script>

{#snippet hand()}
	<PageHeader title={ORDERS.orders} description={shut ? undefined : intro} />
	<ShopOrders bind:shut />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-orders'])}<ViewTree root={fill(SCREENS['shop-orders'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
