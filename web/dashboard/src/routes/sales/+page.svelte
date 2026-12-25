<script lang="ts">
	import { tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { may } from '$lib/session.svelte';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, Button, EmptyState, ErrorPanel, Ltr, PageHeader, Select, Skeleton, TextField, Toggle, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali, jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import { crmInfo, enumLabels, listAll, siteTz } from '../crm/data';
	import { dayIn, shownStages, stageChoices, stageLabel, type Stage } from '../crm/logic';
	import { toman } from './money';
	import { CRM } from '../crm/messages';
	import { closedBusinesses, listPayments, offerStates, type OfferState, type Payment } from '$lib/api/crm';
	import { NO_FILTERS, deals, distinct, matches, missingOwnerOrAction, sortDeals, stageCounts, stepOff, todayList, type Deal, type Filters } from './logic';
	import { SALES } from '$lib/messages/sales';
	import RowDialog from './RowDialog.svelte';
	import TodayList from './Today.svelte';

	/**
	 * Every deal in one table (#377). A row's stage and next follow-up are
	 * changed in a dialog, as one update of the opportunity; everything else is
	 * changed on the deal's own form or in the pipeline.
	 */
	let info = $state<Record<string, EntityInfo> | null>(null);
	let off = $state(false);
	let failure = $state('');
	let notes = $state<string[]>([]);
	let rows = $state<{ opps: EntityRow[]; businesses: EntityRow[]; activities: EntityRow[]; payments: Payment[] | null; contacts: EntityRow[] | null; offers: OfferState[] | null; closed: string[] } | null>(null);
	let attempt = $state(0);
	let filters = $state<Filters>({ ...NO_FILTERS });
	let editing = $state<Deal | null>(null);
	let editOpen = $state(false);

	/** A phone gets a card per deal, a few at a time, instead of the table. */
	// Read at once: a phone must not be shown the table first.
	const query = typeof matchMedia === 'function' ? matchMedia('(max-width: 40rem)') : null;
	let narrow = $state(query?.matches ?? false);
	$effect(() => {
		if (!query) return;
		const set = () => (narrow = query.matches);
		set();
		query.addEventListener('change', set);
		return () => query.removeEventListener('change', set);
	});
	const CARDS = 10;
	let cards = $state(CARDS);
	/** The deal just edited: its card stays on the screen wherever the new order puts it. */
	let kept = $state('');
	/** What the last «next ten» added, for a screen reader. */
	let said = $state('');
	let list = $state<HTMLUListElement>();

	const message = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	/** A side read: the table still shows without it, with a note saying what is missing. */
	async function side(type: string, note: string, out: string[]): Promise<EntityRow[]> {
		try {
			return (await listAll(type)).items;
		} catch {
			out.push(note);
			return [];
		}
	}

	async function load() {
		failure = '';
		try {
			const i = await crmInfo();
			if (!i) {
				off = true;
				return;
			}
			info = i;
			const missing: string[] = [];
			const paid = listPayments().then(
				(r) => r.payments,
				() => {
					missing.push(SALES.paymentsFailed);
					return null;
				}
			);
			// Without the contacts the dialog simply does not say a person's name is missing.
			const people = listAll('crm_contact').then(
				(r) => r.items,
				() => null
			);
			// Without the offers a step is shown as stored.
			const offered = offerStates().then(
				(r) => r?.offers ?? null,
				() => null
			);
			// Who must not be called: without it the desk offers no one.
			const [opps, businesses, activities, payments, contacts, offers, closed] = await Promise.all([
				listAll('crm_opportunity'),
				side('crm_business', SALES.businessesFailed, missing),
				side('crm_activity', SALES.activitiesFailed, missing),
				paid,
				people,
				offered,
				closedBusinesses()
			]);
			rows = { opps: opps.items, businesses, activities, payments, contacts, offers, closed };
			notes = missing;
		} catch (e) {
			failure = message(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	const now = new Date();
	const stageLabels = $derived(enumLabels(info?.crm_opportunity, 'stage'));
	const kindLabels = $derived(enumLabels(info?.crm_activity, 'kind'));
	const tz = $derived(siteTz(info?.crm_opportunity));
	const tradeName = (c: string) => SALES.trades[c] ?? c;
	const all = $derived<Deal[] | null>(rows ? deals(rows.opps, rows.businesses, rows.activities, now, tz, rows.payments, rows.contacts, new Set(rows.closed), rows.offers) : null);
	// The stage chips count what the other filters leave, so a chip never promises rows it cannot show.
	const beforeStage = $derived(all ? all.filter((d) => matches(d, { ...filters, stage: '' })) : []);
	const counts = $derived(stageCounts(beforeStage));
	const shown = $derived(sortDeals(beforeStage.filter((d) => !filters.stage || d.stage === filters.stage)));
	const cityOptions = $derived([{ value: '', label: SALES.allCities }, ...distinct(all ?? [], 'city').map((c) => ({ value: c, label: c }))]);
	const categoryOptions = $derived([
		{ value: '', label: SALES.allCategories },
		...distinct(all ?? [], 'category').map((c) => ({ value: c, label: tradeName(c) }))
	]);
	const filtered = $derived(filters.stage !== '' || filters.city !== '' || filters.category !== '' || filters.query.trim() !== '' || filters.dueOnly || filters.gapsOnly);
	// The two fields exist on a site once its CRM has them; until then they are neither shown nor written.
	const hasOwnerFields = $derived(Boolean(info?.crm_opportunity?.schema.properties?.owner && info?.crm_opportunity?.schema.properties?.next_action));

	const stepLabels = $derived(enumLabels(info?.crm_opportunity, 'next_step'));
	const edited = (d: Deal) => {
		editing = d;
		editOpen = true;
	};

	const money = (rial: number | null) =>
		rial === null ? SALES.none : toman(rial);
	const pick = (s: Stage | '') => (filters.stage = filters.stage === s ? '' : s);
	$effect(() => {
		void Object.values(filters);
		cards = CARDS;
		kept = said = '';
	});
	const limit = $derived(Math.max(cards, shown.findIndex((d) => d.id === kept) + 1));

	/** Ten more cards, with the focus on the first of them: the button may be gone. */
	async function more() {
		const first = limit;
		cards = first + CARDS;
		const now = Math.min(cards, shown.length);
		said = SALES.moreShown(now - first, now, shown.length);
		await tick();
		list?.querySelectorAll<HTMLElement>('a.name')[first]?.focus();
	}
</script>

<PageHeader title={SALES.title} description={SALES.intro}>
	{#snippet actions()}
		<Button icon="chart" onclick={() => goto(`${base}/sales/numbers`)}>{SALES.numbersAction}</Button>
		<Button icon="columns" onclick={() => goto(`${base}/crm`)}>{SALES.pipelineAction}</Button>
		{#if may('crm:manage')}<Button icon="table" onclick={() => goto(`${base}/crm/import`)}>{SALES.importAction}</Button>{/if}
	{/snippet}
</PageHeader>

{#if off}
	<p class="note">{SALES.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !all}
	<Skeleton lines={8} />
{:else if all.length === 0}
	<EmptyState title={SALES.empty} text={SALES.emptyText} icon="phone">
		{#snippet action()}{#if may('crm:manage')}<Button variant="primary" onclick={() => goto(`${base}/crm/import`)}>{SALES.importAction}</Button>{/if}{/snippet}
	</EmptyState>
{:else}
	{#each notes as note (note)}
		<p class="note" role="status">{note}</p>
	{/each}

	<!-- Without the activities an answered business would look new: no list then. -->
	{#if !notes.includes(SALES.activitiesFailed) && !notes.includes(SALES.businessesFailed)}
		<TodayList items={todayList(all)} {tz} {tradeName} onopen={edited} />
	{/if}

	<div class="stages" role="group" aria-label={SALES.colStage} data-testid="stage-chips">
		<button type="button" class="chip" aria-pressed={filters.stage === ''} onclick={() => pick('')}>
			{SALES.all} <span class="count">{faDigits(beforeStage.length)}</span>
		</button>
		{#each shownStages((s) => counts[s]) as s (s)}
			<button type="button" class="chip" aria-pressed={filters.stage === s} data-stage={s} onclick={() => pick(s)}>
				{stageLabel(stageLabels, s, CRM.legacyMark)} <span class="count">{faDigits(counts[s])}</span>
			</button>
		{/each}
	</div>

	<div class="filters">
		<TextField id="sales-search" label={SALES.search} type="search" hint={SALES.searchHint} bind:value={filters.query} />
		{#if narrow}
			<details class="more">
				<summary>{SALES.moreFilters}</summary>
				<div class="filters">{@render moreFilters()}</div>
			</details>
		{:else}
			{@render moreFilters()}
		{/if}
	</div>

	<p class="summary" data-testid="shown">
		{SALES.shown(shown.length, all.length)}
		{#if narrow && shown.length > limit}<span>· {SALES.onScreen(limit)}</span>{/if}
		{#if filtered}<Button variant="quiet" onclick={() => (filters = { ...NO_FILTERS })}>{SALES.clear}</Button>{/if}
	</p>

	{#if shown.length === 0}
		<p class="note">{SALES.noMatch}</p>
	{:else if narrow}
		<ul class="cards" data-testid="deals" bind:this={list}>
			{#each shown.slice(0, limit) as d (d.id)}
				<li class="card" data-testid="deal" data-stage={d.stage}>
					<div class="top">
						<div class="who">{@render business(d, false)}</div>
						<div class="at" data-testid="phone-stage">{@render stage(d)}</div>
					</div>
					<div class="todo" data-testid={hasOwnerFields ? 'owner-cell' : undefined}>{@render plan(d)}</div>
					{#if d.last || d.valueRial !== null}
						<p class="line">{#if d.last}{@render last(d)}{/if}{#if d.last && d.valueRial !== null}{' · '}{/if}{#if d.valueRial !== null}{SALES.colValue}: {money(d.valueRial)}{/if}</p>
					{/if}
					<div class="foot">
						{@render phone(d)}
						<Button aria-label={SALES.whyFor(d.business || d.title)} onclick={() => edited(d)}>{SALES.why}</Button>
					</div>
				</li>
			{/each}
		</ul>
		{#if shown.length > limit}
			<div class="next"><Button onclick={more}>{SALES.moreRows(Math.min(CARDS, shown.length - limit), shown.length - limit)}</Button></div>
		{/if}
		<p class="kit-visually-hidden" aria-live="polite" data-testid="more-said">{said}</p>
	{:else}
		<div class="table-wrap">
			<table data-testid="deals">
				<thead>
					<tr>
						<th scope="col">{SALES.colBusiness}</th>
						<th scope="col">{SALES.colStage}</th>
						<th scope="col">{hasOwnerFields ? SALES.colOwner : SALES.colFollowUp}</th>
						<th scope="col">{SALES.colLast}</th>
						<th scope="col">{SALES.colValue}</th>
						<th scope="col">{SALES.colEdit}</th>
					</tr>
				</thead>
				<tbody>
					{#each shown as d (d.id)}
						<tr data-testid="deal" data-stage={d.stage}>
							<th scope="row">{@render business(d, true)}</th>
							<td>{@render stage(d)}</td>
							<td class="plan" data-testid={hasOwnerFields ? 'owner-cell' : undefined}>{@render plan(d)}</td>
							<td>{@render last(d)}</td>
							<td class="keep">{money(d.valueRial)}</td>
							<td class="keep"><Button variant="quiet" icon="pencil" onclick={() => edited(d)}>{SALES.edit}</Button></td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
{/if}

{#snippet moreFilters()}
		<Select id="sales-city" label={SALES.city} options={cityOptions} placeholder={SALES.allCities} bind:value={filters.city} />
		<Select
			id="sales-category"
			label={SALES.category}
			options={categoryOptions}
			placeholder={SALES.allCategories}
			bind:value={filters.category}
		/>
		<Toggle id="sales-due" label={SALES.dueOnly} showState={false} bind:checked={filters.dueOnly} />
		{#if hasOwnerFields}<Toggle id="sales-gaps" label={SALES.gapsOnly} showState={false} bind:checked={filters.gapsOnly} />{/if}
{/snippet}

<!-- A card puts the number at its foot, beside the button. -->
{#snippet business(d: Deal, withPhone: boolean)}
	<a class="name" href="{base}/e/crm_opportunity/{encodeURIComponent(d.id)}">{d.business || d.title}</a>
	{#if d.business && d.title}<span class="sub">{d.title}</span>{/if}
	{#if d.category || d.city}<span class="sub">{[d.category && tradeName(d.category), d.city].filter(Boolean).join(' · ')}</span>{/if}
	{#if withPhone}<span class="sub">{@render phone(d)}</span>{/if}
{/snippet}

{#snippet phone(d: Deal)}
	{#if d.doNotContact}
		<Badge tone="danger">{SALES.noContact}</Badge>
	{:else if d.phone}
		<a class="tel" href="tel:{d.phone}"><Ltr text={d.phone} /></a>
	{/if}
{/snippet}

{#snippet stage(d: Deal)}
	{stageLabel(stageLabels, d.stage, CRM.legacyMark)}
	{#if d.hasDemo}<Badge tone="info">{SALES.colDemo}</Badge>{/if}
	{#if d.unverified}<Badge tone="warning">{SALES.unverified}</Badge>{/if}
	{#if d.stale}<Badge tone="warning">{SALES.stale}</Badge>{/if}
{/snippet}

<!-- Who has it, what happens next and when. -->
{#snippet plan(d: Deal)}
	{#if hasOwnerFields}
		{#if d.owner}<Ltr text={d.owner} />{:else if missingOwnerOrAction(d)}<Badge tone="warning">{SALES.noOwner}</Badge>{/if}
		{#if d.step !== 'none'}
										{@const off = stepOff(d.step, d.offer === undefined ? undefined : (d.offer?.state ?? null))}
										<span class="sub" data-testid="step">{off ? SALES.offer.stepOffLine(stepLabels[d.step] ?? d.step, SALES.offer.stepOff[off]) : (stepLabels[d.step] ?? d.step)}</span>
									{/if}
									{#if d.offer?.sentAt}<span class="sub" data-testid="offer-sent">{SALES.offer.sent(jalaliDay(dayIn(new Date(d.offer.sentAt), tz)), d.offer.sentBy ?? SALES.none)}</span>{/if}
		{#if d.nextAction}<span class="sub">{d.nextAction}</span>{:else if missingOwnerOrAction(d)}<Badge tone="warning">{SALES.noNextAction}</Badge>{/if}
	{/if}
	{#if d.followUp}
		<span class="sub">
			{jalali(d.followUp)}
			{#if d.due === 'overdue'}<Badge tone="warning">{SALES.overdue}</Badge>{/if}
			{#if d.due === 'today'}<Badge tone="info">{SALES.today}</Badge>{/if}
		</span>
	{:else if !hasOwnerFields}
		{SALES.none}
	{/if}
{/snippet}

{#snippet last(d: Deal)}
	{#if d.last}
		{kindLabels[d.last.kind] ?? d.last.kind}
		<span class="when">{jalali(d.last.at)}</span>
	{:else}
		{SALES.none}
	{/if}
{/snippet}

{#if editing}
	{#key editing.id + ':' + editing.row.version}
		<RowDialog
			bind:open={editOpen}
			deal={editing}
			stages={stageChoices(stageLabels, editing.stage, CRM.legacyMark)}
			ownerFields={hasOwnerFields}
			sources={Object.entries(enumLabels(info?.crm_opportunity, 'acquisition_source')).map(([value, label]) => ({ value, label }))}
			steps={Object.entries(stepLabels).map(([value, label]) => ({ value, label }))}
			foundBy={enumLabels(info?.crm_business, 'source')}
			{tz}
			onchange={() => attempt++}
			ondone={(title, said) => {
				toasts.show(said ?? SALES.saved(title), 'success');
				kept = editing?.id ?? '';
				attempt++;
			}}
		/>
	{/key}
{/if}

<style>
	.note,
	.summary,
	.sub {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.summary {
		display: flex;
		align-items: center;
		gap: var(--space-gap-stack);
		margin: 0 0 var(--space-gap-stack);
	}
	.sub {
		display: block;
		font-weight: 400;
	}
	.stages {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
		margin-block-end: var(--space-gap-stack);
	}
	.chip {
		min-block-size: var(--size-touch);
		padding: 0.3rem 0.8rem;
		font: inherit;
		font-size: var(--font-size-sm);
		color: var(--color-text-default);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		cursor: pointer;
	}
	.chip[aria-pressed='true'] {
		border-color: var(--color-accent-default);
		background: var(--color-surface-selected);
		font-weight: 600;
	}
	.chip:focus-visible {
		outline: 2px solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.count {
		color: var(--color-text-muted);
	}
	.filters {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
		gap: var(--space-gap-stack);
		align-items: end;
		margin-block-end: var(--space-gap-stack);
	}
	.table-wrap {
		overflow-x: auto;
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
	}
	th,
	td {
		padding: 0.5rem 0.4rem;
		text-align: start;
		vertical-align: top;
		border-block-end: 1px solid var(--color-border-default);
	}
	thead th {
		color: var(--color-text-muted);
		font-weight: 600;
		white-space: nowrap;
	}
	tbody th {
		font-weight: 600;
	}
	td.keep,
	.when {
		white-space: nowrap;
	}
	td .when {
		display: block;
		color: var(--color-text-muted);
	}
	td.plan {
		min-inline-size: 8rem;
	}
	.name,
	.sub a {
		color: inherit;
	}
	.sub {
		display: block;
		font-weight: 400;
	}
	.cards {
		display: grid;
		gap: var(--space-gap-inline);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.card {
		display: grid;
		gap: var(--space-gap-inline);
		padding: var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
		font-size: var(--font-size-sm);
		overflow-wrap: anywhere;
	}
	.top {
		display: flex;
		justify-content: space-between;
		align-items: start;
		gap: var(--space-gap-stack);
	}
	.who {
		flex: 1 1 60%;
		min-inline-size: 0;
		font-weight: 600;
	}
	.at {
		text-align: end;
	}
	/* A thumb's height for the number; the name above it stays its own target. */
	.card .tel {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-touch);
	}
	/* Owner, next step and date run on as one paragraph on a card. */
	.todo .sub {
		display: inline;
	}
	.todo .sub::before {
		content: ' · ';
	}
	/* Nothing to separate from when the card has no owner. */
	.todo > .sub:first-child::before {
		content: none;
	}
	.foot {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-gap-stack);
	}
	.foot > :global(:last-child) {
		margin-inline-start: auto;
	}
	.line {
		margin: 0;
		color: var(--color-text-muted);
	}
	.next {
		display: grid;
		margin-block-start: var(--space-gap-stack);
	}
	.more {
		grid-column: 1 / -1;
	}
	.more summary {
		min-block-size: var(--size-touch);
		display: list-item;
		align-content: center;
		cursor: pointer;
	}
	/* One row of stages on a phone, scrolled sideways, not six lines of them. */
	@media (max-width: 40rem) {
		.stages {
			flex-wrap: nowrap;
			overflow-x: auto;
			/* Room for a focused stage's outline: a scrolling row clips it. */
			padding: 4px;
		}
		.chip {
			flex: none;
		}
	}
</style>
