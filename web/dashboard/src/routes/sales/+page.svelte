<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Badge, Button, EmptyState, ErrorPanel, Ltr, PageHeader, Select, Skeleton, TextField, Toggle, toasts } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { jalali } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import { crmInfo, enumLabels, listAll, siteTz } from '../crm/data';
	import { shownStages, stageChoices, stageLabel, type Stage } from '../crm/logic';
	import { toman } from './money';
	import { CRM } from '../crm/messages';
	import { closedBusinesses, listPayments, type Payment } from '$lib/api/crm';
	import { NO_FILTERS, deals, distinct, matches, missingOwnerOrAction, sortDeals, stageCounts, todayList, type Deal, type Filters } from './logic';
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
	let rows = $state<{ opps: EntityRow[]; businesses: EntityRow[]; activities: EntityRow[]; payments: Payment[] | null; contacts: EntityRow[] | null; closed: string[] } | null>(null);
	let attempt = $state(0);
	let filters = $state<Filters>({ ...NO_FILTERS });
	let editing = $state<Deal | null>(null);
	let editOpen = $state(false);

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
			// Who must not be called: without it the desk offers no one.
			const [opps, businesses, activities, payments, contacts, closed] = await Promise.all([
				listAll('crm_opportunity'),
				side('crm_business', SALES.businessesFailed, missing),
				side('crm_activity', SALES.activitiesFailed, missing),
				paid,
				people,
				closedBusinesses()
			]);
			rows = { opps: opps.items, businesses, activities, payments, contacts, closed };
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
	const all = $derived<Deal[] | null>(rows ? deals(rows.opps, rows.businesses, rows.activities, now, tz, rows.payments, rows.contacts, new Set(rows.closed)) : null);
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
</script>

<PageHeader title={SALES.title} description={SALES.intro}>
	{#snippet actions()}
		<Button icon="chart" onclick={() => goto(`${base}/sales/numbers`)}>{SALES.numbersAction}</Button>
		<Button icon="columns" onclick={() => goto(`${base}/crm`)}>{SALES.pipelineAction}</Button>
		<Button icon="table" onclick={() => goto(`${base}/crm/import`)}>{SALES.importAction}</Button>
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
		{#snippet action()}<Button variant="primary" onclick={() => goto(`${base}/crm/import`)}>{SALES.importAction}</Button>{/snippet}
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
	</div>

	<p class="summary" data-testid="shown">
		{SALES.shown(shown.length, all.length)}
		{#if filtered}<Button variant="quiet" onclick={() => (filters = { ...NO_FILTERS })}>{SALES.clear}</Button>{/if}
	</p>

	{#if shown.length === 0}
		<p class="note">{SALES.noMatch}</p>
	{:else}
		<div class="table-wrap">
			<table data-testid="deals">
				<thead>
					<tr>
						<th scope="col">{SALES.colBusiness}</th>
						<th scope="col">{SALES.colCity}</th>
						<th scope="col">{SALES.colPhone}</th>
						<th scope="col">{SALES.colStage}</th>
						{#if hasOwnerFields}<th scope="col">{SALES.colOwner}</th>{/if}
						<th scope="col">{SALES.colFollowUp}</th>
						<th scope="col">{SALES.colLast}</th>
						<th scope="col">{SALES.colDemo}</th>
						<th scope="col">{SALES.colValue}</th>
						<th scope="col">{SALES.colEdit}</th>
					</tr>
				</thead>
				<tbody>
					{#each shown as d (d.id)}
						<tr data-testid="deal" data-stage={d.stage}>
							<th scope="row">
								<a href="{base}/e/crm_opportunity/{encodeURIComponent(d.id)}">{d.business || d.title}</a>
								{#if d.business && d.title}<span class="sub">{d.title}</span>{/if}
								{#if d.category}<span class="sub">{tradeName(d.category)}</span>{/if}
								<!-- On a phone the stage column is off screen; it is said here instead. -->
								<span class="sub phone-stage" data-testid="phone-stage">{stageLabel(stageLabels, d.stage, CRM.legacyMark)}</span>
								{#if d.unverified}<span class="phone-stage"><Badge tone="warning">{SALES.unverified}</Badge></span>{/if}
								<span class="phone-stage"><Button variant="quiet" onclick={() => edited(d)}>{SALES.why}</Button></span>
							</th>
							<td>{d.city || SALES.none}</td>
							<td>
								{#if d.doNotContact}
									<Badge tone="danger">{SALES.noContact}</Badge>
								{:else if d.phone}
									<a href="tel:{d.phone}"><Ltr text={d.phone} /></a>
								{:else}
									{SALES.none}
								{/if}
							</td>
							<td>
								{stageLabel(stageLabels, d.stage, CRM.legacyMark)}
								{#if d.unverified}<Badge tone="warning">{SALES.unverified}</Badge>{/if}
								{#if d.stale}<Badge tone="warning">{SALES.stale}</Badge>{/if}
							</td>
							{#if hasOwnerFields}
								<td class="wrap" data-testid="owner-cell">
									{#if d.owner}<Ltr text={d.owner} />{:else if missingOwnerOrAction(d)}<Badge tone="warning">{SALES.noOwner}</Badge>{:else}{SALES.none}{/if}
									{#if d.step !== 'none'}<span class="sub" data-testid="step">{stepLabels[d.step] ?? d.step}</span>{/if}
									{#if d.nextAction}<span class="sub">{d.nextAction}</span>{:else if missingOwnerOrAction(d)}<Badge tone="warning">{SALES.noNextAction}</Badge>{/if}
								</td>
							{/if}
							<td>
								{#if d.followUp}
									{jalali(d.followUp)}
									{#if d.due === 'overdue'}<Badge tone="warning">{SALES.overdue}</Badge>{/if}
									{#if d.due === 'today'}<Badge tone="info">{SALES.today}</Badge>{/if}
								{:else}
									{SALES.none}
								{/if}
							</td>
							<td>
								{#if d.last}
									{kindLabels[d.last.kind] ?? d.last.kind}
									<span class="sub">{jalali(d.last.at)}</span>
								{:else}
									{SALES.none}
								{/if}
							</td>
							<td>{d.hasDemo ? SALES.hasDemo : SALES.none}</td>
							<td>{money(d.valueRial)}</td>
							<td>
								<Button
									variant="quiet"
									icon="pencil"
									onclick={() => edited(d)}>{SALES.edit}</Button
								>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
{/if}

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
			ondone={(title, said) => {
				toasts.show(said ?? SALES.saved(title), 'success');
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
		padding: 0.5rem 0.6rem;
		text-align: start;
		vertical-align: top;
		white-space: nowrap;
		border-block-end: 1px solid var(--color-border-default);
	}
	thead th {
		color: var(--color-text-muted);
		font-weight: 600;
		white-space: nowrap;
	}
	tbody th {
		font-weight: 600;
		min-inline-size: 11rem;
		white-space: normal;
	}
	.phone-stage {
		display: none;
	}
	@media (max-width: 40rem) {
		.phone-stage {
			display: block;
			font-weight: 600;
		}
	}
	td.wrap {
		white-space: normal;
		min-inline-size: 10rem;
	}
	tbody th a,
	td a {
		color: inherit;
	}
</style>
