<script lang="ts">
	import { base } from '$app/paths';
	import { listEntities } from '$lib/api/entities';
	import { ORDERS } from './messages';

	/**
	 * One sentence with a link while no delivery method is offered, for then
	 * the site takes no order. Silent when the list cannot be read.
	 */
	let none = $state(false);

	$effect(() => {
		listEntities('shop_delivery_method', { limit: 100 }).then(
			(res) => (none = !res.items.some((r) => r.data.active === true)),
			() => (none = false)
		);
	});
</script>

{#if none}
	<p role="note">{ORDERS.deliveryFirst.lead} <a href="{base}/shop/delivery">{ORDERS.deliveryFirst.add}</a></p>
{/if}

<style>
	p {
		margin: 0 0 var(--space-gap-stack);
	}
</style>
