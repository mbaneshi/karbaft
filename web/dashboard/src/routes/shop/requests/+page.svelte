<script lang="ts">
	import type { TableColumn } from '$lib/components/data';
	import { UI } from '$lib/messages/ui';
	import { requestRow } from '../logic';
	import { draws, fill, SCREENS, useTree } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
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
	const doc = SCREENS['shop-requests'];
	const tree = useTree('shop-requests') && draws(doc);
</script>

{#if tree}
	<ViewTree root={fill(doc)} reads={apiReads()} />
{:else}

<Records
	type="shop_request"
	title={SHOP.requests}
	path="/shop/requests"
	{columns}
	toRow={(r, refs, info) => requestRow(r, refs, info.schema?.properties?.status, UI.refRemoved)}
	rowLabel={SHOP.openRequest}
	empty={{ title: SHOP.requestsEmptyTitle, text: SHOP.requestsEmptyText, icon: 'envelope' }}
/>
{/if}
