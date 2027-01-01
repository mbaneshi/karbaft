<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import type { TableColumn } from '$lib/components/data';
	import { UI } from '$lib/messages/ui';
	import { requestRow } from '../logic';
	import { SHOP } from '../messages';
	import Records from '../Records.svelte';

	/**
	 * Purchase requests, newest first: who asked, for which product, the
	 * message, its status and when it last changed (Jalali). Personal data:
	 * the list is what the list API gives this user; there is no export here,
	 * and the phone number is only in the opened request.
	 */
	const columns: TableColumn[] = [
		{ key: 'name', label: SHOP.colWho, kind: 'text' },
		{ key: 'product', label: SHOP.colProduct, kind: 'text' },
		{ key: 'message', label: SHOP.colMessage, kind: 'text' },
		{ key: 'status', label: SHOP.colStatus, kind: 'text' },
		{ key: 'updated_at', label: SHOP.colChanged, kind: 'datetime', sortable: true }
	];
	const tree = useTree('shop-requests');
</script>

{#snippet hand()}
	<Records
		type="shop_request"
		title={SHOP.requests}
		path="/shop/requests"
		{columns}
		toRow={(r, refs, info) => requestRow(r, refs, info.schema?.properties?.status, UI.refRemoved)}
		rowLabel={SHOP.openRequest}
		empty={{ title: SHOP.requestsEmptyTitle, text: SHOP.requestsEmptyText, icon: 'envelope' }}
	/>
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-requests'])}
			<ViewTree root={fill(SCREENS['shop-requests'])} reads={apiReads()} />
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
