<script lang="ts">
	import { listEntities } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import DeliveryFirst from '../DeliveryFirst.svelte';
	import Editor from '../Editor.svelte';
	import { ORDERS, SHOP } from '../messages';
	import { refusal } from '../orderData';
	import { retentionLine } from '../orders';

	/**
	 * How orders are paid: the site's one settings row (`key = "site"`) in its
	 * generated form. A site without the row gets the empty form, and saving
	 * makes it. The row is never deleted from here.
	 */
	let id = $state<string | null>(null);
	let denied = $state<'forbidden' | 'off' | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	/** The stored row, for the line that says what happens to buyers' details. */
	let row = $state<Record<string, unknown>>({});

	$effect(() => {
		void attempt;
		failure = '';
		listEntities('shop_settings', { limit: 10 }).then(
			(res) => (id = res.items.find((r) => r.data.key === 'site')?.id ?? 'new'),
			(e) => {
				denied = refusal(e);
				if (!denied) failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
			}
		);
	});
</script>

{#if denied}
	<PageHeader title={ORDERS.settings} />
	{#if denied === 'forbidden'}
		<EmptyState title={ORDERS.noAccess} text={ORDERS.noAccessText} icon="user" />
	{:else}
		<EmptyState title={SHOP.off} icon="power" />
	{/if}
{:else if failure}
	<PageHeader title={ORDERS.settings} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if id === null}
	<PageHeader title={ORDERS.settings} />
	<Skeleton lines={6} />
{:else}
	<DeliveryFirst />
	{#key id}
		<Editor
			type="shop_settings"
			{id}
			list="/shop/orders"
			listLabel={ORDERS.orders}
			heading={ORDERS.settings}
			description="{ORDERS.settingsIntro} {retentionLine(row)}"
			onrow={(data) => (row = data)}
			preset={{ key: 'site' }}
			keep
			oncreated={() => ((id = null), void attempt++)}
		/>
	{/key}
{/if}
