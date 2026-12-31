<script lang="ts">
	import { goto } from '$app/navigation';
	import { base } from '$app/paths';
	import { NETWORK_ERROR, Problem } from '$lib/api';
	import { Button, ErrorPanel, PageHeader, Skeleton } from '$lib/components';
	import { faDigits } from '$lib/components/digits';
	import { screenRead } from '$lib/api/reads';
	import { jalali, jalaliDay } from '$lib/jalali';
	import { problemMessage } from '$lib/messages';
	import { SALES } from '../messages';
	import type { EntityInfo } from '$lib/types';
	import { crmInfo, enumLabels } from '../../crm/data';
	import { shownStages, stageLabel } from '../../crm/logic';
	import { CRM } from '../../crm/messages';
	import { DAYS, WEEKS } from './logic';
	import type { ActivityNumbers, DealNumbers } from './reads';
	import { toman } from '../money';

	/**
	 * The sales numbers (#377): read-only counts the CRM makes on the server, in
	 * two reads, one by the right on deals and one by the right on activities. A
	 * person who holds one of them sees that part.
	 */
	let info = $state<Record<string, EntityInfo> | null>(null);
	let off = $state(false);
	let failure = $state('');
	// The deals could not be read: the activities stand beside the error.
	let dealsFailure = $state('');
	let read = $state<{ deals: DealNumbers | null; act: ActivityNumbers | null } | null>(null);
	let attempt = $state(0);

	const forbidden = (e: unknown) => e instanceof Problem && e.status === 403;

	const why = (e: unknown) => (e instanceof Problem ? problemMessage(e) : NETWORK_ERROR);

	async function load() {
		failure = '';
		dealsFailure = '';
		try {
			const i = await crmInfo();
			if (!i) {
				off = true;
				return;
			}
			info = i;
			let refused: unknown = null;
			let broken: unknown = null;
			const [deals, act] = await Promise.all([
				screenRead<DealNumbers>('crm.sales_numbers').catch((e) => {
					if (forbidden(e)) refused = e;
					else broken = e;
					return null;
				}),
				screenRead<ActivityNumbers>('crm.sales_activity').catch(() => null)
			]);
			if (!deals && !act) throw broken ?? refused;
			if (broken) dealsFailure = why(broken);
			read = { deals, act };
		} catch (e) {
			failure = why(e);
		}
	}

	$effect(() => {
		void attempt;
		void load();
	});

	const deals = $derived(read?.deals ?? null);
	const act = $derived(read?.act ?? null);
	const sum = $derived(deals?.numbers ?? null);
	const nowAt = $derived<Record<string, number>>(Object.fromEntries((deals?.stages ?? []).map((s) => [s.stage, s.count])));
	// Most frequent first; equal counts in the Persian alphabet.
	const lostReasons = $derived([...(deals?.lost_reasons ?? [])].sort((a, b) => b.count - a.count || a.reason.localeCompare(b.reason, 'fa')));
	// The weeks of whichever read answered, with the won deals beside them.
	const weeks = $derived(
		(act?.weeks ?? deals?.weeks ?? []).map((w, i) => ({ week: w.week, counts: act?.weeks[i] ?? null, won: deals?.weeks[i]?.won ?? null }))
	);
	const sourceLabels = $derived(enumLabels(info?.crm_opportunity, 'acquisition_source'));
	const stageLabels = $derived(enumLabels(info?.crm_opportunity, 'stage'));
	const known = (v: number | null | undefined) => (v === null || v === undefined ? SALES.unknown : faDigits(v));
	const n = (v: number) => faDigits(v);
</script>

<PageHeader title={SALES.numbersTitle} description={SALES.numbersIntro}>
	{#snippet actions()}
		<Button icon="phone" onclick={() => goto(`${base}/sales`)}>{SALES.backToDesk}</Button>
	{/snippet}
</PageHeader>

{#if off}
	<p class="note">{SALES.off}</p>
{:else if failure}
	<ErrorPanel message={failure} onretry={() => void attempt++} />
{:else if !read}
	<Skeleton lines={8} />
{:else}
	{#if !act}<p class="note" role="status">{SALES.numbersNoActivities}</p>{/if}

	{#if dealsFailure}<ErrorPanel message={dealsFailure} onretry={() => void attempt++} />{/if}

	{#if deals && sum}
	<section aria-labelledby="sales-commercial">
		<h2 id="sales-commercial">{SALES.commercialTitle}</h2>
		<dl class="tiles" data-testid="commercial">
			<div data-tile="paying"><dt>{SALES.cPaying}</dt><dd>{SALES.tileWonOf(sum.paying, sum.goal)}</dd></div>
			<div data-tile="collected"><dt>{SALES.collected}</dt><dd>{toman(sum.collected_rial)}</dd></div>
			<div data-tile="unverified"><dt>{SALES.paymentUnverified}</dt><dd>{n(sum.unverified)}</dd></div>
			<div data-tile="qualified"><dt>{SALES.cQualified}</dt><dd>{n(sum.qualified)}</dd></div>
			<div data-tile="conversations"><dt>{SALES.cConversations}</dt><dd>{known(act ? sum.conversations : null)}</dd></div>
			<div data-tile="demos-prepared"><dt>{SALES.cDemosPrepared}</dt><dd>{n(sum.demos_prepared)}</dd></div>
			<div data-tile="demos-presented"><dt>{SALES.cDemosPresented}</dt><dd>{known(act?.activity.demos_presented)}</dd></div>
			<div data-tile="proposals"><dt>{SALES.cProposals}</dt><dd>{n(sum.proposals)}</dd></div>
			<div data-tile="negotiations"><dt>{SALES.cNegotiations}</dt><dd>{n(sum.negotiations)}</dd></div>
			<div data-tile="lost-count"><dt>{SALES.cLost}</dt><dd>{n(sum.lost)}</dd></div>
		</dl>
		<h3 id="sales-lost-reasons">{SALES.lostReasonsTitle}</h3>
		{#if lostReasons.length === 0}
			<p class="note">{SALES.noLost}</p>
		{:else}
			<ul class="reasons" aria-labelledby="sales-lost-reasons" data-testid="lost-reasons">
				{#each lostReasons as r (r.reason)}
					<li><span class="count">{n(r.count)}</span> {r.reason || SALES.noReason}</li>
				{/each}
			</ul>
		{/if}
		<p class="note">{SALES.commercialBasis}</p>
		<h3 id="sales-legacy">{SALES.legacyTitle}</h3>
		{#if deals.legacy.length === 0}
			<p class="note" data-testid="legacy-none">{SALES.legacyNone}</p>
		{:else}
			<ul class="reasons" aria-labelledby="sales-legacy" data-testid="legacy">
				{#each deals.legacy as l (l.stage)}
					<li data-stage={l.stage}><span class="count">{n(l.count)}</span> {stageLabel(stageLabels, l.stage, CRM.legacyMark)}</li>
				{/each}
			</ul>
			<p class="note">{SALES.legacyBasis}</p>
		{/if}
	</section>

	<section aria-labelledby="sales-now">
			<h2 id="sales-now">{SALES.nowTitle}</h2>
			<ul class="reasons" data-testid="now-at">
				{#each shownStages((s) => nowAt[s]) as s (s)}
					<li data-stage={s}><span class="count">{n(nowAt[s])}</span> {stageLabel(stageLabels, s, CRM.legacyMark)}</li>
				{/each}
			</ul>
	</section>

	<section aria-labelledby="sales-conversion">
		<h2 id="sales-conversion">{SALES.conversionTitle}</h2>
		<p class="note">{SALES.conversionBasis(jalali(sum.since))}</p>
		<ul class="reasons" data-testid="conversion">
			{#each deals.conversion as c (c.from)}
				<li data-step={c.from}>
					{stageLabel(stageLabels, c.from, CRM.legacyMark)} ← {stageLabel(stageLabels, c.to, CRM.legacyMark)}:
					<span class="count">{c.entered === 0 ? SALES.unknown : SALES.conversionOf(c.moved, c.entered)}</span>
				</li>
			{/each}
		</ul>
	</section>

	{#if info?.crm_opportunity?.schema.properties?.acquisition_source}
		<section aria-labelledby="sales-sources">
			<h2 id="sales-sources">{SALES.sourceTitle}</h2>
			<ul class="reasons" data-testid="sources">
				{#each deals.sources as r (r.source)}
					<li data-source={r.source}>{sourceLabels[r.source] ?? r.source}: {SALES.sourceLine(r.deals, r.paying)}</li>
				{/each}
			</ul>
		</section>
	{/if}
	{/if}

	<h2>{SALES.activityTitle}</h2>
	<dl class="tiles" data-testid="tiles">
		{#if sum}
			<div data-tile="won"><dt>{SALES.tileWon}</dt><dd>{n(sum.won)}</dd></div>
			<div data-tile="won-value"><dt>{SALES.tileWonValue}</dt><dd>{toman(sum.won_value_rial)}</dd></div>
			<div data-tile="open"><dt>{SALES.tileOpen}</dt><dd>{n(sum.open)}</dd></div>
			<div data-tile="demo"><dt>{SALES.tileDemo}</dt><dd>{n(sum.with_demo)}</dd></div>
			<div data-tile="lost"><dt>{SALES.tileLost}</dt><dd>{n(sum.lost)}</dd></div>
		{/if}
		<div data-tile="contacts"><dt>{SALES.tileContacts(DAYS)}</dt><dd>{known(act?.activity.contacts)}</dd></div>
		<div data-tile="reply-rate">
			<dt>{SALES.tileReplyRate(DAYS)}</dt>
			<dd>{!act ? SALES.unknown : act.activity.reply_rate === null ? SALES.noMessages : SALES.percent(act.activity.reply_rate)}</dd>
		</div>
	</dl>

	{#if act}
	<section aria-labelledby="sales-daily">
		<h2 id="sales-daily">{SALES.dailyTitle(DAYS)}</h2>
		<div class="table-wrap">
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
					{#each [...act.days].reverse() as d (d.day)}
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
	{/if}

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
							<td>{known(w.counts?.calls)}</td>
							<td>{known(w.counts?.messages)}</td>
							<td>{known(w.counts?.replies)}</td>
							<td>{known(w.counts?.demos)}</td>
							<td>{known(w.won)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>

	<p class="note">{SALES.numbersLimit}</p>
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
