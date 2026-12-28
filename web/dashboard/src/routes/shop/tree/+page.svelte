<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { listEntities } from '$lib/api/entities';
	import { moduleDashboard, type ModuleScreen } from '$lib/api/moduleReads';
	import { Button, EmptyState, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { problemMessage } from '$lib/messages';
	import { guideFor } from '$lib/messages/guides';
	import { useReadOnly } from '$lib/readOnly';
	import { provideFrameAction } from '$lib/frameAction.svelte';
	import { may } from '$lib/session.svelte';
	import { readOnly as onlyReads } from '$lib/view/answer';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import Write from '$lib/Write.svelte';
	import { shopInfo } from '../data';
	import { SHOP } from '../messages';
	import { pages } from '../pages';

	/**
	 * The product list drawn from data (UI_ENGINE.md, point 8 "C"), beside
	 * `/shop`: no menu entry and no link leads here. The content is
	 * the shop module's screen document,
	 * served by `/v1/dashboard`; this route is only the frame.
	 */
	const readOnly = useReadOnly();
	const given = readOnly() ? onlyReads(apiReads()) : apiReads();
	const reads = { ...given, records: async (b: Parameters<typeof given.records>[0]) => ({ ...(await given.records(b)), pages }) };
	provideFrameAction();
	let stage = $state<'loading' | 'off' | 'empty' | 'full'>('loading');
	let failure = $state('');
	let screen = $state.raw<ModuleScreen>();
	let attempt = $state(0);

	async function load() {
		failure = '';
		stage = 'loading';
		try {
			if (!(await shopInfo())) stage = 'off';
			else {
				const [dash, some] = await Promise.all([moduleDashboard(), listEntities('shop_product', { limit: 1 })]);
				screen = dash.screens.find((s) => s.screen === 'shop-products');
				stage = some.items.length ? 'full' : 'empty';
			}
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	/** This page stands for `/shop`: its guide line and its guide card. */
	const guide = guideFor('/shop');
</script>

{#if stage === 'off'}
	<PageHeader title={SHOP.products} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader title={SHOP.products} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else}
	<PageHeader title={SHOP.products} description={guide?.why} guideText={guide ?? undefined} />
	{#if stage === 'loading'}
		<Skeleton lines={6} />
	{:else if stage === 'empty'}
		<EmptyState title={SHOP.emptyTitle} text={readOnly() ? undefined : SHOP.emptyText} icon="images">
			{#snippet action()}
				<Write>{#if may('shop_product:write')}<Button variant="primary" icon="plus" onclick={() => goto(`${base}/shop/products/new`)}>{SHOP.firstProduct}</Button>{/if}</Write>
			{/snippet}
		</EmptyState>
	{:else}
		<ViewTree root={screen!.root} {reads} />
	{/if}
{/if}
