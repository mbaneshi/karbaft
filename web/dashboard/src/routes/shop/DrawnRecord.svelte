<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { fill, SCREENS, type ScreenName } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import { setRecordRules, type RecordAbove } from '$lib/view/recordRules';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { shopInfo } from './data';
	import { SHOP } from './messages';
	import { ShopRules } from './rules.svelte';
	import Seen from './Seen.svelte';
	import { whileHere } from '$lib/whileHere';

	/**
	 * One shop record drawn from its document, with the shop's own rules handed
	 * to the record view. Mount it anew for another id.
	 */
	let { screen, type, id, list }: { screen: ScreenName; type: string; id: string; list: string } = $props();
	const go = whileHere();

	// svelte-ignore state_referenced_locally
	const rules = new ShopRules(() => type);
	/** With the shop off nothing of it is asked; a failed check is the record view's to say. */
	async function loadWhenOn() {
		const on = await shopInfo().catch(() => null);
		// svelte-ignore state_referenced_locally
		if (on) await rules.loadCategories();
	}
	// A product's form needs its categories: the line about a hidden one, and where a new one goes.
	// svelte-ignore state_referenced_locally
	const ready = type === 'shop_product' ? loadWhenOn() : null;
	// svelte-ignore state_referenced_locally
	const key = id === 'new' ? undefined : id;
	// svelte-ignore state_referenced_locally
	setRecordRules({
		newName: key ? undefined : SHOP.newTitle[type],
		worded: rules.worded,
		prepare: rules.prepare,
		folded: ['slug'],
		foldedLabel: SHOP.advanced,
		above: seen,
		// Products are listed at the shop's own address, not at /shop/products.
		// svelte-ignore state_referenced_locally
		list,
		created: (row) => {
			rules.created(row, list, go);
			return true;
		}
	});
</script>

{#snippet seen(p: RecordAbove)}
	<Seen {type} {rules} {...p} />
{/snippet}

{#await ready}
	<Skeleton lines={8} />
{:then}
	<ViewTree root={fill(SCREENS[screen], { headKey: key, recordKey: key })} reads={apiReads()} />
{/await}
