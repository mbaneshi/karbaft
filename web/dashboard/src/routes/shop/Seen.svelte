<script lang="ts">
	import { getEntity, updateEntity } from '$lib/api/entities';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, toasts } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { ENTITIES } from '$lib/messages/entities';
	import { may } from '$lib/session.svelte';
	import type { RecordAbove } from '$lib/view/recordRules';
	import { hiddenBy } from './logic';
	import { SHOP } from './messages';
	import { RECORDS, type ShopRules } from './rules.svelte';

	/** Whether a buyer sees this record, why not, and the one tap that shows it. */
	let { type, rules, draft, saved, isNew, save }: RecordAbove & { type: string; rules: ShopRules } = $props();

	const published = $derived(rules.published());
	/** A button that would save nothing for this person is not drawn. */
	const writes = $derived(may(`${type}:write`));
	const shownTo = $derived(type in RECORDS);
	const hidden = $derived(shownTo ? hiddenBy(type, draft, published) : []);
	const changed = $derived(isNew || hidden.join() !== hiddenBy(type, saved, published).join());
	const soldOut = $derived(type === 'shop_product' && !hidden.length && draft.in_stock !== true);
	const REASONS = { unpublished: SHOP.seen.unpublished, inactive: SHOP.seen.inactive, category: SHOP.seen.category };

	/** One tap: saves the form with the record's own switch on. */
	const show = () => save(type === 'shop_delivery_method' ? { active: true } : { published: true });

	async function publishCategory() {
		const id = String(draft.category ?? '');
		try {
			const row = await getEntity('shop_category', id);
			await updateEntity('shop_category', id, { ...row.data, published: true }, row.version);
			await rules.loadCategories();
			toasts.show(ENTITIES.saved, 'success');
		} catch (e) {
			toasts.show(e instanceof Problem ? problemMessage(e) : NETWORK_ERROR, 'danger');
		}
	}
</script>

{#if shownTo}
	<div class="seen" class:off={hidden.length > 0 || soldOut} role="status">
		<p>
			{#if changed}{hidden.length ? SHOP.seen.willNo : SHOP.seen.willYes}{:else}{hidden.length ? SHOP.seen.no[type] : SHOP.seen.yes[type]}{/if}
			{#each hidden as why (why)}<span>{REASONS[why]}</span>{/each}
			{#if soldOut}<span>{SHOP.seen.outOfStock}</span>{/if}
		</p>
		{#if writes && (hidden.includes('unpublished') || hidden.includes('inactive'))}
			<Button onclick={show}>{isNew ? SHOP.seen.saveShow : SHOP.seen.show}</Button>
		{/if}
		{#if hidden.includes('category') && may('shop_category:write')}<Button onclick={publishCategory}>{SHOP.seen.showCategory}</Button>{/if}
		{#if writes && soldOut}<Button onclick={() => save({ in_stock: true })}>{SHOP.seen.stock}</Button>{/if}
	</div>
{/if}

<style>
	.seen {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
		padding: 0.5rem var(--space-inset-card);
		border: 1px solid var(--color-state-success);
		border-radius: var(--radius-card);
	}
	.seen.off {
		border-color: var(--color-state-warning);
	}
	.seen p {
		margin: 0;
	}
</style>
