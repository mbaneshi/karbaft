<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { listEntities } from '$lib/api/entities';
	import { Button, EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { guideFor } from '$lib/messages/guides';
	import { useReadOnly } from '$lib/readOnly';
	import { may } from '$lib/session.svelte';
	import { apiReads } from '$lib/view/apiReads';
	import { givenReads, type RecordsSource } from '$lib/view/reads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Write from '$lib/Write.svelte';
	import { listUpTo, shopInfo } from '../data';
	import { SHOP } from '../messages';
	import screen from './screen.json';
	import { productSource } from './source';

	/**
	 * The product list drawn from data (UI_ENGINE.md, point 8 "C"), beside
	 * `/shop`: no menu entry and no link leads here. The content is
	 * `screen.json`; this route keeps the frame, as ADR 0670 does.
	 */
	const readOnly = useReadOnly();
	let off = $state(false);
	let empty = $state(false);
	let failure = $state('');
	let attempt = $state(0);
	let source = $state.raw<RecordsSource | null>(null);

	async function load() {
		failure = '';
		source = null;
		try {
			if (!(await shopInfo())) {
				off = true;
				return;
			}
			const [records, categories, one] = await Promise.all([
				apiReads().records(screen.root.children[0].bind),
				listUpTo('shop_category'),
				listEntities('shop_product', { limit: 1 })
			]);
			const names = Object.fromEntries(categories.items.map((c) => [c.id, String(c.data.name ?? c.id)]));
			empty = one.items.length === 0;
			source = productSource(records, names, !readOnly() && may('shop_product:write'));
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	const newHref = `${base}/shop/products/new`;
	const intro = guideFor('/shop')?.why;
</script>

{#if off}
	<PageHeader title={SHOP.products} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader title={SHOP.products} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !source}
	<PageHeader title={SHOP.products} description={intro} />
	<Skeleton lines={6} />
{:else}
	<PageHeader title={SHOP.products} description={intro}>
		{#snippet actions()}
			<Write>{#if may('shop_product:write')}<Button variant="primary" icon="plus" onclick={() => goto(newHref)}>{SHOP.newProduct}</Button>{/if}</Write>
		{/snippet}
	</PageHeader>

	{#if empty}
		<EmptyState title={SHOP.emptyTitle} text={readOnly() ? undefined : SHOP.emptyText} icon="images">
			{#snippet action()}
				<Write>{#if may('shop_product:write')}<Button variant="primary" icon="plus" onclick={() => goto(newHref)}>{SHOP.firstProduct}</Button>{/if}</Write>
			{/snippet}
		</EmptyState>
	{:else}
		<ViewTree root={screen.root} reads={givenReads({ records: source })} />
	{/if}
{/if}
