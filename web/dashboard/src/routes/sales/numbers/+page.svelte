<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, LoadState, PageHeader } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { LATIN } from '$lib/i18n';
	import { jalali, jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '../messages';
	import type { EntityInfo, EntityRow } from '$lib/types';
	import { crmInfo, enumLabels, listAll, siteTz } from '../../crm/data';
	import { shownStages, stageLabel } from '../../crm/logic';
	import { CRM } from '../../crm/messages';
	import { listPayments, stageHistory, type Payment, type StageChange } from '$lib/api/crm';
	import { DAYS, WEEKS, atStage, bySource, commercial, conversions, daily, lastDays, totals, weekly, type Known } from './logic';
	import { toman } from '../money';

	/**
	 * The sales numbers (#377): read-only counts from the CRM's activities and
	 * opportunities, worked out in the browser. Fine for hundreds of deals; past
	 * that it needs a read on the server.
	 */
	let info = $state<Record<string, EntityInfo> | null>(null);
	let off = $state(false);
	let failure = $state('');
	let noActivities = $state(false);
	let rows = $state<{ opps: EntityRow[]; activities: EntityRow[]; payments: Payment[] | null; history: { since: string; changes: StageChange[] } | null } | null>(null);
	let attempt = $state(0);

	async function load() {
		failure = '';
		try {
			const i = await crmInfo();
			if (!i) {
				off = true;
				return;
			}
			info = i;
			let missing = false;
			const [opps, activities, payments, history] = await Promise.all([
				listAll('crm_opportunity'),
				listAll('crm_activity').catch(() => {
					missing = true;
					return { items: [] as EntityRow[] };
				}),
				listPayments().then(
					(r) => r.payments,
					() => null
				),
				stageHistory().catch(() => null)
			]);
			rows = { opps: opps.items, activities: activities.items, payments, history };
			noActivities = missing;
		} catch (e) {
			failure = e instanceof Problem ? problemMessage(e) : NETWORK_ERROR;
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	const now = new Date();
	const tz = $derived(siteTz(info?.crm_opportunity));
	const days = $derived(rows ? daily(rows.activities, lastDays(now, tz, DAYS), tz) : []);
	const weeks = $derived(rows ? weekly(rows.activities, rows.opps, now, tz, WEEKS) : []);
	const sum = $derived(rows ? totals(rows.opps, days) : null);
	const com = $derived(rows ? commercial(rows.opps, noActivities ? null : rows.activities, rows.payments) : null);
	const nowAt = $derived(rows ? atStage(rows.opps) : null);
	const conv = $derived(rows?.history ? conversions(rows.history.changes) : null);
	const sources = $derived(rows ? bySource(rows.opps, rows.payments) : []);
	const sourceLabels = $derived(enumLabels(info?.crm_opportunity, 'acquisition_source'));
	const stageLabels = $derived(enumLabels(info?.crm_opportunity, 'stage'));
	const known = (v: Known) => (v === null ? SALES.unknown : faDigits(v));
	const n = (v: number) => faDigits(v);
</script>

<PageHeader title={SALES.numbersTitle} description={SALES.numbersIntro}>
	{#snippet actions()}
		<Button icon="phone" onclick={() => goto(`${base}/sales`)}>{SALES.backToDesk}</Button>
	{/snippet}
</PageHeader>

{#if off}
	<p class="note">{SALES.off}</p>
{:else}
	<LoadState value={sum && com ? { sum, com } : null} error={failure} onretry={() => void attempt++} lines={8}>
		{#snippet children({ sum, com })}
	{#if noActivities}<p class="note" role="status">{SALES.numbersNoActivities}</p>{/if}

	<section aria-labelledby="sales-commercial">
		<h2 id="sales-commercial">{SALES.commercialTitle}</h2>
		<dl class="tiles" data-testid="commercial">
			<div data-tile="paying"><dt>{SALES.cPaying}</dt><dd>{com.paying === null ? SALES.unknown : SALES.tileWonOf(com.paying, com.goal)}</dd></div>
			<div data-tile="collected"><dt>{SALES.collected}</dt><dd>{com.collectedRial === null ? SALES.unknown : toman(com.collectedRial)}</dd></div>
			<div data-tile="unverified"><dt>{SALES.paymentUnverified}</dt><dd>{known(com.unverified)}</dd></div>
			<div data-tile="qualified"><dt>{SALES.cQualified}</dt><dd>{n(com.qualified)}</dd></div>
			<div data-tile="conversations"><dt>{SALES.cConversations}</dt><dd>{known(com.conversations)}</dd></div>
			<div data-tile="demos-prepared"><dt>{SALES.cDemosPrepared}</dt><dd>{n(com.demosPrepared)}</dd></div>
			<div data-tile="demos-presented"><dt>{SALES.cDemosPresented}</dt><dd>{known(com.demosPresented)}</dd></div>
			<div data-tile="proposals"><dt>{SALES.cProposals}</dt><dd>{n(com.proposals)}</dd></div>
			<div data-tile="negotiations"><dt>{SALES.cNegotiations}</dt><dd>{n(com.negotiations)}</dd></div>
			<div data-tile="lost-count"><dt>{SALES.cLost}</dt><dd>{n(com.lost)}</dd></div>
		</dl>
		<h3 id="sales-lost-reasons">{SALES.lostReasonsTitle}</h3>
		{#if com.lostReasons.length === 0}
			<p class="note">{SALES.noLost}</p>
		{:else}
			<ul class="reasons" aria-labelledby="sales-lost-reasons" data-testid="lost-reasons">
				{#each com.lostReasons as r (r.reason)}
					<li><span class="count">{n(r.count)}</span> {r.reason || SALES.noReason}</li>
				{/each}
			</ul>
		{/if}
		<p class="note">{SALES.commercialBasis}</p>
		<h3 id="sales-legacy">{SALES.legacyTitle}</h3>
		{#if com.legacy.length === 0}
			<p class="note" data-testid="legacy-none">{SALES.legacyNone}</p>
		{:else}
			<ul class="reasons" aria-labelledby="sales-legacy" data-testid="legacy">
				{#each com.legacy as l (l.stage)}
					<li data-stage={l.stage}><span class="count">{n(l.count)}</span> {stageLabel(stageLabels, l.stage, CRM.legacyMark)}</li>
				{/each}
			</ul>
			<p class="note">{SALES.legacyBasis}</p>
		{/if}
	</section>

	{#if nowAt}
		<section aria-labelledby="sales-now">
			<h2 id="sales-now">{SALES.nowTitle}</h2>
			<ul class="reasons" data-testid="now-at">
				{#each shownStages((s) => nowAt[s]) as s (s)}
					<li data-stage={s}><span class="count">{n(nowAt[s])}</span> {stageLabel(stageLabels, s, CRM.legacyMark)}</li>
				{/each}
			</ul>
		</section>
	{/if}

	<section aria-labelledby="sales-conversion">
		<h2 id="sales-conversion">{SALES.conversionTitle}</h2>
		{#if !conv || !rows?.history}
			<p class="note" data-testid="conversion-unknown">{SALES.unknown}</p>
		{:else}
			<p class="note">{SALES.conversionBasis(jalali(rows.history.since))}</p>
			<ul class="reasons" data-testid="conversion">
				{#each conv as c (c.from)}
					<li data-step={c.from}>
						{stageLabel(stageLabels, c.from, CRM.legacyMark)} {LATIN ? '→' : '←'} {stageLabel(stageLabels, c.to, CRM.legacyMark)}:
						<span class="count">{c.entered === 0 ? SALES.unknown : SALES.conversionOf(c.moved, c.entered)}</span>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	{#if info?.crm_opportunity?.schema.properties?.acquisition_source}
		<section aria-labelledby="sales-sources">
			<h2 id="sales-sources">{SALES.sourceTitle}</h2>
			<ul class="reasons" data-testid="sources">
				{#each sources as r (r.source)}
					<li data-source={r.source}>{sourceLabels[r.source] ?? r.source}: {SALES.sourceLine(r.deals, r.paying)}</li>
				{/each}
			</ul>
		</section>
	{/if}

	<h2>{SALES.activityTitle}</h2>
	<dl class="tiles" data-testid="tiles">
		<div data-tile="won"><dt>{SALES.tileWon}</dt><dd>{n(sum.won)}</dd></div>
		<div data-tile="won-value"><dt>{SALES.tileWonValue}</dt><dd>{toman(sum.wonValueRial)}</dd></div>
		<div data-tile="open"><dt>{SALES.tileOpen}</dt><dd>{n(sum.open)}</dd></div>
		<div data-tile="demo"><dt>{SALES.tileDemo}</dt><dd>{n(sum.withDemo)}</dd></div>
		<div data-tile="lost"><dt>{SALES.tileLost}</dt><dd>{n(sum.lost)}</dd></div>
		<div data-tile="contacts"><dt>{SALES.tileContacts(DAYS)}</dt><dd>{noActivities ? SALES.unknown : n(sum.contacts)}</dd></div>
		<div data-tile="reply-rate">
			<dt>{SALES.tileReplyRate(DAYS)}</dt>
			<dd>{noActivities ? SALES.unknown : sum.replyRate === null ? SALES.noMessages : SALES.percent(sum.replyRate)}</dd>
		</div>
	</dl>

	<section aria-labelledby="sales-daily">
		<h2 id="sales-daily">{SALES.dailyTitle(DAYS)}</h2>
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="table-wrap scrolls" role="group" aria-labelledby="sales-daily" tabindex="0">
			<table data-testid="daily">
				<thead>
					<tr>
						<th scope="col">{SALES.colDay}</th>
						<th scope="col">{SALES.colCalls}</th>
						<th scope="col">{SALES.colMessages}</th>
						<th scope="col">{SALES.colReplies}</th>
						<th scope="col">{SALES.colDemos}</th>
					</tr>
				</thead>
				<tbody>
					{#each [...days].reverse() as d (d.day)}
						<tr data-day={d.day}>
							<th scope="row">{jalaliDay(d.day)}</th>
							<td>{n(d.calls)}</td>
							<td>{n(d.messages)}</td>
							<td>{n(d.replies)}</td>
							<td>{n(d.demos)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>

	<section aria-labelledby="sales-weekly">
		<h2 id="sales-weekly">{SALES.weeklyTitle(WEEKS)}</h2>
		<!-- Scrolls inside itself on a phone, so it must be reachable by keyboard. -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="table-wrap scrolls" role="region" aria-label={SALES.weeklyTable} tabindex="0">
			<table data-testid="weekly">
				<thead>
					<tr>
						<th scope="col">{SALES.colWeek}</th>
						<th scope="col">{SALES.colCalls}</th>
						<th scope="col">{SALES.colMessages}</th>
						<th scope="col">{SALES.colReplies}</th>
						<th scope="col">{SALES.colDemos}</th>
						<th scope="col">{SALES.colWon}</th>
					</tr>
				</thead>
				<tbody>
					{#each [...weeks].reverse() as w (w.week)}
						<tr data-week={w.week}>
							<th scope="row">{jalaliDay(w.week)}</th>
							<td>{n(w.calls)}</td>
							<td>{n(w.messages)}</td>
							<td>{n(w.replies)}</td>
							<td>{n(w.demos)}</td>
							<td>{n(w.won)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>

	<p class="note">{SALES.numbersLimit}</p>
		{/snippet}
	</LoadState>
{/if}

<style>
	.note {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.tiles {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
		gap: var(--space-gap-stack);
		margin: 0 0 var(--space-gap-section);
	}
	.tiles div {
		padding: 0.6rem var(--space-inset-card);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border-default);
		border-radius: var(--radius-card);
	}
	.tiles dt {
		font-size: var(--font-size-sm);
		color: var(--color-text-muted);
	}
	.tiles dd {
		margin: 0;
		font-size: var(--font-size-lg);
		font-weight: 600;
	}
	section {
		margin-block-end: var(--space-gap-section);
	}
	h2 {
		margin: 0 0 var(--space-gap-stack);
		font-size: var(--font-size-lg);
	}
	h3 {
		margin: 0 0 0.4rem;
		font-size: var(--font-size-md);
	}
	.reasons {
		margin: 0 0 var(--space-gap-stack);
		padding: 0;
		list-style: none;
		display: grid;
		gap: 0.3rem;
	}
	.reasons .count {
		display: inline-block;
		min-inline-size: 2rem;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}
	.table-wrap {
		overflow-x: auto;
	}
	/* A shadow at an edge says there is more that way; the cover at each end
	   of the content hides it once that end is reached. */
	.scrolls {
		background:
			linear-gradient(to right, var(--color-surface-default) 30%, transparent) left / 2.5rem 100% local no-repeat,
			linear-gradient(to left, var(--color-surface-default) 30%, transparent) right / 2.5rem 100% local no-repeat,
			radial-gradient(farthest-side at left, var(--color-border-strong), transparent) left / 0.9rem 100% scroll no-repeat,
			radial-gradient(farthest-side at right, var(--color-border-strong), transparent) right / 0.9rem 100% scroll no-repeat;
	}
	.scrolls:focus-visible {
		outline: 2px solid var(--color-focus-ring);
		outline-offset: 2px;
	}
	.scrolls tbody th,
	.scrolls thead th:first-child {
		position: sticky;
		inset-inline-start: 0;
		background: var(--color-surface-default);
	}
	table {
		inline-size: 100%;
		border-collapse: collapse;
		font-size: var(--font-size-sm);
		font-variant-numeric: tabular-nums;
	}
	th,
	td {
		padding: 0.45rem 0.6rem;
		text-align: start;
		white-space: nowrap;
		border-block-end: 1px solid var(--color-border-default);
	}
	thead th {
		color: var(--color-text-muted);
		font-weight: 600;
	}
	tbody th {
		font-weight: 400;
	}
</style>
