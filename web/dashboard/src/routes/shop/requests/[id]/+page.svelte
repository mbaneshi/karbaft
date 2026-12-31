<script lang="ts">
	import Skeleton from '$lib/components/Skeleton.svelte';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { page } from '$app/state';
	import Editor from '../../Editor.svelte';
	import { SHOP } from '../../messages';

	const tree = useTree('shop-request');
	const id = $derived(page.params.id ?? '');
</script>

{#snippet hand()}
	<Editor type="shop_request" {id} list="/shop/requests" listLabel={SHOP.requests} />
{/snippet}

{#if tree}
	{#await loadTree()}
		<Skeleton lines={6} />
	{:then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-request'])}
			{#key id}
				<ViewTree root={fill(SCREENS['shop-request'], { headKey: id, recordKey: id })} reads={apiReads()} />
			{/key}
		{:else}
			{@render hand()}
		{/if}
	{:catch}
		{@render hand()}
	{/await}
{:else}
	{@render hand()}
{/if}
