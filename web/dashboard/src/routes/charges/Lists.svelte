<script lang="ts">
	import { base } from '$app/paths';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { EmptyState, ErrorPanel, Link, PageHeader, Select, Skeleton } from '$lib/components';
	import { fill, SCREENS, type ScreenName } from '$lib/screens';
	import { apiReads } from '$lib/view/apiReads';
	import ViewTree from '$lib/view/ViewTree.svelte';
	import type { EntityRow } from '$lib/types';
	import { listUpTo } from '../shop/data';
	import { GUIDE_LINK } from './guideLink';
	import { message, monthOptions, thisMonth } from './logic';
	import { CHARGES } from './messages';

	/**
	 * The rent screens from their documents: lists and sums, no button that
	 * writes. The building and the month are the screen's own choice; they stay
	 * in the address, and the links between the three carry them.
	 */
	let { screen }: { screen: Extract<ScreenName, `charges-${string}`> } = $props();

	let buildings = $state<EntityRow[] | null>(null);
	let failure = $state('');
	let attempt = $state(0);
	$effect(() => {
		void attempt;
		failure = '';
		listUpTo('charges_building').then(
			(b) => (buildings = b.items),
			(e) => (failure = message(e))
		);
	});

	const months = monthOptions();
	const asked = (name: string, known: { value: string }[]) => {
		const v = page.url?.searchParams.get(name);
		return known.some((k) => k.value === v) ? v! : undefined;
	};
	const choices = $derived((buildings ?? []).map((b) => ({ value: b.id, label: String(b.data.title ?? b.id) })));
	const building = $derived(asked('building', choices) ?? choices[0]?.value ?? '');
	const month = $derived(asked('month', months) ?? thisMonth());
	const query = $derived(`?${new URLSearchParams({ building, month })}`);
	const choose = (what: { building?: string; month?: string }) =>
		void goto(`?${new URLSearchParams({ building, month, ...what })}`, { replaceState: true, keepFocus: true, noScroll: true });
</script>

{#snippet choosing()}
	<p><Link href={`${base}/guide/rent`}>{GUIDE_LINK.firstMonth}</Link></p>
	<div class="filters">
		{#if choices.length > 1}
			<Select id="charges-building" label={CHARGES.building} value={building} options={choices} onchange={(v: string) => choose({ building: v })} />
		{/if}
		<Select id="charges-month" label={CHARGES.month} value={month} options={months} onchange={(v: string) => choose({ month: v })} />
	</div>
{/snippet}

{#if building}
	{#key query}
		<ViewTree root={fill(SCREENS[screen], { query })} reads={apiReads({ chosen: { building, month } })} choices={choosing} />
	{/key}
{:else}
	<PageHeader title={CHARGES.title} />
	{#if failure}
		<ErrorPanel message={failure} onretry={() => void attempt++} />
	{:else if buildings === null}
		<Skeleton />
	{:else}
		<p><Link href={`${base}/guide/rent`}>{GUIDE_LINK.firstMonth}</Link></p>
		<EmptyState title={CHARGES.noBuilding} text={CHARGES.noBuildingText} icon="empty">
			{#snippet action()}<Link href={`${base}/e/charges_building/new`}>{CHARGES.addBuilding}</Link>{/snippet}
		</EmptyState>
	{/if}
{/if}

<style>
	.filters {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-gap-inline);
		margin-block-end: var(--space-gap-stack);
	}
</style>
