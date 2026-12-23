<script lang="ts">
	import { useReadOnly } from '$lib/readOnly';
	import Write from '$lib/Write.svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, EmptyState, ErrorPanel, PageHeader, PhotoCard, Select, Skeleton, TextField } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { problemMessage } from '$lib/messages';
	import { guideFor } from '$lib/messages/guides';
	import type { EntityRow } from '$lib/types';
	import { listUpTo, shopInfo } from './data';
	import { countLine, inCategory, productCard } from './logic';
	import { SHOP } from './messages';

	/**
	 * The shop's products as cards: photo, name, category, price in rials, in
	 * stock or not, published or not. Search runs on the server (the list
	 * API's `q`); the category filter narrows what was loaded. A card opens
	 * the product's generated form, and so does «کالای تازه».
	 */
	let off = $state(false);
	let failure = $state('');
	let attempt = $state(0);
	let products = $state<EntityRow[] | null>(null);
	let categories = $state<EntityRow[]>([]);
	let categoryNames = $state<Record<string, string>>({});
	let capped = $state(false);
	let typed = $state('');
	let q = $state('');
	let category = $state('');
	let timer: ReturnType<typeof setTimeout> | undefined;
	let seq = 0;

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load(search: string) {
		const mine = ++seq;
		failure = '';
		try {
			if (!(await shopInfo())) {
				off = true;
				return;
			}
			const [list, cats] = await Promise.all([listUpTo('shop_product', search), listUpTo('shop_category')]);
			if (mine !== seq) return;
			products = list.items;
			capped = list.capped;
			categories = cats.items;
			// Names from the categories themselves, then whatever else the product list named.
			categoryNames = { ...list.refTitles, ...Object.fromEntries(cats.items.map((c) => [c.id, String(c.data.name ?? c.id)])) };
		} catch (e) {
			if (mine === seq) failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load(q);
	});

	function onsearch() {
		clearTimeout(timer);
		timer = setTimeout(() => (q = typed.trim()), 300);
	}
	function applyNow(e: SubmitEvent) {
		e.preventDefault();
		clearTimeout(timer);
		q = typed.trim();
	}
	function clearFilters() {
		clearTimeout(timer);
		typed = q = '';
		category = '';
	}

	const shown = $derived(inCategory(products ?? [], category));
	const cards = $derived(shown.map((r) => productCard(r, categoryNames)));
	const options = $derived([
		{ value: '', label: SHOP.allCategories },
		...categories.map((c) => ({ value: c.id, label: String(c.data.name ?? c.id) }))
	]);
	const filtering = $derived(q !== '' || category !== '');
	const newHref = `${base}/shop/products/new`;
	/** The screen's one-line description is its guide's (#177), so the guide does not repeat it. */
	const intro = guideFor('/shop')?.why;

	const readOnly = useReadOnly();
</script>

{#if off}
	<PageHeader title={SHOP.products} />
	<EmptyState title={SHOP.off} icon="power" />
{:else if failure}
	<PageHeader title={SHOP.products} />
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !products}
	<PageHeader title={SHOP.products} description={intro} />
	<Skeleton lines={6} />
{:else}
	<PageHeader title={SHOP.products} description={intro}>
		{#snippet actions()}
			{#if categories.length}
				<Write><Button variant="primary" icon="plus" onclick={() => goto(newHref)}>{SHOP.newProduct}</Button></Write>
			{/if}
		{/snippet}
	</PageHeader>

	{#if products.length === 0 && !filtering}
		{#if categories.length === 0}
			<EmptyState title={readOnly() ? SHOP.emptyTitle : SHOP.needCategoryTitle} text={readOnly() ? undefined : SHOP.needCategoryText} icon="folder">
				{#snippet action()}
					<Write><Button variant="primary" icon="plus" onclick={() => goto(`${base}/shop/categories/new`)}>{SHOP.firstCategory}</Button></Write>
				{/snippet}
			</EmptyState>
		{:else}
			<EmptyState title={SHOP.emptyTitle} text={readOnly() ? undefined : SHOP.emptyText} icon="images">
				{#snippet action()}
					<Write><Button variant="primary" icon="plus" onclick={() => goto(newHref)}>{SHOP.firstProduct}</Button></Write>
				{/snippet}
			</EmptyState>
		{/if}
	{:else}
		<form class="filters" role="search" aria-label={SHOP.search} onsubmit={applyNow}>
			<TextField id="shop-search" type="search" label={SHOP.search} hint={SHOP.searchHint} bind:value={typed} oninput={onsearch} />
			<Select id="shop-category" label={SHOP.category} {options} bind:value={category} placeholder={SHOP.allCategories} />
		</form>

		{#if capped}<p class="count partial" role="note">{SHOP.capped(faDigits(products.length))}</p>{/if}

		{#if cards.length === 0}
			<EmptyState title={SHOP.noMatchTitle} text={SHOP.noMatchText} icon="search">
				{#snippet action()}<Button onclick={clearFilters}>{SHOP.clearFilters}</Button>{/snippet}
			</EmptyState>
		{:else}
			<p class="count" aria-live="polite">{countLine(cards.length, products.length)}</p>
			<ul class="grid" aria-label={SHOP.list}>
				{#each cards as c (c.id)}
					<li><PhotoCard title={c.title} href="{base}/shop/products/{encodeURIComponent(c.id)}" image={c.image} alt={c.alt} note={c.note} value={c.value} badges={c.badges} /></li>
				{/each}
			</ul>
		{/if}
	{/if}
{/if}

<style>
	.filters {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0 var(--space-gap-stack);
		max-inline-size: 40rem;
	}
	@media (min-width: 40rem) {
		.filters {
			grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
		}
	}
	.count {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	/* One card to a row on a phone: the photo first, the price never squeezed. */
	.grid {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-gap-stack);
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		list-style: none;
	}
	.grid > li {
		display: grid;
		min-inline-size: 0;
	}
	@media (min-width: 30rem) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(9.25rem, 1fr));
		}
	}
	@media (min-width: 48rem) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
		}
	}
</style>
