<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { fill, SCREENS, type ScreenName } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import { setRecordRules, type RecordAbove } from '$lib/view/recordRules';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { shopInfo } from './data';
	import { retentionLine } from './orders';
	import { SHOP } from './messages';
	import { ShopRules } from './rules.svelte';
	import Seen from './Seen.svelte';
	import { whileHere } from '$lib/whileHere';

	/**
	 * One shop record drawn from its document, with the shop's own rules handed
	 * to the record view. Mount it anew for another id. The settings row is the
	 * site's one: a new one is keyed so, and what happens to buyers' details
	 * stands above its form.
	 */
	let {
		screen,
		type,
		id,
		list,
		oncreated
	}: { screen: ScreenName; type: string; id: string; list: string; oncreated?: () => void } = $props();
	const go = whileHere();
	// svelte-ignore state_referenced_locally
	const settings = type === 'shop_settings';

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
		// The settings page is not a new record to the owner: it keeps its own title.
		// svelte-ignore state_referenced_locally
		newName: key || settings ? undefined : SHOP.newTitle[type],
		worded: rules.worded,
		// svelte-ignore state_referenced_locally
		prepare: settings ? async (data) => ({ ...data, key: 'site' }) : rules.prepare,
		folded: ['slug'],
		foldedLabel: SHOP.advanced,
		above: settings ? kept : seen,
		// Products are listed at the shop's own address, not at /shop/products.
		// svelte-ignore state_referenced_locally
		list,
		created: (row) => {
			if (oncreated) oncreated();
			else rules.created(row, list, go);
			return true;
		}
	});
</script>

{#snippet seen(p: RecordAbove)}
	<Seen {type} {rules} {...p} />
{/snippet}

{#snippet kept(p: RecordAbove)}
	<p>{retentionLine(p.saved)}</p>
{/snippet}

{#await ready}
	<Skeleton lines={8} />
{:then}
	<!-- The settings' head is its own words, not the row's: it takes no key. -->
	<ViewTree root={fill(SCREENS[screen], settings ? { recordKey: key } : { headKey: key, recordKey: key })} reads={apiReads()} />
{/await}

<style>
	p {
		margin: 0 0 var(--space-gap-stack);
		color: var(--color-text-muted);
	}
</style>
