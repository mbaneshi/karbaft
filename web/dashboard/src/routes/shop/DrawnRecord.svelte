<script lang="ts">
	import { fill, SCREENS, type ScreenName } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import { setRecordRules, type RecordAbove } from '$lib/view/recordRules';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import { SHOP } from './messages';
	import { ShopRules } from './rules.svelte';
	import Seen from './Seen.svelte';

	/**
	 * One shop record drawn from its document, with the shop's own rules handed
	 * to the record view. Mount it anew for another id.
	 */
	let { screen, type, id, list }: { screen: ScreenName; type: string; id: string; list: string } = $props();

	// svelte-ignore state_referenced_locally
	const rules = new ShopRules(() => type);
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
		created: (row) => {
			rules.created(row, list);
			return true;
		}
	});
</script>

{#snippet seen(p: RecordAbove)}
	<Seen {type} {rules} {...p} />
{/snippet}

<ViewTree root={fill(SCREENS[screen], { headKey: key, recordKey: key })} reads={apiReads()} />
