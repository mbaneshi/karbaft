<script lang="ts">
	import Write from '$lib/Write.svelte';
	import { base } from '$app/paths';
	import { listEntities } from '$lib/api/entities';
	import { may } from '$lib/session.svelte';
	import { ORDERS } from './messages';

	/**
	 * One sentence with a link while the site takes no order: no delivery
	 * method is offered, or else no way to pay is on (none is until the owner
	 * turns one on). Silent when a list cannot be read.
	 */
	let missing = $state<'delivery' | 'payment' | null>(null);

	async function look() {
		const delivery = await listEntities('shop_delivery_method', { limit: 100 });
		if (!delivery.items.some((r) => r.data.active === true)) return 'delivery';
		const settings = await listEntities('shop_settings', { limit: 10 });
		const paid = settings.items.some((r) => r.data.key === 'site' && (r.data.on_delivery === true || r.data.card === true));
		return paid ? null : 'payment';
	}

	$effect(() => {
		// Setting the shop up is the owner's: nobody else is asked about it.
		if (!may('shop_delivery_method:write')) return;
		look().then(
			(m) => (missing = m),
			() => (missing = null)
		);
	});
</script>

{#if missing === 'delivery'}
	<Write><p role="note">{ORDERS.deliveryFirst.lead} <a href="{base}/shop/delivery">{ORDERS.deliveryFirst.add}</a></p></Write>
{:else if missing === 'payment'}
	<Write><p role="note">{ORDERS.paymentFirst.lead} <a href="{base}/shop/settings">{ORDERS.paymentFirst.add}</a></p></Write>
{/if}

<style>
	p {
		margin: 0 0 var(--space-gap-stack);
	}
</style>
