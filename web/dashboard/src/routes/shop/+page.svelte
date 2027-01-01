<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import Button from '$lib/components/Button.svelte';
	import PageHeader from '$lib/components/frame/PageHeader.svelte';
	import { guideFor } from '$lib/messages/guides';
	import { loadTree } from '$lib/screens/loadTree';
	import { useTree } from '$lib/screens/switch';
	import { may } from '$lib/session.svelte';
	import ShopProducts from '$lib/view/ShopProducts.svelte';
	import Write from '$lib/Write.svelte';
	import { SHOP } from './messages';

	/** The screen's one-line description is its guide's (#177), so the guide does not repeat it. */
	const intro = guideFor('/shop')?.why;
	const tree = useTree('shop-products');
	let shut = $state(false);
	let held = $state(true);
</script>

{#snippet actions()}
	<Write>{#if may('shop_product:write')}<Button variant="primary" icon="plus" onclick={() => goto(`${base}/shop/products/new`)}>{SHOP.newProduct}</Button>{/if}</Write>
{/snippet}

{#snippet hand()}
	<PageHeader title={SHOP.products} description={shut ? undefined : intro} actions={shut || held ? undefined : actions} />
	<ShopProducts bind:shut bind:held />
{/snippet}

{#if tree}
	{#await loadTree() then { SCREENS, draws, fill, ViewTree, apiReads }}
		{#if draws(SCREENS['shop-products'])}<ViewTree root={fill(SCREENS['shop-products'])} reads={apiReads()} />{:else}{@render hand()}{/if}
	{:catch}{@render hand()}
	{/await}
{:else}{@render hand()}{/if}
